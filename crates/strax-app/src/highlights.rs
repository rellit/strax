//! Syntax colours of a part of a document, as a background highlighter
//! delivers them to the editor.
//!
//! The editor only draws spans; it never parses. The application asks for
//! spans when the visible lines change (`EditorEvent::VisibleLines`) or the
//! text changes, computes them on another thread and hands the latest
//! [`Highlights`] to the editor.
//!
//! **Stale spans.** While a newer parse is pending, the editor keeps drawing
//! the spans it has, mapped to the current text, instead of dropping the
//! colours (which would flicker on every key). Each line of a [`Highlights`]
//! carries the text it was computed for. A visible line uses the spans of
//! the line at the same index or of the line that moved there (by the
//! difference in line count, for lines below an inserted or deleted line).
//! If one of them has the same text, its spans are used as they are.
//! Otherwise the candidate sharing the longest start and end with the line
//! wins: spans in the shared start stay, spans in the shared end move with
//! it, and a span reaching into the edited middle grows or shrinks with it,
//! so a character typed inside a string is drawn as string at once. A line
//! sharing nothing is drawn plain until fresh spans arrive.

use std::borrow::Cow;

use strax_core::HighlightSpan;

/// One line of a [`Highlights`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HighlightedLine {
    /// The text of the line (without its line ending) the spans belong to.
    pub text: String,
    /// Spans in char columns of `text`, sorted, not overlapping.
    pub spans: Vec<HighlightSpan>,
}

/// The lines a set of spans covers: first line and count of the main
/// stretch, and of the second one if there is one.
pub type Extent = (usize, usize, Option<(usize, usize)>);

/// Highlight spans for consecutive lines of one text revision, and for a
/// second stretch of lines when a second view shows another place.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Highlights {
    /// `Document::text_revision` of the text the spans were computed for.
    pub text_revision: u64,
    /// `Document::len_lines` of that text.
    pub len_lines: usize,
    /// The document line `lines[0]` describes.
    pub first_line: usize,
    /// The lines from `first_line` on, with their text and spans.
    pub lines: Vec<HighlightedLine>,
    /// A second stretch of lines and the line it starts at, for a second
    /// view of the document further away (GOAL.md, M29).
    pub also: Option<(usize, Vec<HighlightedLine>)>,
}

impl Highlights {
    /// The spans to draw for `line`, whose current text is `text`, in a
    /// document now at `text_revision` with `len_lines` lines. Empty for
    /// lines these highlights know nothing about; see the module comment
    /// for spans of an older revision.
    pub fn spans_for(
        &self,
        line: usize,
        text: &str,
        text_revision: u64,
        len_lines: usize,
    ) -> Cow<'_, [HighlightSpan]> {
        if text_revision == self.text_revision {
            return Cow::Borrowed(
                self.line(line)
                    .map_or(&[][..], |known| known.spans.as_slice()),
            );
        }
        let moved = line as isize - (len_lines as isize - self.len_lines as isize);
        let candidates = [Some(line), usize::try_from(moved).ok()];
        let mut best: Option<(&HighlightedLine, Shared)> = None;
        for known in candidates
            .into_iter()
            .flatten()
            .filter_map(|at| self.line(at))
        {
            if known.text == text {
                return Cow::Borrowed(&known.spans);
            }
            let shared = Shared::between(&known.text, text);
            if best.is_none_or(|(_, previous)| shared.len() > previous.len()) {
                best = Some((known, shared));
            }
        }
        match best {
            Some((known, shared)) if shared.len() > 0 => Cow::Owned(shared.map(&known.spans)),
            _ => Cow::Borrowed(&[]),
        }
    }

    fn line(&self, line: usize) -> Option<&HighlightedLine> {
        let in_main = line
            .checked_sub(self.first_line)
            .and_then(|index| self.lines.get(index));
        in_main.or_else(|| {
            let (first, lines) = self.also.as_ref()?;
            lines.get(line.checked_sub(*first)?)
        })
    }

    /// What tells two sets of spans apart for the same text revision:
    /// the lines they cover.
    pub fn extent(&self) -> Extent {
        let also = self
            .also
            .as_ref()
            .map(|(first, lines)| (*first, lines.len()));
        (self.first_line, self.lines.len(), also)
    }
}

/// How an old and a new version of a line agree: the same `prefix` chars at
/// the start and `suffix` chars at the end; `old_len` and `new_len` chars.
#[derive(Debug, Clone, Copy)]
struct Shared {
    prefix: usize,
    suffix: usize,
    old_len: usize,
    new_len: usize,
}

impl Shared {
    fn between(old: &str, new: &str) -> Self {
        let prefix = old
            .chars()
            .zip(new.chars())
            .take_while(|(a, b)| a == b)
            .count();
        let old_len = old.chars().count();
        let new_len = new.chars().count();
        let room = old_len.min(new_len) - prefix;
        let suffix = old
            .chars()
            .rev()
            .zip(new.chars().rev())
            .take(room)
            .take_while(|(a, b)| a == b)
            .count();
        Self {
            prefix,
            suffix,
            old_len,
            new_len,
        }
    }

    fn len(self) -> usize {
        self.prefix + self.suffix
    }

    /// Moves spans of the old line onto the new one.
    fn map(self, spans: &[HighlightSpan]) -> Vec<HighlightSpan> {
        let old_middle_end = self.old_len - self.suffix;
        let new_middle_end = self.new_len - self.suffix;
        let start = |column: usize| match column {
            column if column <= self.prefix => column,
            column if column >= old_middle_end => column - old_middle_end + new_middle_end,
            _ => self.prefix,
        };
        let end = |column: usize| match column {
            column if column <= self.prefix => column,
            column if column >= old_middle_end => column - old_middle_end + new_middle_end,
            _ => new_middle_end,
        };
        spans
            .iter()
            .map(|span| HighlightSpan {
                start: start(span.start),
                end: end(span.end),
                highlight: span.highlight,
            })
            .filter(|span| span.start < span.end)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use strax_core::Highlight;

    use super::*;

    fn span(start: usize, end: usize, highlight: Highlight) -> HighlightSpan {
        HighlightSpan {
            start,
            end,
            highlight,
        }
    }

    /// Highlights of revision 1 for a text whose lines are given, each with
    /// one span over its first word (keyword) and one string if it has
    /// quotes.
    fn highlights(lines: &[&str]) -> Highlights {
        Highlights {
            text_revision: 1,
            len_lines: lines.len(),
            first_line: 0,
            lines: lines
                .iter()
                .map(|text| HighlightedLine {
                    text: text.to_string(),
                    spans: spans_of(text),
                })
                .collect(),
            also: None,
        }
    }

    fn spans_of(text: &str) -> Vec<HighlightSpan> {
        let word = text.find(' ').unwrap_or(text.len());
        let mut spans = vec![span(0, word, Highlight::Keyword)];
        let chars: Vec<char> = text.chars().collect();
        let quotes: Vec<usize> = (0..chars.len()).filter(|&i| chars[i] == '"').collect();
        if let [open, close, ..] = quotes[..] {
            spans.push(span(open, close + 1, Highlight::String));
        }
        spans
    }

    #[test]
    fn fresh_spans_are_drawn_as_they_are() {
        let known = highlights(&["let a = \"x\";", "fn b"]);
        let spans = known.spans_for(1, "fn b", 1, 2);
        assert_eq!(&*spans, [span(0, 2, Highlight::Keyword)]);
    }

    #[test]
    fn lines_outside_the_highlighted_part_are_plain() {
        let mut known = highlights(&["fn a"]);
        known.first_line = 10;
        assert!(known.spans_for(9, "fn a", 1, 20).is_empty());
        assert!(known.spans_for(11, "fn a", 1, 20).is_empty());
        assert_eq!(known.spans_for(10, "fn a", 1, 20).len(), 1);
    }

    #[test]
    fn a_line_moved_down_by_an_inserted_line_keeps_its_spans() {
        let known = highlights(&["fn a", "let b = \"x\";"]);
        // A new line 0 was typed; the old line 1 is now line 2.
        let spans = known.spans_for(2, "let b = \"x\";", 2, 3);
        assert_eq!(
            &*spans,
            [
                span(0, 3, Highlight::Keyword),
                span(8, 11, Highlight::String)
            ]
        );
    }

    #[test]
    fn a_line_moved_up_by_a_deleted_line_keeps_its_spans() {
        let known = highlights(&["fn a", "x", "let b"]);
        let spans = known.spans_for(1, "let b", 2, 2);
        assert_eq!(&*spans, [span(0, 3, Highlight::Keyword)]);
    }

    #[test]
    fn typing_in_a_line_shifts_the_spans_after_the_edit() {
        let known = highlights(&["let a = \"x\";"]);
        let spans = known.spans_for(0, "let abc = \"x\";", 2, 1);
        assert_eq!(
            &*spans,
            [
                span(0, 3, Highlight::Keyword),
                span(10, 13, Highlight::String)
            ]
        );
    }

    #[test]
    fn typing_inside_a_span_grows_it() {
        let known = highlights(&["let a = \"xy\";"]);
        let spans = known.spans_for(0, "let a = \"xzzy\";", 2, 1);
        assert_eq!(spans[1], span(8, 14, Highlight::String));
    }

    #[test]
    fn deleting_across_a_span_shrinks_it() {
        let known = highlights(&["let a = \"xyz\";"]);
        let spans = known.spans_for(0, "let a = \"x;", 2, 1);
        assert_eq!(spans[1], span(8, 10, Highlight::String));
    }

    #[test]
    fn the_second_half_of_a_split_line_takes_spans_from_the_moved_candidate() {
        let known = highlights(&["let a = \"x\";", "fn b"]);
        // Enter after "let a = ": the string part moved to a new line 1.
        let spans = known.spans_for(1, "\"x\";", 2, 3);
        assert_eq!(&*spans, [span(0, 3, Highlight::String)]);
    }

    #[test]
    fn a_line_sharing_nothing_is_plain() {
        let known = highlights(&["fn a"]);
        assert!(known.spans_for(0, "xyz", 2, 1).is_empty());
    }
}
