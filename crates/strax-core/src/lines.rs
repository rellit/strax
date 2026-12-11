//! Line tools: go to line, duplicate, delete, sort, change case, and clean
//! up (duplicate lines, trailing whitespace, empty lines). Every tool is one
//! undo step.

use std::collections::HashSet;

use crate::document::Document;
use crate::history::EditKind;
use crate::indent::map_selections;
use crate::selection::{Selection, Selections};
use crate::transaction::Change;
use crate::word;

/// Upper or lower case for [`crate::Command::ChangeCase`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Case {
    Upper,
    Lower,
}

/// Reads "line" or "line:column" (also "line,column"), 1-based as the user
/// types them, and returns 0-based line and column.
pub fn parse_go_to(input: &str) -> Option<(usize, usize)> {
    let mut parts = input.trim().splitn(2, [':', ',']);
    let line: usize = parts.next()?.trim().parse().ok()?;
    let column: usize = match parts.next() {
        Some(column) => column.trim().parse().ok()?,
        None => 1,
    };
    Some((line.checked_sub(1)?, column.checked_sub(1)?))
}

impl Document {
    /// Copies the lines of every selection below them; the selections move
    /// into the copy.
    pub(crate) fn duplicate_lines(&mut self) -> bool {
        let blocks = self.selection_blocks();
        let eol = self.line_ending.as_str();
        let mut changes = Vec::with_capacity(blocks.len());
        // Per block: where the copy starts inside the inserted text.
        let mut copy_offsets = Vec::with_capacity(blocks.len());
        for &(first, last) in &blocks {
            let start = self.text.line_to_char(first);
            if self.line(last).ending.is_some() {
                let end = self.text.line_to_char(last + 1);
                changes.push(Change::insert(end, self.text.slice(start..end).to_string()));
                copy_offsets.push(0);
            } else {
                let end = self.len_chars();
                let text = format!("{eol}{}", self.text.slice(start..end));
                changes.push(Change::insert(end, text));
                copy_offsets.push(eol.chars().count());
            }
        }
        let block_of = self.block_of_each_selection(&blocks);
        let starts: Vec<usize> = blocks
            .iter()
            .map(|&(first, _)| self.text.line_to_char(first))
            .collect();
        self.transact(EditKind::Other, false, changes, |applied, before| {
            let into_copy = |index: usize, position: usize| {
                applied.start_of(index) + copy_offsets[index] + position - starts[index]
            };
            let moved = before
                .iter()
                .zip(&block_of)
                .map(|(selection, &index)| Selection {
                    anchor: into_copy(index, selection.anchor),
                    head: into_copy(index, selection.head),
                    goal_column: None,
                })
                .collect();
            Selections::with_primary(moved, before.primary_index())
        })
    }

    /// Deletes every line a selection touches. Cursors keep their column on
    /// the line that takes the place of the deleted ones.
    pub(crate) fn delete_lines(&mut self) -> bool {
        let lines = self.selected_lines();
        let runs = runs_of(&lines);
        let changes: Vec<Change> = runs
            .iter()
            .map(|&(first, last)| self.lines_deletion(first, last))
            .collect();
        // Where each selection's cursor lands: (line in the new text, column).
        let mut targets = Vec::with_capacity(self.selections.len());
        for selection in self.selections.iter() {
            let (line, column) = self.char_to_line_col(selection.head);
            let removed_before: usize = runs
                .iter()
                .take_while(|&&(_, last)| last < line)
                .map(|&(first, last)| last - first + 1)
                .sum();
            let run = runs
                .iter()
                .find(|&&(first, last)| (first..=last).contains(&line));
            let new_line = match run {
                Some(&(first, last)) if self.line(last).ending.is_none() => first.saturating_sub(1),
                Some(&(first, _)) => first,
                None => line,
            } - removed_before;
            targets.push((new_line, column));
        }
        let primary = self.selections.primary_index();
        if !self.transact(EditKind::Other, false, changes, map_selections) {
            return false;
        }
        let cursors = targets
            .into_iter()
            .map(|(line, column)| {
                let line = line.min(self.len_lines() - 1);
                let column = column.min(self.line_content_len(line));
                Selection::cursor(self.text.line_to_char(line) + column)
            })
            .collect();
        self.replace_selections_after_edit(Selections::with_primary(cursors, primary));
        true
    }

    /// Sorts the selected lines (every line when nothing is selected); each
    /// line ending stays where it was, so mixed endings are not reshuffled.
    pub(crate) fn sort_lines(&mut self, descending: bool) -> bool {
        let changes = self
            .tool_blocks()
            .into_iter()
            .map(|(first, last)| {
                let mut contents: Vec<String> = (first..=last)
                    .map(|line| self.line(line).text.into_owned())
                    .collect();
                contents.sort();
                if descending {
                    contents.reverse();
                }
                self.rebuild_block(first, last, &contents)
            })
            .collect();
        self.transact(EditKind::Other, false, changes, map_selections)
    }

    /// Upper or lower case for every selection, or the word at a cursor.
    /// Cursors stay where they were inside the word.
    pub(crate) fn change_case(&mut self, case: Case) -> bool {
        let slice = self.text.slice(..);
        let mut changes: Vec<Change> = Vec::new();
        // Per selection: the change it belongs to and that change's range.
        let mut owners = Vec::with_capacity(self.selections.len());
        for selection in self.selections.iter() {
            let range = if selection.is_empty() {
                word::word_at(&slice, selection.head)
            } else {
                Some(selection.range())
            };
            let Some(range) = range else {
                owners.push(None);
                continue;
            };
            let overlaps = changes.last().is_some_and(|last| range.start < last.end);
            if !overlaps {
                let text = slice.slice(range.clone()).to_string();
                let text = match case {
                    Case::Upper => text.to_uppercase(),
                    Case::Lower => text.to_lowercase(),
                };
                changes.push(Change {
                    start: range.start,
                    end: range.end,
                    text,
                });
            }
            owners.push(Some((changes.len() - 1, range)));
        }
        self.transact(EditKind::Other, false, changes, |applied, before| {
            let mapped = before
                .iter()
                .zip(&owners)
                .map(|(selection, owner)| match owner {
                    None => applied.map_selection(selection),
                    Some((index, _)) if !selection.is_empty() => {
                        let (start, end) = (applied.start_of(*index), applied.end_of(*index));
                        let forward = selection.anchor <= selection.head;
                        let (anchor, head) = if forward { (start, end) } else { (end, start) };
                        Selection {
                            anchor,
                            head,
                            goal_column: None,
                        }
                    }
                    Some((index, range)) => {
                        let offset = selection.head - range.start;
                        let head = (applied.start_of(*index) + offset).min(applied.end_of(*index));
                        Selection::cursor(head)
                    }
                })
                .collect();
            Selections::with_primary(mapped, before.primary_index())
        })
    }

    /// Removes lines that appeared before in the same block, keeping the
    /// first of each.
    pub(crate) fn remove_duplicate_lines(&mut self) -> bool {
        let mut changes = Vec::new();
        for (first, last) in self.tool_blocks() {
            let mut seen = HashSet::new();
            for line in first..=last {
                if !seen.insert(self.line(line).text.into_owned()) {
                    changes.push(self.lines_deletion(line, line));
                }
            }
        }
        self.transact(EditKind::Other, false, changes, map_selections)
    }

    /// Removes spaces and tabs (any whitespace) at the end of lines.
    pub(crate) fn trim_trailing_whitespace(&mut self) -> bool {
        let changes = self
            .tool_lines()
            .into_iter()
            .filter_map(|line| {
                let content = self.line(line).text;
                let kept = content.trim_end().chars().count();
                let len = content.chars().count();
                let start = self.text.line_to_char(line);
                (kept < len).then(|| Change::delete(start + kept, start + len))
            })
            .collect();
        self.transact(EditKind::Other, false, changes, map_selections)
    }

    /// Removes lines that are empty or contain only whitespace.
    pub(crate) fn remove_empty_lines(&mut self) -> bool {
        let changes = self
            .tool_lines()
            .into_iter()
            .filter(|&line| self.line(line).text.trim().is_empty())
            .map(|line| self.lines_deletion(line, line))
            .collect();
        self.transact(EditKind::Other, false, changes, map_selections)
    }

    /// Deleting the lines `first..=last` with their line endings; at the end
    /// of the document the line ending before them goes instead.
    pub(crate) fn lines_deletion(&self, first: usize, last: usize) -> Change {
        let start = self.text.line_to_char(first);
        if self.line(last).ending.is_some() {
            return Change::delete(start, self.text.line_to_char(last + 1));
        }
        let before = match first.checked_sub(1) {
            Some(previous) => self.line(previous).ending.map_or(0, |e| e.as_str().len()),
            None => 0,
        };
        Change::delete(start - before, self.len_chars())
    }

    /// The block `first..=last` with new line contents and the old endings.
    fn rebuild_block(&self, first: usize, last: usize, contents: &[String]) -> Change {
        let mut text = String::new();
        for (line, content) in (first..=last).zip(contents) {
            text.push_str(content);
            if line < last
                && let Some(ending) = self.line(line).ending
            {
                text.push_str(ending.as_str());
            }
        }
        let start = self.text.line_to_char(first);
        let end = self.text.line_to_char(last) + self.line_content_len(last);
        Change { start, end, text }
    }

    /// Per selection, merged where they share lines: first and last line.
    fn selection_blocks(&self) -> Vec<(usize, usize)> {
        let mut blocks: Vec<(usize, usize)> = Vec::new();
        for selection in self.selections.iter() {
            let (first, last) = self.lines_of(selection);
            match blocks.last_mut() {
                Some(block) if first <= block.1 => block.1 = block.1.max(last),
                _ => blocks.push((first, last)),
            }
        }
        blocks
    }

    fn block_of_each_selection(&self, blocks: &[(usize, usize)]) -> Vec<usize> {
        self.selections
            .iter()
            .map(|selection| {
                let (first, _) = self.lines_of(selection);
                blocks
                    .iter()
                    .position(|&(start, end)| (start..=end).contains(&first))
                    .unwrap_or(0)
            })
            .collect()
    }

    /// First and last line of a selection; one that ends at the start of a
    /// line does not include that line.
    fn lines_of(&self, selection: &Selection) -> (usize, usize) {
        let first = self.text.char_to_line(selection.start());
        let mut last = self.text.char_to_line(selection.end());
        if last > first && self.text.line_to_char(last) == selection.end() {
            last -= 1;
        }
        (first, last)
    }

    /// The lines a text tool works on: those of the non-empty selections,
    /// or every line when nothing is selected. The empty line after a final
    /// line break is not a line of its own here.
    fn tool_lines(&self) -> Vec<usize> {
        if self.selections.iter().all(Selection::is_empty) {
            let mut last = self.len_lines() - 1;
            if last > 0 && self.line_content_len(last) == 0 {
                last -= 1;
            }
            return (0..=last).collect();
        }
        let mut lines: Vec<usize> = Vec::new();
        for selection in self.selections.iter().filter(|s| !s.is_empty()) {
            let (first, last) = self.lines_of(selection);
            let after = lines
                .last()
                .map_or(first, |&previous| first.max(previous + 1));
            lines.extend(after..=last);
        }
        lines
    }

    /// [`Document::tool_lines`] as runs of consecutive lines.
    fn tool_blocks(&self) -> Vec<(usize, usize)> {
        runs_of(&self.tool_lines())
    }
}

/// Consecutive lines grouped into (first, last) runs.
pub(crate) fn runs_of(lines: &[usize]) -> Vec<(usize, usize)> {
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for &line in lines {
        match runs.last_mut() {
            Some(run) if run.1 + 1 == line => run.1 = line,
            _ => runs.push((line, line)),
        }
    }
    runs
}
