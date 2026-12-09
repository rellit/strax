//! Which lines of a text differ from an earlier version of it, for the
//! marks beside the line numbers (GOAL.md, M21): lines added, lines
//! changed, and where lines were removed. Built on [`diff_lines`].

use std::ops::Range;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use crate::diff::{Cancelled, DiffOptions, diff_lines};

/// How lines differ from the earlier version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineChangeKind {
    Added,
    Modified,
    /// Lines of the earlier version are missing before the line where the
    /// change stands.
    Removed,
}

/// A run of lines of the current text that differ from the earlier
/// version; for [`LineChangeKind::Removed`] the empty range at the line
/// before which lines are missing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineChange {
    pub lines: Range<usize>,
    pub kind: LineChangeKind,
}

/// The lines of `current` that differ from `earlier`, both as line texts
/// without line endings, in ascending order. After `deadline` the rest is
/// reported coarsely; `cancel` stops it.
pub fn line_changes(
    earlier: &[&str],
    current: &[&str],
    deadline: Option<Instant>,
    cancel: &AtomicBool,
) -> Result<Vec<LineChange>, Cancelled> {
    let options = DiffOptions {
        deadline,
        ..DiffOptions::default()
    };
    let diff = diff_lines(earlier, current, &options, cancel)?;
    Ok(diff
        .hunks
        .into_iter()
        .map(|hunk| {
            let kind = if hunk.is_insertion() {
                LineChangeKind::Added
            } else if hunk.is_deletion() {
                LineChangeKind::Removed
            } else {
                LineChangeKind::Modified
            };
            LineChange {
                lines: hunk.b,
                kind,
            }
        })
        .collect())
}

/// The lines of `text` without their line endings: LF, CRLF and a lone CR
/// each end a line, as in a document. A text that ends with a line ending
/// has an empty last line.
pub fn split_lines(text: &str) -> Vec<&str> {
    let mut lines = Vec::new();
    let mut start = 0;
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'\n' => {
                lines.push(&text[start..index]);
                start = index + 1;
            }
            b'\r' => {
                lines.push(&text[start..index]);
                if bytes.get(index + 1) == Some(&b'\n') {
                    index += 1;
                }
                start = index + 1;
            }
            _ => {}
        }
        index += 1;
    }
    lines.push(&text[start..]);
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn changes(earlier: &str, current: &str) -> Vec<(Range<usize>, LineChangeKind)> {
        let cancel = AtomicBool::new(false);
        line_changes(&split_lines(earlier), &split_lines(current), None, &cancel)
            .expect("not cancelled")
            .into_iter()
            .map(|change| (change.lines, change.kind))
            .collect()
    }

    #[test]
    fn an_equal_text_has_no_changes() {
        assert!(changes("a\nb\n", "a\nb\n").is_empty());
    }

    #[test]
    fn new_lines_are_added() {
        assert_eq!(
            changes("a\nc\n", "a\nb1\nb2\nc\n"),
            vec![(1..3, LineChangeKind::Added)]
        );
    }

    #[test]
    fn replaced_lines_are_modified() {
        assert_eq!(
            changes("a\nb\nc\n", "a\nB\nc\n"),
            vec![(1..2, LineChangeKind::Modified)]
        );
    }

    #[test]
    fn removed_lines_mark_the_line_after_them() {
        assert_eq!(
            changes("a\nb\nc\nd\n", "a\nd\n"),
            vec![(1..1, LineChangeKind::Removed)]
        );
    }

    #[test]
    fn line_endings_do_not_count() {
        assert!(changes("a\r\nb\r\n", "a\nb\n").is_empty());
    }

    #[test]
    fn every_line_ending_ends_a_line() {
        assert_eq!(split_lines("a\nb\r\nc\rd"), vec!["a", "b", "c", "d"]);
        assert_eq!(split_lines("a\n"), vec!["a", ""]);
        assert_eq!(split_lines(""), vec![""]);
    }

    #[test]
    fn a_cancelled_comparison_reports_it() {
        let cancel = AtomicBool::new(true);
        assert_eq!(line_changes(&["a"], &["b"], None, &cancel), Err(Cancelled));
    }
}
