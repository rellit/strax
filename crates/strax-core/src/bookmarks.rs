//! Bookmarks (GOAL.md, M25): marked lines, as in Notepad++. A bookmark
//! stays with its line while text is edited around it; it is no part of
//! the text, so setting one changes neither the undo history nor the saved
//! state.

use std::collections::BTreeSet;

use crate::document::Document;
use crate::history::EditKind;
use crate::indent::map_selections;
use crate::lines::runs_of;
use crate::search::SearchQuery;
use crate::selection::{Selection, Selections};

impl Document {
    /// The bookmarked lines, counted from 0.
    pub fn bookmarks(&self) -> &BTreeSet<usize> {
        &self.bookmarks
    }

    /// Bookmarks exactly `lines`, as when a session is restored; lines
    /// beyond the text are dropped.
    pub fn set_bookmarks(&mut self, lines: impl IntoIterator<Item = usize>) {
        let count = self.len_lines();
        self.bookmarks = lines.into_iter().filter(|&line| line < count).collect();
        self.revision += 1;
    }

    /// The bookmarked lines, each with its line ending; the last line of
    /// the text gets the document's line ending, so the lines can be
    /// pasted as lines.
    pub fn bookmarked_text(&self) -> String {
        let mut text = String::new();
        for &line in &self.bookmarks {
            let line = self.line(line);
            text.push_str(&line.text);
            text.push_str(line.ending.unwrap_or(self.line_ending).as_str());
        }
        text
    }

    /// Ctrl+F2: bookmarks the line of every cursor, or removes the
    /// bookmark from it. A line with several cursors is toggled once.
    pub(crate) fn toggle_bookmarks(&mut self) -> bool {
        let lines: BTreeSet<usize> = self
            .selections
            .iter()
            .map(|selection| self.text.char_to_line(selection.head))
            .collect();
        for line in lines {
            if !self.bookmarks.remove(&line) {
                self.bookmarks.insert(line);
            }
        }
        self.revision += 1;
        true
    }

    /// A click beside a line number: bookmarks `line` or removes its
    /// bookmark; the cursors stay. A line beyond the text changes nothing.
    pub(crate) fn toggle_bookmark_on(&mut self, line: usize) -> bool {
        if line >= self.len_lines() {
            return false;
        }
        if !self.bookmarks.remove(&line) {
            self.bookmarks.insert(line);
        }
        self.revision += 1;
        true
    }

    /// F2 and Shift+F2: a single cursor at the start of the next or the
    /// previous bookmarked line, wrapping around the end of the text.
    pub(crate) fn go_to_bookmark(&mut self, forward: bool) -> bool {
        let line = self.text.char_to_line(self.selections.primary().head);
        let target = if forward {
            self.bookmarks
                .range(line + 1..)
                .next()
                .or_else(|| self.bookmarks.first())
        } else {
            self.bookmarks
                .range(..line)
                .next_back()
                .or_else(|| self.bookmarks.last())
        };
        let Some(&target) = target else {
            return false;
        };
        let position = self.text.line_to_char(target);
        self.set_cursor_step(Selections::single(Selection::cursor(position)))
    }

    /// Bookmarks every line on which a match starts. A query that is not
    /// valid changes nothing.
    pub(crate) fn bookmark_matches(&mut self, query: &SearchQuery) -> bool {
        let Ok(matches) = self.find_all(query) else {
            return false;
        };
        let before = self.bookmarks.len();
        for range in matches {
            self.bookmarks.insert(self.text.char_to_line(range.start));
        }
        self.revision += 1;
        self.bookmarks.len() != before
    }

    /// Bookmarks every line without a bookmark and removes the others.
    pub(crate) fn invert_bookmarks(&mut self) -> bool {
        self.bookmarks = (0..self.real_lines())
            .filter(|line| !self.bookmarks.contains(line))
            .collect();
        self.revision += 1;
        true
    }

    pub(crate) fn clear_bookmarks(&mut self) -> bool {
        if self.bookmarks.is_empty() {
            return false;
        }
        self.bookmarks.clear();
        self.revision += 1;
        true
    }

    /// Deletes the bookmarked lines, or all others, as one undo step.
    pub(crate) fn delete_lines_by_bookmark(&mut self, bookmarked: bool) -> bool {
        let lines: Vec<usize> = (0..self.real_lines())
            .filter(|line| self.bookmarks.contains(line) == bookmarked)
            .collect();
        if lines.is_empty() {
            return false;
        }
        let changes = runs_of(&lines)
            .into_iter()
            .map(|(first, last)| self.lines_deletion(first, last))
            .collect();
        if !self.transact(EditKind::Other, false, changes, map_selections) {
            return false;
        }
        if bookmarked {
            self.bookmarks.clear();
        }
        true
    }

    /// The lines that inverting and deleting look at: the empty line after
    /// a final line break is only the end of the line before it.
    fn real_lines(&self) -> usize {
        let lines = self.len_lines();
        if lines > 1 && self.line_content_len(lines - 1) == 0 {
            lines - 1
        } else {
            lines
        }
    }

    /// Moves the bookmarks after an edit at `start_line`: lines that were
    /// removed up to `end_line` hand their bookmarks to `start_line`, and
    /// the lines after them move by `delta`. Text inserted at the very
    /// start of a line pushes that line's bookmark down with it.
    pub(crate) fn move_bookmarks(
        &mut self,
        start_line: usize,
        end_line: usize,
        delta: isize,
        pushed: bool,
    ) {
        if delta == 0 && start_line == end_line {
            return;
        }
        let after = self.bookmarks.split_off(&start_line);
        for line in after {
            let moved = if line > end_line || (pushed && line == start_line) {
                line.saturating_add_signed(delta).max(start_line)
            } else {
                start_line
            };
            self.bookmarks.insert(moved);
        }
        self.revision += 1;
    }

    /// After the whole text was replaced at once: bookmarks beyond the
    /// text are dropped.
    pub(crate) fn keep_bookmarks_in_text(&mut self) {
        let count = self.len_lines();
        self.bookmarks.retain(|&line| line < count);
    }
}
