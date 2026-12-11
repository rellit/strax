//! Line endings: which kinds a text uses, which one new lines get, and
//! converting all of them at once.

use ropey::Rope;

use crate::document::{Document, content_len, ending_of};
use crate::history::{EditKind, Edits};
use crate::selection::{Selection, Selections};

/// A line break. Only these three break lines in Strax; Unicode separators
/// (U+0085, U+2028, U+2029) and form feed do not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LineEnding {
    Lf,
    CrLf,
    Cr,
}

impl LineEnding {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Lf => "\n",
            Self::CrLf => "\r\n",
            Self::Cr => "\r",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Lf => "LF",
            Self::CrLf => "CRLF",
            Self::Cr => "CR",
        }
    }

    /// Line ending for new files: CRLF on Windows, LF elsewhere.
    pub const fn native() -> Self {
        if cfg!(windows) { Self::CrLf } else { Self::Lf }
    }
}

/// How often each kind of line ending occurs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LineEndingStats {
    pub lf: usize,
    pub crlf: usize,
    pub cr: usize,
}

impl LineEndingStats {
    /// Counts line endings in a text given as consecutive chunks. A CRLF split
    /// across two chunks counts once.
    pub fn scan<'a>(chunks: impl IntoIterator<Item = &'a str>) -> Self {
        let mut lf_total = 0;
        let mut cr_total = 0;
        let mut crlf = 0;
        let mut previous_was_cr = false;
        for chunk in chunks {
            let bytes = chunk.as_bytes();
            if bytes.is_empty() {
                continue;
            }
            // Simple counting loops; the compiler vectorises them.
            lf_total += bytes.iter().filter(|&&b| b == b'\n').count();
            let crs = bytes.iter().filter(|&&b| b == b'\r').count();
            cr_total += crs;
            if previous_was_cr && bytes[0] == b'\n' {
                crlf += 1;
            }
            if crs > 0 {
                crlf += bytes.windows(2).filter(|pair| pair == b"\r\n").count();
            }
            previous_was_cr = bytes[bytes.len() - 1] == b'\r';
        }
        Self {
            lf: lf_total - crlf,
            crlf,
            cr: cr_total - crlf,
        }
    }

    pub fn total(&self) -> usize {
        self.lf + self.crlf + self.cr
    }

    /// How often one kind occurs.
    pub fn count(&self, ending: LineEnding) -> usize {
        match ending {
            LineEnding::Lf => self.lf,
            LineEnding::CrLf => self.crlf,
            LineEnding::Cr => self.cr,
        }
    }

    /// `count` line endings, all of one kind.
    pub(crate) fn only(ending: LineEnding, count: usize) -> Self {
        let mut stats = Self::default();
        match ending {
            LineEnding::Lf => stats.lf = count,
            LineEnding::CrLf => stats.crlf = count,
            LineEnding::Cr => stats.cr = count,
        }
        stats
    }

    /// Updates the counts after the text counted as `removed` was replaced by
    /// the text counted as `added`.
    pub(crate) fn replace(&mut self, removed: Self, added: Self) {
        // Adding first: `removed` can exceed a count only together with
        // `added` (both windows misread the same break at their edge).
        self.lf = self.lf + added.lf - removed.lf;
        self.crlf = self.crlf + added.crlf - removed.crlf;
        self.cr = self.cr + added.cr - removed.cr;
    }

    /// More than one kind of line ending.
    pub fn is_mixed(&self) -> bool {
        [self.lf, self.crlf, self.cr]
            .iter()
            .filter(|&&count| count > 0)
            .count()
            > 1
    }

    /// The most frequent line ending; on a tie LF before CRLF before CR.
    pub fn dominant(&self) -> Option<LineEnding> {
        if self.total() == 0 {
            return None;
        }
        let candidates = [
            (self.lf, LineEnding::Lf),
            (self.crlf, LineEnding::CrLf),
            (self.cr, LineEnding::Cr),
        ];
        let max = candidates
            .iter()
            .map(|(count, _)| *count)
            .max()
            .unwrap_or(0);
        candidates
            .into_iter()
            .find(|(count, _)| *count == max)
            .map(|(_, ending)| ending)
    }
}

impl Document {
    /// Line endings in the current text.
    pub fn line_ending_stats(&self) -> LineEndingStats {
        self.line_ending_stats
    }

    /// The first line whose ending differs from the most frequent one, for
    /// "go to the first deviating line" in files with mixed endings.
    pub fn first_deviating_line(&self) -> Option<usize> {
        let stats = self.line_ending_stats;
        if !stats.is_mixed() {
            return None;
        }
        let dominant = stats.dominant()?;
        self.text
            .lines()
            .position(|line| ending_of(&line).is_some_and(|ending| ending != dominant))
    }

    /// Converts every line break to `target` as one undo step; new lines get
    /// `target` from then on. Builds the converted text in one pass instead of
    /// editing each line, so large files convert in well under a second.
    pub(crate) fn convert_line_endings(&mut self, target: LineEnding) -> bool {
        if self.read_only {
            return false;
        }
        let stats = self.line_ending_stats;
        if stats.count(target) == stats.total() {
            let changed = self.line_ending != target;
            self.line_ending = target;
            return changed;
        }
        let meta_before = self.meta();
        let breaks_len = stats.lf + stats.cr + 2 * stats.crlf;
        let capacity = self.text.len_bytes() - breaks_len + stats.total() * target.as_str().len();
        let converted = Rope::from_str(&with_line_endings(self.text.chunks(), target, capacity));
        let stats_after = LineEndingStats::only(target, stats.total());

        let before = self.selections.clone();
        let place = |position| same_place(&self.text, &converted, position);
        let mapped = before
            .iter()
            .map(|selection| Selection {
                anchor: place(selection.anchor),
                head: place(selection.head),
                goal_column: selection.goal_column,
            })
            .collect();
        self.selections = Selections::with_primary(mapped, before.primary_index());

        let original = std::mem::replace(&mut self.text, converted);
        self.text_replaced();
        self.line_ending = target;
        self.line_ending_stats = stats_after;
        let edits = Edits::Whole {
            before: original,
            after: self.text.clone(),
            stats_before: stats,
            stats_after,
        };
        self.record(edits, before, EditKind::Other, false, meta_before);
        true
    }
}

/// The text of `chunks` with every line break replaced by `target`.
fn with_line_endings<'a>(
    chunks: impl Iterator<Item = &'a str>,
    target: LineEnding,
    capacity: usize,
) -> String {
    let target = target.as_str();
    let mut out = String::with_capacity(capacity);
    // The previous chunk ended in CR: an LF at the start of this one
    // belongs to it.
    let mut after_cr = false;
    for chunk in chunks {
        let mut rest = chunk;
        if after_cr && rest.starts_with('\n') {
            rest = &rest[1..];
        }
        after_cr = false;
        // Byte search: CR and LF are ASCII, so every index found is a char
        // boundary.
        while let Some(index) = rest.bytes().position(|byte| byte == b'\r' || byte == b'\n') {
            out.push_str(&rest[..index]);
            out.push_str(target);
            let is_cr = rest.as_bytes()[index] == b'\r';
            let crlf = is_cr && rest.as_bytes().get(index + 1) == Some(&b'\n');
            after_cr = is_cr && index + 1 == rest.len();
            rest = &rest[index + if crlf { 2 } else { 1 }..];
        }
        out.push_str(rest);
    }
    out
}

/// The position in `new` at the same line and column as `position` in `old`
/// (both have the same lines, only their breaks differ).
fn same_place(old: &Rope, new: &Rope, position: usize) -> usize {
    let line = old.char_to_line(position);
    let column = position - old.line_to_char(line);
    new.line_to_char(line) + column.min(content_len(&new.line(line)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_each_kind() {
        let stats = LineEndingStats::scan(["a\nb\r\nc\rd\r\n"]);
        assert_eq!(
            stats,
            LineEndingStats {
                lf: 1,
                crlf: 2,
                cr: 1
            }
        );
        assert!(stats.is_mixed());
        assert_eq!(stats.dominant(), Some(LineEnding::CrLf));
    }

    #[test]
    fn crlf_split_across_chunks_counts_once() {
        let stats = LineEndingStats::scan(["a\r", "\nb\r", "", "c"]);
        assert_eq!(
            stats,
            LineEndingStats {
                lf: 0,
                crlf: 1,
                cr: 1
            }
        );
    }

    #[test]
    fn no_line_endings() {
        let stats = LineEndingStats::scan(["abc"]);
        assert_eq!(stats.total(), 0);
        assert_eq!(stats.dominant(), None);
        assert!(!stats.is_mixed());
    }

    #[test]
    fn conversion_handles_every_kind_and_split_pairs() {
        let converted =
            with_line_endings(["a\r", "\nb\rc\n", "d\r"].into_iter(), LineEnding::CrLf, 0);
        assert_eq!(converted, "a\r\nb\r\nc\r\nd\r\n");
    }

    #[test]
    fn replacing_counts_adds_before_subtracting() {
        let mut stats = LineEndingStats {
            lf: 0,
            crlf: 1,
            cr: 0,
        };
        stats.replace(
            LineEndingStats {
                lf: 1,
                crlf: 0,
                cr: 0,
            },
            LineEndingStats {
                lf: 1,
                crlf: 0,
                cr: 0,
            },
        );
        assert_eq!(
            stats,
            LineEndingStats {
                lf: 0,
                crlf: 1,
                cr: 0
            }
        );
    }
}
