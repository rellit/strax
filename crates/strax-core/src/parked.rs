//! Parked cursors (GOAL.md, M29): a second view of the same document has
//! cursors of its own. They wait here while the other view has the
//! keyboard, move with every change of the text like bookmarks, and change
//! places with the live cursors when the view takes the keyboard.

use crate::document::Document;
use crate::selection::{Selection, Selections};

impl Document {
    /// Keeps a copy of the cursors for a second view.
    pub fn park_selections(&mut self) {
        self.parked = Some(self.selections.clone());
    }

    /// The cursors of the view without the keyboard, if it shows this
    /// document too.
    pub fn parked_selections(&self) -> Option<&Selections> {
        self.parked.as_ref()
    }

    /// Exchanges the cursors with the parked ones; `false` when none are
    /// parked. A folded block around a cursor that comes back unfolds.
    pub fn swap_parked_selections(&mut self) -> bool {
        let Some(parked) = self.parked.take() else {
            return false;
        };
        self.parked = Some(std::mem::replace(&mut self.selections, parked));
        self.history.seal();
        self.revision += 1;
        if !self.folds.is_empty() {
            self.keep_folds(false);
        }
        true
    }

    /// Forgets the parked cursors (the second view closed).
    pub fn drop_parked_selections(&mut self) {
        self.parked = None;
    }

    /// Moves the parked cursors over a change of `removed_len` chars at
    /// `at` to `inserted_len` chars.
    pub(crate) fn move_parked(&mut self, at: usize, removed_len: usize, inserted_len: usize) {
        let Some(parked) = &self.parked else {
            return;
        };
        let moved = |position: usize| {
            if position <= at {
                position
            } else if position >= at + removed_len {
                position - removed_len + inserted_len
            } else {
                at
            }
        };
        self.parked = Some(parked.map(|selection| Selection {
            anchor: moved(selection.anchor),
            head: moved(selection.head),
            goal_column: selection.goal_column,
        }));
    }
}
