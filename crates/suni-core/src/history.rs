//! Undo and redo: a stack of transactions.

use crate::selection::Selections;

/// One replacement, recorded at the position where it was applied.
#[derive(Debug, Clone)]
pub(crate) struct Edit {
    pub at: usize,
    pub removed: String,
    pub inserted: String,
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
    pub edits: Vec<Edit>,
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
        if let Some(last) = self.undo.last_mut() {
            let starts_word = entry.kind == EditKind::Typing
                && !last.ends_with_whitespace
                && entry
                    .edits
                    .iter()
                    .any(|edit| edit.inserted.starts_with(char::is_whitespace));
            let continues = !last.sealed
                && last.kind == entry.kind
                && entry.kind != EditKind::Other
                && last.state_after == entry.state_before
                && !starts_word;
            if continues {
                last.edits.extend(entry.edits);
                last.after = entry.after;
                last.state_after = entry.state_after;
                last.ends_with_whitespace = entry.ends_with_whitespace;
                return;
            }
        }
        self.undo.push(entry);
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
