//! Commenting lines and blocks with the comment tokens of the language.

use crate::document::Document;
use crate::history::EditKind;
use crate::indent::map_selections;
use crate::selection::{Selection, Selections};
use crate::transaction::Change;

impl Document {
    /// Comments the lines of every selection, or uncomments them when all of
    /// them are commented. Blank lines are left alone. Languages without line
    /// comments (CSS, HTML) wrap each line in a block comment instead.
    pub(crate) fn toggle_line_comment(&mut self) -> bool {
        let tokens = self.language.comment_tokens();
        let lines: Vec<(usize, String)> = self
            .selected_lines()
            .into_iter()
            .map(|line| (line, self.line(line).text.into_owned()))
            .filter(|(_, text)| !text.trim().is_empty())
            .collect();
        if lines.is_empty() {
            return false;
        }
        let changes = match (tokens.line, tokens.block) {
            (Some(token), _) => self.line_comment_changes(&lines, token),
            (None, Some((open, close))) => self.wrapped_line_changes(&lines, open, close),
            (None, None) => return false,
        };
        self.transact(EditKind::Other, false, changes, map_selections)
    }

    fn line_comment_changes(&self, lines: &[(usize, String)], token: &str) -> Vec<Change> {
        let commented = lines
            .iter()
            .all(|(_, text)| text.trim_start().starts_with(token));
        let indent_of = |text: &str| text.chars().take_while(|ch| ch.is_whitespace()).count();
        if commented {
            return lines
                .iter()
                .map(|(line, text)| {
                    let indent = indent_of(text);
                    let rest = &text.trim_start()[token.len()..];
                    let len = token.chars().count() + usize::from(rest.starts_with(' '));
                    let start = self.text.line_to_char(*line) + indent;
                    Change::delete(start, start + len)
                })
                .collect();
        }
        let column = lines
            .iter()
            .map(|(_, text)| indent_of(text))
            .min()
            .unwrap_or(0);
        lines
            .iter()
            .map(|(line, _)| {
                Change::insert(self.text.line_to_char(*line) + column, format!("{token} "))
            })
            .collect()
    }

    fn wrapped_line_changes(
        &self,
        lines: &[(usize, String)],
        open: &str,
        close: &str,
    ) -> Vec<Change> {
        let commented = lines.iter().all(|(_, text)| {
            let trimmed = text.trim();
            trimmed.len() >= open.len() + close.len()
                && trimmed.starts_with(open)
                && trimmed.ends_with(close)
        });
        let mut changes = Vec::with_capacity(lines.len() * 2);
        for (line, text) in lines {
            let line_start = self.text.line_to_char(*line);
            let indent = text.chars().take_while(|ch| ch.is_whitespace()).count();
            let trimmed = text.trim();
            let start = line_start + indent;
            let end = start + trimmed.chars().count();
            if commented {
                let inner = &trimmed[open.len()..trimmed.len() - close.len()];
                let open_len = open.chars().count() + usize::from(inner.starts_with(' '));
                let close_len = close.chars().count() + usize::from(inner.ends_with(' '));
                changes.push(Change::delete(start, start + open_len));
                changes.push(Change::delete(end - close_len, end));
            } else {
                changes.push(Change::insert(start, format!("{open} ")));
                changes.push(Change::insert(end, format!(" {close}")));
            }
        }
        changes
    }

    /// Wraps every selection in a block comment, or unwraps one that is
    /// already a block comment. At a cursor an empty comment is inserted with
    /// the cursor inside. Without block comments the lines are toggled.
    pub(crate) fn toggle_block_comment(&mut self) -> bool {
        let tokens = self.language.comment_tokens();
        let Some((open, close)) = tokens.block else {
            return tokens.line.is_some() && self.toggle_line_comment();
        };
        let open_len = open.chars().count();
        let close_len = close.chars().count();
        // Per selection: its change and where the selection goes inside the
        // new text (chars from the start, chars before the end).
        let mut plans = Vec::with_capacity(self.selections.len());
        for selection in self.selections.iter() {
            let range = selection.range();
            let text = self.text.slice(range.clone()).to_string();
            let is_comment = text.len() >= open.len() + close.len()
                && text.starts_with(open)
                && text.ends_with(close);
            let (new_text, inner) = if selection.is_empty() {
                (format!("{open}  {close}"), (open_len + 1, close_len + 1))
            } else if is_comment {
                let inner = &text[open.len()..text.len() - close.len()];
                let inner = inner.strip_prefix(' ').unwrap_or(inner);
                let inner = inner.strip_suffix(' ').unwrap_or(inner);
                (inner.to_string(), (0, 0))
            } else {
                (
                    format!("{open} {text} {close}"),
                    (open_len + 1, close_len + 1),
                )
            };
            plans.push((
                Change {
                    start: range.start,
                    end: range.end,
                    text: new_text,
                },
                inner,
            ));
        }
        let changes = plans.iter().map(|(change, _)| change.clone()).collect();
        self.transact(EditKind::Other, false, changes, |applied, before| {
            let mapped = before
                .iter()
                .zip(&plans)
                .enumerate()
                .map(|(index, (selection, (_, (from_start, from_end))))| {
                    let start = applied.start_of(index) + from_start;
                    let end = applied.end_of(index) - from_end;
                    if selection.anchor <= selection.head {
                        Selection {
                            anchor: start,
                            head: end.max(start),
                            goal_column: None,
                        }
                    } else {
                        Selection {
                            anchor: end.max(start),
                            head: start,
                            goal_column: None,
                        }
                    }
                })
                .collect();
            Selections::with_primary(mapped, before.primary_index())
        })
    }
}
