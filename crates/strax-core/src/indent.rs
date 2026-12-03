//! Indentation: the Tab key, indenting and outdenting lines.

use crate::document::Document;
use crate::history::EditKind;
use crate::selection::{Selection, Selections};
use crate::transaction::{Applied, Change};

/// How a document indents: with tab characters or a number of spaces. The
/// width is also the tab width for display.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Indentation {
    /// Tab characters, displayed four columns wide.
    Tab,
    /// This many spaces per level; tabs are displayed as wide.
    Spaces(usize),
}

impl Default for Indentation {
    fn default() -> Self {
        Indentation::Spaces(4)
    }
}

impl Indentation {
    /// Columns per indentation level and per tab stop.
    pub fn width(self) -> usize {
        match self {
            Indentation::Tab => 4,
            Indentation::Spaces(width) => width.max(1),
        }
    }

    /// One level of indentation as text.
    pub fn unit(self) -> String {
        match self {
            Indentation::Tab => "\t".into(),
            Indentation::Spaces(width) => " ".repeat(width.max(1)),
        }
    }
}

impl Document {
    /// How this document indents.
    pub fn indentation(&self) -> Indentation {
        self.indentation
    }

    /// Sets how this document indents (detected, from the settings, or
    /// chosen in the status bar).
    pub fn set_indentation(&mut self, indentation: Indentation) {
        self.indentation = indentation;
        self.revision += 1;
    }

    /// The Tab key: indents when a selection spans lines, else inserts one
    /// step (spaces up to the next tab stop, or a tab).
    pub(crate) fn tab(&mut self) -> bool {
        let spans_lines = self.selections.iter().any(|selection| {
            self.text.char_to_line(selection.start()) != self.text.char_to_line(selection.end())
        });
        if spans_lines {
            return self.indent();
        }
        let indentation = self.indentation;
        self.replace_each(EditKind::Typing, true, |document, selection| {
            let text = match indentation {
                Indentation::Tab => "\t".to_string(),
                Indentation::Spaces(width) => {
                    let column = document.visual_column(selection.start());
                    " ".repeat(width - column % width)
                }
            };
            Change {
                start: selection.start(),
                end: selection.end(),
                text,
            }
        })
    }

    /// Adds one level at the start of every non-empty line of the selections.
    pub(crate) fn indent(&mut self) -> bool {
        let unit = self.indentation.unit();
        let changes: Vec<Change> = self
            .selected_lines()
            .into_iter()
            .filter(|&line| self.line_content_len(line) > 0)
            .map(|line| Change::insert(self.text.line_to_char(line), unit.clone()))
            .collect();
        self.transact(EditKind::Other, false, changes, map_selections)
    }

    /// Removes up to one level from the start of every line of the selections.
    pub(crate) fn outdent(&mut self) -> bool {
        let width = self.indentation.width();
        let changes: Vec<Change> = self
            .selected_lines()
            .into_iter()
            .filter_map(|line| {
                let start = self.text.line_to_char(line);
                let mut removable = 0;
                for ch in self.text.line(line).chars().take(width) {
                    match ch {
                        ' ' => removable += 1,
                        '\t' => {
                            removable += 1;
                            break;
                        }
                        _ => break,
                    }
                }
                (removable > 0).then(|| Change::delete(start, start + removable))
            })
            .collect();
        self.transact(EditKind::Other, false, changes, map_selections)
    }

    /// Every line touched by a selection, once, in order. A selection that
    /// ends at the start of a line does not include that line.
    fn selected_lines(&self) -> Vec<usize> {
        let mut lines: Vec<usize> = Vec::new();
        for selection in self.selections.iter() {
            let first = self.text.char_to_line(selection.start());
            let mut last = self.text.char_to_line(selection.end());
            if last > first && self.text.line_to_char(last) == selection.end() {
                last -= 1;
            }
            for line in first..=last {
                if lines.last() != Some(&line) {
                    lines.push(line);
                }
            }
        }
        lines
    }
}

fn map_selections(applied: &Applied, before: &Selections) -> Selections {
    let mapped: Vec<Selection> = before
        .iter()
        .map(|selection| applied.map_selection(selection))
        .collect();
    Selections::with_primary(mapped, before.primary_index())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_unit_is_one_level() {
        assert_eq!(Indentation::Tab.unit(), "\t");
        assert_eq!(Indentation::Spaces(2).unit(), "  ");
    }
}
