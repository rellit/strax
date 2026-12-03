//! Undo and redo: a stack of transactions.

use ropey::Rope;

use crate::encoding::EncodingInfo;
use crate::indent::Indentation;
use crate::line_ending::{LineEnding, LineEndingStats};
use crate::selection::Selections;

/// One replacement, recorded at the position where it was applied.
#[derive(Debug, Clone)]
pub(crate) struct Edit {
    pub at: usize,
    pub removed: String,
    pub inserted: String,
}

/// What a transaction did to the text.
#[derive(Debug, Clone)]
pub(crate) enum Edits {
    /// Replacements, in the order they were applied.
    Ranges(Vec<Edit>),
    /// The whole text was replaced, for changes all over a large file
    /// (converting line endings). Ropes share their storage, so keeping both
    /// costs little until one of them is edited.
    Whole {
        before: Rope,
        after: Rope,
        stats_before: LineEndingStats,
        stats_after: LineEndingStats,
    },
    /// Several transactions undone together (a played macro), in the order
    /// they were applied.
    Group(Vec<Edits>),
}

/// Document properties that some transactions change along with the text.
/// Undo restores them only for those transactions, so a setting chosen
/// after typing survives undoing the typing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Meta {
    pub encoding: EncodingInfo,
    pub line_ending: LineEnding,
    pub indentation: Indentation,
}

/// Kinds of edits that are grouped into one undo step when they follow each
/// other directly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EditKind {
    Typing,
    Deleting,
    Other,
}

/// A transaction: the edits over all selections plus the selections before and
/// after, so undo also restores the cursors.
#[derive(Debug, Clone)]
pub(crate) struct Entry {
    pub edits: Edits,
    pub meta_before: Meta,
    pub meta_after: Meta,
    pub before: Selections,
    pub after: Selections,
    pub state_before: u64,
    pub state_after: u64,
    pub kind: EditKind,
    /// Text typed last; used to start a new group at word boundaries.
    pub ends_with_whitespace: bool,
    pub sealed: bool,
}

#[derive(Debug, Default)]
pub(crate) struct History {
    undo: Vec<Entry>,
    redo: Vec<Entry>,
}

impl History {
    /// Records a transaction or appends it to the previous one (typing a word,
    /// a series of deletions).
    pub fn record(&mut self, entry: Entry) {
        self.redo.clear();
        let Some(last) = self.undo.last_mut() else {
            self.undo.push(entry);
            return;
        };
        if !continues(last, &entry) {
            self.undo.push(entry);
            return;
        }
        if let (Edits::Ranges(edits), Edits::Ranges(new)) = (&mut last.edits, entry.edits) {
            edits.extend(new);
        }
        last.after = entry.after;
        last.state_after = entry.state_after;
        last.ends_with_whitespace = entry.ends_with_whitespace;
    }

    /// How many steps can be undone.
    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    /// Joins the steps recorded since the undo stack had `start` entries
    /// into one step.
    pub fn group_from(&mut self, start: usize) {
        if self.undo.len() <= start + 1 {
            return;
        }
        let entries: Vec<Entry> = self.undo.drain(start..).collect();
        let (Some(first), Some(last)) = (entries.first(), entries.last()) else {
            return;
        };
        let group = Entry {
            meta_before: first.meta_before,
            meta_after: last.meta_after,
            before: first.before.clone(),
            after: last.after.clone(),
            state_before: first.state_before,
            state_after: last.state_after,
            kind: EditKind::Other,
            ends_with_whitespace: false,
            sealed: true,
            edits: Edits::Group(entries.into_iter().map(|entry| entry.edits).collect()),
        };
        self.undo.push(group);
    }

    /// Sets the selections after the last step, for edits that place the
    /// cursors only once the new text exists.
    pub fn set_last_after(&mut self, selections: Selections) {
        if let Some(last) = self.undo.last_mut() {
            last.after = selections;
        }
    }

    /// Ends the current group, e.g. after the cursor moved.
    pub fn seal(&mut self) {
        if let Some(last) = self.undo.last_mut() {
            last.sealed = true;
        }
    }

    pub fn pop_undo(&mut self) -> Option<Entry> {
        let entry = self.undo.pop()?;
        Some(entry)
    }

    pub fn push_redo(&mut self, mut entry: Entry) {
        entry.sealed = true;
        self.redo.push(entry);
    }

    pub fn pop_redo(&mut self) -> Option<Entry> {
        self.redo.pop()
    }

    pub fn push_undo(&mut self, mut entry: Entry) {
        entry.sealed = true;
        self.undo.push(entry);
    }
}

/// Whether `entry` continues the group `last` (typing a word, a series of
/// deletions). Only typing and deleting group, and both record ranges.
fn continues(last: &Entry, entry: &Entry) -> bool {
    let (Edits::Ranges(_), Edits::Ranges(new)) = (&last.edits, &entry.edits) else {
        return false;
    };
    let starts_word = entry.kind == EditKind::Typing
        && !last.ends_with_whitespace
        && new
            .iter()
            .any(|edit| edit.inserted.starts_with(char::is_whitespace));
    !last.sealed
        && last.kind == entry.kind
        && entry.kind != EditKind::Other
        && last.state_after == entry.state_before
        && !starts_word
}
