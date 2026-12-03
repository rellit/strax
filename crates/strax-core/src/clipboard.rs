//! Copy, cut and paste like VS Code: several selections, whole lines,
//! distributing parts over cursors.

use crate::command::{ClipboardText, Paste};
use crate::document::Document;
use crate::history::EditKind;
use crate::line_ending::LineEnding;
use crate::selection::{Selection, Selections};
use crate::transaction::Change;

impl Document {
    /// What Ctrl+C puts on the clipboard: the selected texts, or the whole
    /// lines of the cursors when nothing is selected.
    pub fn copy(&self) -> ClipboardText {
        let eol = self.line_ending.as_str();
        if self.selections.iter().all(Selection::is_empty) {
            let parts: Vec<String> = self
                .cursor_lines()
                .into_iter()
                .map(|line| self.whole_line_text(line))
                .collect();
            return ClipboardText {
                text: parts.concat(),
                parts,
                whole_lines: true,
            };
        }
        let parts: Vec<String> = self
            .selections
            .iter()
            .filter(|selection| !selection.is_empty())
            .map(|selection| self.text.slice(selection.range()).to_string())
            .collect();
        ClipboardText {
            text: parts.join(eol),
            parts,
            whole_lines: false,
        }
    }

    /// Ctrl+X: deletes the selections; without any selection, the whole lines
    /// of the cursors.
    pub(crate) fn cut(&mut self) -> bool {
        if !self.selections.iter().all(Selection::is_empty) {
            return self.replace_each(EditKind::Other, false, |_, selection| {
                Change::delete(selection.start(), selection.end())
            });
        }
        let changes: Vec<Change> = self
            .cursor_lines()
            .into_iter()
            .map(|line| {
                let start = self.text.line_to_char(line);
                let next = self.text.line_to_char((line + 1).min(self.len_lines()));
                if line + 1 < self.len_lines() || line == 0 {
                    Change::delete(start, next)
                } else {
                    // The last line has no line break; remove the one before.
                    let previous_end =
                        self.text.line_to_char(line - 1) + self.line_content_len(line - 1);
                    Change::delete(previous_end, next)
                }
            })
            .collect();
        let count = changes.len();
        self.transact(EditKind::Other, false, changes, |applied, _| {
            let cursors = (0..count)
                .map(|index| Selection::cursor(applied.start_of(index)))
                .collect();
            Selections::new(cursors)
        })
    }

    /// Pastes text; see [`Paste`] for parts and whole lines. Line endings are
    /// converted to the document's.
    pub(crate) fn paste(&mut self, paste: Paste) -> bool {
        let eol = self.line_ending;
        let cursors = self.selections.len();
        let parts: Option<Vec<String>> = match paste.parts {
            Some(parts) if parts.len() == cursors && cursors > 1 => Some(parts),
            Some(_) => None,
            None if cursors > 1 => {
                let lines: Vec<&str> = paste.text.lines().collect();
                (lines.len() == cursors).then(|| lines.into_iter().map(String::from).collect())
            }
            None => None,
        };
        let texts: Vec<String> = match parts {
            Some(parts) => parts
                .iter()
                .map(|part| convert_line_endings(part, eol))
                .collect(),
            None => vec![convert_line_endings(&paste.text, eol); cursors],
        };
        if paste.whole_lines && self.selections.iter().all(Selection::is_empty) {
            return self.paste_above_lines(texts);
        }
        let changes: Vec<Change> = self
            .selections
            .iter()
            .zip(texts)
            .map(|(selection, text)| Change {
                start: selection.start(),
                end: selection.end(),
                text,
            })
            .collect();
        let count = changes.len();
        let primary = self.selections.primary_index();
        self.transact(EditKind::Other, false, changes, |applied, _| {
            let cursors = (0..count)
                .map(|index| Selection::cursor(applied.end_of(index)))
                .collect();
            Selections::with_primary(cursors, primary)
        })
    }

    /// Whole lines go in above the cursor line; the cursors stay where they
    /// were in the text.
    fn paste_above_lines(&mut self, texts: Vec<String>) -> bool {
        let eol = self.line_ending.as_str();
        let changes: Vec<Change> = self
            .selections
            .iter()
            .zip(texts)
            .map(|(selection, mut text)| {
                if !text.ends_with(['\n', '\r']) {
                    text.push_str(eol);
                }
                let line = self.text.char_to_line(selection.head);
                Change::insert(self.text.line_to_char(line), text)
            })
            .collect();
        self.transact(EditKind::Other, false, changes, |applied, before| {
            let moved: Vec<Selection> = before
                .iter()
                .map(|selection| Selection::cursor(applied.map(selection.head)))
                .collect();
            Selections::with_primary(moved, before.primary_index())
        })
    }

    /// The distinct lines holding a cursor, in order.
    fn cursor_lines(&self) -> Vec<usize> {
        let mut lines: Vec<usize> = self
            .selections
            .iter()
            .map(|selection| self.text.char_to_line(selection.head))
            .collect();
        lines.dedup();
        lines
    }

    /// A line with its line ending; the last line gets the document's.
    fn whole_line_text(&self, line: usize) -> String {
        let mut text = self.text.line(line).to_string();
        if !text.ends_with(['\n', '\r']) {
            text.push_str(self.line_ending.as_str());
        }
        text
    }
}

/// Replaces every line break in `text` by `eol`.
pub(crate) fn convert_line_endings(text: &str, eol: LineEnding) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                out.push_str(eol.as_str());
            }
            '\n' => out.push_str(eol.as_str()),
            ch => out.push(ch),
        }
    }
    out
}
