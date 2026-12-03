//! Recovery copies of unsaved text (hot exit, crash recovery): a snapshot of
//! the text that another thread can write, and restoring unsaved text from a
//! copy as an unsaved change.

use ropey::Rope;

use crate::document::Document;
use crate::history::EditKind;
use crate::selection::{Selection, Selections};
use crate::transaction::Change;

/// The text of a document at one moment. Taking it copies nothing (the
/// snapshot shares the document's text blocks), and it can be read on
/// another thread while the document is edited on.
#[derive(Debug, Clone)]
pub struct TextSnapshot {
    text: Rope,
}

impl TextSnapshot {
    /// The text in consecutive pieces of UTF-8.
    pub fn chunks(&self) -> impl Iterator<Item = &str> {
        self.text.chunks()
    }

    /// Length of the text in bytes (UTF-8).
    pub fn len_bytes(&self) -> usize {
        self.text.len_bytes()
    }
}

impl Document {
    /// The current text, for writing a recovery copy in the background.
    pub fn text_snapshot(&self) -> TextSnapshot {
        TextSnapshot {
            text: self.text.clone(),
        }
    }

    /// Replaces the whole text with unsaved text from a recovery copy, as one
    /// undo step: the document counts as changed unless the text is the same,
    /// and Undo returns to the text that was loaded. Line endings stay exactly
    /// as they are in `text`, no typing rules apply, and the cursor goes to
    /// the start. Returns whether the text changed.
    pub fn restore_unsaved_text(&mut self, text: &str) -> bool {
        let change = Change {
            start: 0,
            end: self.len_chars(),
            text: text.to_string(),
        };
        let changed = self.transact(EditKind::Other, false, vec![change], |_, _| {
            Selections::single(Selection::cursor(0))
        });
        if changed {
            self.revision += 1;
        }
        changed
    }
}
