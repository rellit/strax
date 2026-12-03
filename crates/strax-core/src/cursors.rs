//! Several cursors: adding and removing them, occurrences, column selection
//! and taking back cursor steps.

use std::ops::Range;

use crate::document::Document;
use crate::selection::{Selection, Selections};
use crate::word;

impl Document {
    /// Alt+Click: removes the cursor at that position, else adds one there
    /// and makes it primary. The last cursor is never removed.
    pub(crate) fn toggle_cursor(&mut self, line: usize, column: usize) -> bool {
        let position = self.position_of(line, column);
        let mut ranges: Vec<Selection> = self.selections.iter().copied().collect();
        let existing = ranges
            .iter()
            .position(|selection| selection.is_empty() && selection.head == position);
        match existing {
            Some(_) if ranges.len() == 1 => return false,
            Some(index) => {
                ranges.remove(index);
            }
            None => ranges.push(Selection::cursor(position)),
        }
        self.set_cursor_step(Selections::new(ranges))
    }

    /// Adds a cursor one line above (`-1`) or below (`1`) every cursor. The
    /// new outermost cursor becomes primary.
    pub(crate) fn add_cursor_vertically(&mut self, direction: isize) -> bool {
        let mut ranges: Vec<Selection> = self.selections.iter().copied().collect();
        let mut added = Vec::new();
        for selection in &ranges {
            let line = self.text.char_to_line(selection.head);
            let beyond =
                (direction < 0 && line == 0) || (direction > 0 && line + 1 >= self.len_lines());
            if beyond {
                continue;
            }
            let (head, goal) = self.vertical(Selection::cursor(selection.head), direction);
            let goal = selection.goal_column.or(goal);
            let head = goal.map_or(head, |goal| {
                self.char_at_visual_column(self.text.char_to_line(head), goal)
            });
            added.push(Selection {
                anchor: head,
                head,
                goal_column: goal,
            });
        }
        if added.is_empty() {
            return false;
        }
        // The outermost new cursor is the last one, so it becomes primary.
        added.sort_by_key(|selection| selection.head);
        if direction < 0 {
            added.reverse();
        }
        ranges.extend(added);
        self.set_cursor_step(Selections::new(ranges))
    }

    /// Ctrl+D. Without any selection, selects the word at every cursor.
    /// Otherwise adds the next occurrence of the primary selection.
    pub(crate) fn add_next_occurrence(&mut self) -> bool {
        if self.selections.iter().all(Selection::is_empty) {
            return self.select_words();
        }
        let primary = *self.selections.primary();
        let Some(found) = self.next_occurrence(primary.range()) else {
            return false;
        };
        let mut ranges: Vec<Selection> = self.selections.iter().copied().collect();
        ranges.push(Selection {
            anchor: found.start,
            head: found.end,
            goal_column: None,
        });
        let word_search = self.word_search;
        let changed = self.set_cursor_step(Selections::new(ranges));
        self.word_search = word_search;
        changed
    }

    /// Ctrl+K Ctrl+D: drops the primary selection and adds the occurrence
    /// after it.
    pub(crate) fn skip_occurrence(&mut self) -> bool {
        let primary = *self.selections.primary();
        if primary.is_empty() {
            return false;
        }
        let Some(found) = self.next_occurrence(primary.range()) else {
            return false;
        };
        let mut ranges: Vec<Selection> = self
            .selections
            .iter()
            .enumerate()
            .filter(|&(index, _)| index != self.selections.primary_index())
            .map(|(_, selection)| *selection)
            .collect();
        ranges.push(Selection {
            anchor: found.start,
            head: found.end,
            goal_column: None,
        });
        let word_search = self.word_search;
        let changed = self.set_cursor_step(Selections::new(ranges));
        self.word_search = word_search;
        changed
    }

    /// Ctrl+Shift+L: every occurrence of the primary selection (or of the
    /// word at the cursor) becomes a selection.
    pub(crate) fn select_all_occurrences(&mut self) -> bool {
        let primary = *self.selections.primary();
        let (needle, whole_word) = if primary.is_empty() {
            match word::word_at(&self.text.slice(..), primary.head) {
                Some(range) => (range, true),
                None => return false,
            }
        } else {
            (primary.range(), false)
        };
        let ranges = self.occurrences(needle.clone(), whole_word);
        let Some(primary_index) = ranges.iter().position(|range| *range == needle) else {
            return false;
        };
        let selections: Vec<Selection> = ranges
            .into_iter()
            .map(|range| Selection {
                anchor: range.start,
                head: range.end,
                goal_column: None,
            })
            .collect();
        self.set_cursor_step(Selections::with_primary(selections, primary_index))
    }

    /// Shift+Alt+I: a cursor at the end of every line touched by a selection.
    pub(crate) fn cursors_at_line_ends(&mut self) -> bool {
        let mut cursors = Vec::new();
        for selection in self.selections.iter() {
            let first = self.text.char_to_line(selection.start());
            let last = self.text.char_to_line(selection.end());
            for line in first..=last {
                let end = self.text.line_to_char(line) + self.line_content_len(line);
                cursors.push(Selection::cursor(end));
            }
        }
        self.set_cursor_step(Selections::new(cursors))
    }

    /// A box between two (line, visual column) points: one selection per
    /// line; lines shorter than the box get a cursor at their end.
    pub(crate) fn column_select(&mut self, anchor: (usize, usize), head: (usize, usize)) -> bool {
        let last_line = self.len_lines() - 1;
        let (anchor_line, head_line) = (anchor.0.min(last_line), head.0.min(last_line));
        let lines: Vec<usize> = if anchor_line <= head_line {
            (anchor_line..=head_line).collect()
        } else {
            (head_line..=anchor_line).rev().collect()
        };
        let selections: Vec<Selection> = lines
            .into_iter()
            .map(|line| Selection {
                anchor: self.char_at_visual_column(line, anchor.1),
                head: self.char_at_visual_column(line, head.1),
                goal_column: Some(head.1),
            })
            .collect();
        self.set_cursor_step(Selections::new(selections))
    }

    /// Ctrl+U: back to the cursors before the last cursor step.
    pub(crate) fn undo_cursor(&mut self) -> bool {
        match self.cursor_history.pop() {
            Some(previous) => {
                self.selections = previous;
                self.history.seal();
                true
            }
            None => false,
        }
    }

    /// Esc: only the primary cursor stays; a single selection is cleared.
    pub(crate) fn single_cursor(&mut self) -> bool {
        let primary = *self.selections.primary();
        let single = if self.selections.len() > 1 {
            primary
        } else {
            Selection::cursor(primary.head)
        };
        self.set_cursor_step(Selections::single(single))
    }

    fn select_words(&mut self) -> bool {
        let text = self.text.slice(..);
        let selections: Vec<Selection> = self
            .selections
            .iter()
            .map(|selection| match word::word_at(&text, selection.head) {
                Some(range) => Selection {
                    anchor: range.start,
                    head: range.end,
                    goal_column: None,
                },
                None => *selection,
            })
            .collect();
        let primary = self.selections.primary_index();
        let changed = self.set_cursor_step(Selections::with_primary(selections, primary));
        self.word_search = changed;
        changed
    }

    /// The next occurrence of the text in `needle` after it, wrapping around,
    /// that is not selected yet.
    fn next_occurrence(&self, needle: Range<usize>) -> Option<Range<usize>> {
        let all = self.occurrences(needle.clone(), self.word_search);
        let selected = |range: &Range<usize>| {
            self.selections
                .iter()
                .any(|selection| selection.range() == *range)
        };
        all.iter()
            .filter(|range| range.start >= needle.end)
            .chain(all.iter().filter(|range| range.start < needle.end))
            .find(|range| !selected(range))
            .cloned()
    }

    /// Every occurrence of the text in `needle` (case-sensitive), in order.
    pub(crate) fn occurrences(&self, needle: Range<usize>, whole_word: bool) -> Vec<Range<usize>> {
        let pattern = self.text.slice(needle).to_string();
        if pattern.is_empty() {
            return Vec::new();
        }
        let snapshot = self.snapshot();
        let slice = self.text.slice(..);
        let pattern_chars = pattern.chars().count();
        let mut found = Vec::new();
        let mut char_at = 0;
        let mut byte_at = 0;
        for (byte, _) in snapshot.match_indices(&pattern) {
            char_at += snapshot[byte_at..byte].chars().count();
            byte_at = byte;
            let range = char_at..char_at + pattern_chars;
            if !whole_word || word::is_whole_word(&slice, range.clone()) {
                found.push(range);
            }
        }
        found
    }
}
