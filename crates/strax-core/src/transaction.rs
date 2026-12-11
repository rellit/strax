//! Changing the text: a transaction applies several replacements at once,
//! records them as one undo step and maps positions through them.

use crate::document::Document;
use crate::history::{Edit, EditKind, Edits, Entry, Meta};
use crate::line_ending::LineEndingStats;
use crate::selection::{Selection, Selections};

/// Replace the chars `start..end` (in the text before the transaction).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Change {
    pub start: usize,
    pub end: usize,
    pub text: String,
}

impl Change {
    pub fn insert(at: usize, text: impl Into<String>) -> Self {
        Self {
            start: at,
            end: at,
            text: text.into(),
        }
    }

    pub fn delete(start: usize, end: usize) -> Self {
        Self {
            start,
            end,
            text: String::new(),
        }
    }
}

/// The changes of a transaction as they were applied, to map old positions to
/// new ones.
pub(crate) struct Applied {
    /// Per change: old start, old end, new start, inserted length (chars).
    spans: Vec<(usize, usize, usize, usize)>,
}

impl Applied {
    /// Where the inserted text of change `index` ends in the new text.
    pub fn end_of(&self, index: usize) -> usize {
        let (_, _, start, len) = self.spans[index];
        start + len
    }

    /// Where the inserted text of change `index` starts in the new text.
    pub fn start_of(&self, index: usize) -> usize {
        self.spans[index].2
    }

    /// The new position of an old one. A position inside a replaced range,
    /// or where text was inserted, moves behind the new text; one at the
    /// start of a replaced range stays at its start.
    pub fn map(&self, position: usize) -> usize {
        let mut delta: isize = 0;
        for &(start, end, new_start, len) in &self.spans {
            if position < start {
                break;
            }
            if position == start && start != end {
                return new_start;
            }
            if position <= end {
                return new_start + len;
            }
            delta += len as isize - (end - start) as isize;
        }
        position.saturating_add_signed(delta)
    }

    /// The new position of the character at an old position, or `None` if a
    /// change removed it.
    pub fn map_char(&self, position: usize) -> Option<usize> {
        let mut delta: isize = 0;
        for &(start, end, _, len) in &self.spans {
            if position < start {
                break;
            }
            if position < end {
                return None;
            }
            delta += len as isize - (end - start) as isize;
        }
        Some(position.saturating_add_signed(delta))
    }

    pub fn map_selection(&self, selection: &Selection) -> Selection {
        Selection {
            anchor: self.map(selection.anchor),
            head: self.map(selection.head),
            goal_column: None,
        }
    }
}

impl Document {
    /// Applies `changes` (sorted by start; overlapping ones are clamped) as
    /// one transaction and sets the selections `after` computes. Returns
    /// whether text or selections changed.
    pub(crate) fn transact(
        &mut self,
        kind: EditKind,
        ends_with_whitespace: bool,
        changes: Vec<Change>,
        after: impl FnOnce(&Applied, &Selections) -> Selections,
    ) -> bool {
        let meta = self.meta();
        self.transact_with_meta(kind, ends_with_whitespace, changes, after, meta)
    }

    /// Like [`Document::transact`], and sets encoding, line ending and
    /// indentation to `meta` in the same undo step.
    pub(crate) fn transact_with_meta(
        &mut self,
        kind: EditKind,
        ends_with_whitespace: bool,
        changes: Vec<Change>,
        after: impl FnOnce(&Applied, &Selections) -> Selections,
        meta: Meta,
    ) -> bool {
        if self.read_only {
            return false;
        }
        let meta_before = self.meta();
        let before = self.selections.clone();
        let mut edits = Vec::new();
        let mut spans = Vec::with_capacity(changes.len());
        let mut delta: isize = 0;
        let mut previous_end = 0;
        // Changes are given in positions of the text before the transaction.
        let len = self.text.len_chars();
        for change in changes {
            let start = change.start.max(previous_end).min(len);
            let end = change.end.max(start).min(len);
            previous_end = end;
            let at = start.saturating_add_signed(delta);
            let removed_len = end - start;
            let inserted_len = change.text.chars().count();
            if removed_len > 0 || inserted_len > 0 {
                let removed = self.text.slice(at..at + removed_len).to_string();
                if removed != change.text {
                    self.splice(at, &removed, &change.text);
                    edits.push(Edit {
                        at,
                        removed,
                        inserted: change.text,
                    });
                }
            }
            spans.push((start, end, at, inserted_len));
            delta += inserted_len as isize - removed_len as isize;
        }
        let applied = Applied { spans };
        self.selections = after(&applied, &before);
        self.set_meta(meta);
        if edits.is_empty() && meta == meta_before {
            return self.selections != before;
        }
        self.record(
            Edits::Ranges(edits),
            before,
            kind,
            ends_with_whitespace,
            meta_before,
        );
        true
    }

    /// Replaces the text `removed` at `at` with `inserted` and keeps the
    /// line ending counts current.
    fn splice(&mut self, at: usize, removed: &str, inserted: &str) {
        let removed_len = removed.chars().count();
        if let Some(log) = &mut self.text_changes {
            log.push(at, removed_len, inserted);
        }
        // Bookmarks and folds follow their lines; without any this costs
        // nothing.
        let marks_before = (!self.bookmarks.is_empty() || !self.folds.is_empty()).then(|| {
            let start_line = self.text.char_to_line(at);
            let pushed = removed_len == 0 && self.text.line_to_char(start_line) == at;
            let end_line = self.text.char_to_line(at + removed_len);
            (start_line, end_line, self.text.len_lines(), pushed)
        });
        self.splice_text(at, removed_len, removed, inserted);
        if self.parked.is_some() {
            self.move_parked(at, removed_len, inserted.chars().count());
        }
        if let Some((start_line, end_line, lines_before, pushed)) = marks_before {
            let delta = self.text.len_lines() as isize - lines_before as isize;
            if !self.bookmarks.is_empty() {
                self.move_bookmarks(start_line, end_line, delta, pushed);
            }
            self.move_folds(start_line, end_line, delta, pushed);
        }
    }

    fn splice_text(&mut self, at: usize, removed_len: usize, removed: &str, inserted: &str) {
        let inserted_len = inserted.chars().count();
        if !self.may_change_line_endings(at, removed_len, removed, inserted) {
            self.replace_text(at, removed_len, inserted);
            return;
        }
        // Recount with one char on each side: a CR before or an LF after can
        // pair up with or split from a break at the edge of the change.
        let window_start = at.saturating_sub(1);
        let before = self.count_line_endings(window_start, at + removed_len + 1);
        self.replace_text(at, removed_len, inserted);
        let after = self.count_line_endings(window_start, at + inserted_len + 1);
        self.line_ending_stats.replace(before, after);
    }

    fn replace_text(&mut self, at: usize, removed_len: usize, inserted: &str) {
        if removed_len > 0 {
            self.text.remove(at..at + removed_len);
        }
        if !inserted.is_empty() {
            self.text.insert(at, inserted);
        }
    }

    /// Without CR or LF in the changed text, the counts change only when the
    /// change sits between a CR and an LF: it splits or joins a CRLF. The
    /// cheap check keeps typing at many cursors fast.
    fn may_change_line_endings(
        &self,
        at: usize,
        removed_len: usize,
        removed: &str,
        inserted: &str,
    ) -> bool {
        let has_break = |text: &str| text.bytes().any(|byte| byte == b'\r' || byte == b'\n');
        has_break(removed)
            || has_break(inserted)
            || (at > 0
                && self.text.char(at - 1) == '\r'
                && self.text.get_char(at + removed_len) == Some('\n'))
    }

    fn count_line_endings(&self, start: usize, end: usize) -> LineEndingStats {
        let end = end.min(self.text.len_chars());
        LineEndingStats::scan(self.text.slice(start..end).chunks())
    }

    /// Records a transaction that has been applied; `meta_before` is the
    /// encoding, line ending and indentation before it.
    pub(crate) fn record(
        &mut self,
        edits: Edits,
        before: Selections,
        kind: EditKind,
        ends_with_whitespace: bool,
        meta_before: Meta,
    ) {
        let state_before = self.state;
        self.state = self.next_state;
        self.next_state += 1;
        self.text_revision += 1;
        self.history.record(Entry {
            edits,
            meta_before,
            meta_after: self.meta(),
            before,
            after: self.selections.clone(),
            state_before,
            state_after: self.state,
            kind,
            ends_with_whitespace,
            sealed: false,
        });
    }

    /// Replaces a range per selection (computed on the current text) in one
    /// transaction. Afterwards every cursor sits behind its inserted text.
    pub(crate) fn replace_each(
        &mut self,
        kind: EditKind,
        ends_with_whitespace: bool,
        change_for: impl Fn(&Self, &Selection) -> Change,
    ) -> bool {
        let changes: Vec<Change> = self
            .selections
            .iter()
            .map(|selection| change_for(self, selection))
            .collect();
        let count = changes.len();
        self.transact(kind, ends_with_whitespace, changes, |applied, before| {
            let cursors = (0..count)
                .map(|index| Selection::cursor(applied.end_of(index)))
                .collect();
            Selections::with_primary(cursors, before.primary_index())
        })
    }

    pub(crate) fn undo(&mut self) -> bool {
        if self.read_only {
            return false;
        }
        let Some(entry) = self.history.pop_undo() else {
            return false;
        };
        self.revert(&entry.edits);
        if entry.meta_before != entry.meta_after {
            self.set_meta(entry.meta_before);
        }
        self.selections = entry.before.clone();
        self.state = entry.state_before;
        self.text_revision += 1;
        self.history.push_redo(entry);
        true
    }

    pub(crate) fn redo(&mut self) -> bool {
        if self.read_only {
            return false;
        }
        let Some(entry) = self.history.pop_redo() else {
            return false;
        };
        self.reapply(&entry.edits);
        if entry.meta_before != entry.meta_after {
            self.set_meta(entry.meta_after);
        }
        self.selections = entry.after.clone();
        self.state = entry.state_after;
        self.text_revision += 1;
        self.history.push_undo(entry);
        true
    }

    /// Takes back recorded edits, last first.
    fn revert(&mut self, edits: &Edits) {
        match edits {
            Edits::Ranges(edits) => {
                for edit in edits.iter().rev() {
                    self.splice(edit.at, &edit.inserted, &edit.removed);
                }
            }
            Edits::Whole {
                before,
                stats_before,
                ..
            } => {
                self.text = before.clone();
                self.line_ending_stats = *stats_before;
                self.text_replaced();
                self.keep_bookmarks_in_text();
                self.keep_folds_in_text();
            }
            Edits::Group(group) => {
                for edits in group.iter().rev() {
                    self.revert(edits);
                }
            }
        }
    }

    /// Applies recorded edits again, first first.
    fn reapply(&mut self, edits: &Edits) {
        match edits {
            Edits::Ranges(edits) => {
                for edit in edits {
                    self.splice(edit.at, &edit.removed, &edit.inserted);
                }
            }
            Edits::Whole {
                after, stats_after, ..
            } => {
                self.text = after.clone();
                self.line_ending_stats = *stats_after;
                self.text_replaced();
                self.keep_bookmarks_in_text();
                self.keep_folds_in_text();
            }
            Edits::Group(group) => {
                for edits in group {
                    self.reapply(edits);
                }
            }
        }
    }

    /// Replaces the selections right after a transaction, also in its undo
    /// step, for edits whose cursors depend on the new text.
    pub(crate) fn replace_selections_after_edit(&mut self, selections: Selections) {
        self.history.set_last_after(selections.clone());
        self.selections = selections;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn applied(spans: &[(usize, usize, usize, usize)]) -> Applied {
        Applied {
            spans: spans.to_vec(),
        }
    }

    #[test]
    fn positions_before_a_change_stay() {
        // "abcdef": replace 2..4 by 3 chars.
        let applied = applied(&[(2, 4, 2, 3)]);
        assert_eq!(applied.map(1), 1);
        assert_eq!(applied.map(2), 2);
    }

    #[test]
    fn positions_after_a_change_shift() {
        let applied = applied(&[(2, 4, 2, 3)]);
        assert_eq!(applied.map(5), 6);
        assert_eq!(applied.map(4), 5);
    }

    #[test]
    fn an_insertion_point_moves_behind_the_inserted_text() {
        let applied = applied(&[(2, 2, 2, 2)]);
        assert_eq!(applied.map(2), 4);
    }

    #[test]
    fn positions_inside_a_replacement_go_to_its_end() {
        let applied = applied(&[(2, 6, 2, 1)]);
        assert_eq!(applied.map(4), 3);
    }

    #[test]
    fn several_changes_add_up() {
        // Insert 2 at 1, delete 3..5 (old).
        let applied = applied(&[(1, 1, 1, 2), (3, 5, 5, 0)]);
        assert_eq!(applied.map(6), 6);
    }
}
