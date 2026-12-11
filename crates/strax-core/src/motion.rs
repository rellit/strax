//! Moving cursors: arrows, words, lines, pages, clicks.

use crate::command::Motion;
use crate::document::Document;
use crate::grapheme::{next_boundary, prev_boundary};
use crate::selection::{Selection, Selections};
use crate::word;

impl Document {
    pub(crate) fn move_cursors(&mut self, motion: Motion, extend: bool) -> bool {
        let moved = self
            .selections
            .map(|selection| self.moved(*selection, motion, extend));
        self.set_cursor_step(moved)
    }

    /// Moves the head of every selection to its place in `heads`, in the
    /// order of the text; a list of another length changes nothing.
    pub(crate) fn set_heads(&mut self, heads: &[(usize, usize)], extend: bool) -> bool {
        if heads.len() != self.selections.len() {
            return false;
        }
        let mut places = heads.iter();
        let moved = self.selections.map(|selection| {
            let &(line, column) = places.next().unwrap_or(&(0, 0));
            let head = self.position_of(line, column);
            Selection {
                anchor: if extend { selection.anchor } else { head },
                head,
                goal_column: None,
            }
        });
        self.set_cursor_step(moved)
    }

    pub(crate) fn place_cursor(&mut self, line: usize, column: usize, extend: bool) -> bool {
        let position = self.position_of(line, column);
        let primary = *self.selections.primary();
        let selection = Selection {
            anchor: if extend { primary.anchor } else { position },
            head: position,
            goal_column: None,
        };
        self.set_cursor_step(Selections::single(selection))
    }

    pub(crate) fn select_all(&mut self) -> bool {
        let all = Selection {
            anchor: 0,
            head: self.len_chars(),
            goal_column: None,
        };
        self.set_cursor_step(Selections::single(all))
    }

    /// The char index of a line and character column, clamped to the text.
    pub(crate) fn position_of(&self, line: usize, column: usize) -> usize {
        let line = line.min(self.len_lines() - 1);
        self.text.line_to_char(line) + column.min(self.line_content_len(line))
    }

    fn moved(&self, selection: Selection, motion: Motion, extend: bool) -> Selection {
        let slice = self.text.slice(..);
        let collapse = !extend && !selection.is_empty();
        let (head, goal_column) = match motion {
            Motion::Left if collapse => (selection.start(), None),
            Motion::Right if collapse => (selection.end(), None),
            Motion::Left => (prev_boundary(&slice, selection.head), None),
            Motion::Right => (next_boundary(&slice, selection.head), None),
            Motion::WordLeft => (word::previous_word_start(&slice, selection.head), None),
            Motion::WordRight => (word::next_word_end(&slice, selection.head), None),
            Motion::Up => self.vertical(selection, -1),
            Motion::Down => self.vertical(selection, 1),
            Motion::PageUp(lines) => self.vertical(selection, -(lines.max(1) as isize)),
            Motion::PageDown(lines) => self.vertical(selection, lines.max(1) as isize),
            Motion::LineStart => (self.smart_line_start(selection.head), None),
            Motion::LineEnd => {
                let line = self.text.char_to_line(selection.head);
                (
                    self.text.line_to_char(line) + self.line_content_len(line),
                    None,
                )
            }
            Motion::DocumentStart => (0, None),
            Motion::DocumentEnd => (self.len_chars(), None),
        };
        Selection {
            anchor: if extend { selection.anchor } else { head },
            head,
            goal_column,
        }
    }

    /// First non-blank character of the line; from there, column 0.
    fn smart_line_start(&self, head: usize) -> usize {
        let line = self.text.char_to_line(head);
        let line_start = self.text.line_to_char(line);
        let first_non_blank = line_start
            + self
                .text
                .line(line)
                .chars()
                .take(self.line_content_len(line))
                .take_while(|ch| ch.is_whitespace())
                .count();
        if head == first_non_blank {
            line_start
        } else {
            first_non_blank
        }
    }

    /// Moves `lines` lines up (negative) or down, keeping the visual column.
    pub(crate) fn vertical(&self, selection: Selection, lines: isize) -> (usize, Option<usize>) {
        let line = self.text.char_to_line(selection.head);
        let goal = selection
            .goal_column
            .unwrap_or_else(|| self.visual_column(selection.head));
        let last_line = self.len_lines() - 1;
        if lines < 0 && line == 0 {
            return (0, None);
        }
        if lines > 0 && line == last_line {
            return (self.len_chars(), None);
        }
        let target = if self.folds.is_empty() {
            line.saturating_add_signed(lines).min(last_line)
        } else {
            match self.visible_line_away(line, lines) {
                Some(target) => target,
                // Only folded lines below: to the end of this line.
                None => {
                    return (
                        self.text.line_to_char(line) + self.line_content_len(line),
                        None,
                    );
                }
            }
        };
        (self.char_at_visual_column(target, goal), Some(goal))
    }

    /// Visual column of `char_idx` in its line: tabs reach the next tab stop,
    /// every other grapheme cluster counts one.
    pub(crate) fn visual_column(&self, char_idx: usize) -> usize {
        let slice = self.text.slice(..);
        let line = self.text.char_to_line(char_idx);
        let mut position = self.text.line_to_char(line);
        let mut column = 0;
        while position < char_idx {
            column = self.advance(column, slice.char(position));
            position = next_boundary(&slice, position);
        }
        column
    }

    /// The char index in `line` at visual column `goal`, or the line end.
    pub(crate) fn char_at_visual_column(&self, line: usize, goal: usize) -> usize {
        let slice = self.text.slice(..);
        let line_start = self.text.line_to_char(line);
        let line_end = line_start + self.line_content_len(line);
        let mut position = line_start;
        let mut column = 0;
        while position < line_end {
            let next_column = self.advance(column, slice.char(position));
            if next_column > goal {
                break;
            }
            column = next_column;
            position = next_boundary(&slice, position);
        }
        position.min(line_end)
    }

    fn advance(&self, column: usize, ch: char) -> usize {
        let tab_width = self.tab_width();
        if ch == '\t' {
            (column / tab_width + 1) * tab_width
        } else {
            column + 1
        }
    }
}
