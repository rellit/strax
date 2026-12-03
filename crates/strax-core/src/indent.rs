//! Indentation: the Tab key, indenting and outdenting lines, detecting and
//! converting how a file indents.

use std::cmp::Reverse;

use crate::document::Document;
use crate::history::EditKind;
use crate::selection::{Selection, Selections};
use crate::transaction::{Applied, Change};

/// How many lines indentation detection looks at.
const DETECTION_LINES: usize = 10_000;

/// How a document indents: with tab characters or a number of spaces. The
/// width is also the tab width for display.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Indentation {
    /// Tab characters, displayed this many columns wide.
    Tabs(usize),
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
            Indentation::Tabs(width) | Indentation::Spaces(width) => width.max(1),
        }
    }

    /// One level of indentation as text.
    pub fn unit(self) -> String {
        match self {
            Indentation::Tabs(_) => "\t".into(),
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
                Indentation::Tabs(_) => "\t".to_string(),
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

    /// What the first lines of the file indent with: tabs (shown
    /// `tab_width` wide) when most indented lines start with a tab, else
    /// spaces of the most frequent step between neighbouring lines. `None`
    /// when nothing is indented, so the settings decide.
    pub fn detect_indentation(&self, tab_width: usize) -> Option<Indentation> {
        let mut tab_lines = 0;
        let mut space_lines = 0;
        // How often the indentation changes by 2..=8 spaces between lines.
        // A step of one is comment alignment (` * `), not a level.
        let mut steps = [0usize; 9];
        let mut previous: Option<usize> = None;
        for line in self.text.lines().take(DETECTION_LINES) {
            let leading = LeadingWhitespace::of(line.chars());
            if leading.blank {
                continue;
            }
            if leading.tabs > 0 {
                tab_lines += 1;
                previous = None;
                continue;
            }
            if leading.spaces > 0 {
                space_lines += 1;
            }
            if let Some(previous) = previous {
                let step = previous.abs_diff(leading.spaces);
                if (2..steps.len()).contains(&step) {
                    steps[step] += 1;
                }
            }
            previous = Some(leading.spaces);
        }
        if tab_lines > space_lines {
            return Some(Indentation::Tabs(tab_width));
        }
        let (width, count) = (2..steps.len())
            .map(|width| (width, steps[width]))
            .max_by_key(|&(width, count)| (count, Reverse(width)))?;
        (count > 0).then_some(Indentation::Spaces(width))
    }

    /// Rewrites the leading whitespace of every line from the current
    /// indentation to `target`, keeping the number of levels; the rest of a
    /// level stays spaces. One undo step together with the new setting.
    pub(crate) fn convert_indentation(&mut self, target: Indentation) -> bool {
        let old_width = self.indentation.width();
        let mut changes = Vec::new();
        let mut line_start = 0;
        for line in self.text.lines() {
            let leading: String = line
                .chars()
                .take_while(|ch| *ch == ' ' || *ch == '\t')
                .collect();
            let width = leading.chars().fold(0, |column, ch| match ch {
                '\t' => (column / old_width + 1) * old_width,
                _ => column + 1,
            });
            let converted = format!(
                "{}{}",
                target.unit().repeat(width / old_width),
                " ".repeat(width % old_width)
            );
            if converted != leading {
                let end = line_start + leading.chars().count();
                changes.push(Change {
                    start: line_start,
                    end,
                    text: converted,
                });
            }
            line_start += line.len_chars();
        }
        if changes.is_empty() {
            // Nothing in the file changes, so this is only the setting.
            let changed = self.indentation != target;
            self.indentation = target;
            return changed;
        }
        let mut meta = self.meta();
        meta.indentation = target;
        self.transact_with_meta(EditKind::Other, false, changes, map_selections, meta)
    }

    /// Every line touched by a selection, once, in order. A selection that
    /// ends at the start of a line does not include that line.
    pub(crate) fn selected_lines(&self) -> Vec<usize> {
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

/// The whitespace a line starts with.
struct LeadingWhitespace {
    spaces: usize,
    tabs: usize,
    /// The line has nothing but whitespace.
    blank: bool,
}

impl LeadingWhitespace {
    fn of(chars: impl Iterator<Item = char>) -> Self {
        let mut leading = Self {
            spaces: 0,
            tabs: 0,
            blank: true,
        };
        for ch in chars {
            match ch {
                ' ' => leading.spaces += 1,
                '\t' => leading.tabs += 1,
                '\r' | '\n' => break,
                _ => {
                    leading.blank = false;
                    break;
                }
            }
        }
        leading
    }
}

/// Selections mapped through a transaction, keeping the primary one.
pub(crate) fn map_selections(applied: &Applied, before: &Selections) -> Selections {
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
        assert_eq!(Indentation::Tabs(8).unit(), "\t");
        assert_eq!(Indentation::Spaces(2).unit(), "  ");
    }
}
