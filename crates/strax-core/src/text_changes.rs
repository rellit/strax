//! A log of text changes for keeping a copy of the text in step with the
//! document, such as the one a background thread parses for syntax
//! highlighting. Recording starts only when asked for, so documents without
//! such a copy pay nothing.

use ropey::Rope;

use crate::document::Document;
use crate::syntax::TextChange;

/// The text changes since the last [`Document::take_text_changes`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextChanges {
    /// Apply these in order to the copy taken at the last call.
    Edits(Vec<TextChange>),
    /// The copy cannot be brought up to date step by step (recording had
    /// not started, the whole text was replaced, or the backlog grew too
    /// long): take a new one with [`Document::rope`].
    Reset,
}

/// Beyond these a fresh copy is cheaper than replaying, and the log must not
/// grow without bound when nobody takes it.
const MAX_EDITS: usize = 10_000;
const MAX_INSERTED_BYTES: usize = 1 << 20;

#[derive(Debug, Default)]
pub(crate) struct TextChangeLog {
    edits: Vec<TextChange>,
    inserted_bytes: usize,
    reset: bool,
}

impl TextChangeLog {
    /// `removed` chars at `at` were replaced by `inserted`.
    pub(crate) fn push(&mut self, at: usize, removed: usize, inserted: &str) {
        if self.reset {
            return;
        }
        self.inserted_bytes += inserted.len();
        if self.edits.len() >= MAX_EDITS || self.inserted_bytes > MAX_INSERTED_BYTES {
            self.reset();
            return;
        }
        self.edits.push(TextChange {
            at,
            removed,
            inserted: inserted.to_string(),
        });
    }

    /// The whole text was replaced.
    pub(crate) fn reset(&mut self) {
        self.edits = Vec::new();
        self.inserted_bytes = 0;
        self.reset = true;
    }

    fn take(&mut self) -> TextChanges {
        let log = std::mem::take(self);
        if log.reset {
            TextChanges::Reset
        } else {
            TextChanges::Edits(log.edits)
        }
    }
}

impl Document {
    /// Starts recording text changes for [`Document::take_text_changes`].
    /// Take a copy with [`Document::rope`] right after.
    pub fn record_text_changes(&mut self) {
        if self.text_changes.is_none() {
            self.text_changes = Some(TextChangeLog::default());
        }
    }

    /// Whether [`record_text_changes`](Self::record_text_changes) was
    /// called. A document that does not record is new to whoever keeps a
    /// copy of its text (a reloaded file, for example).
    pub fn records_text_changes(&self) -> bool {
        self.text_changes.is_some()
    }

    /// The text changes since the last call (or since recording started).
    /// Without recording the answer is always [`TextChanges::Reset`].
    pub fn take_text_changes(&mut self) -> TextChanges {
        match &mut self.text_changes {
            Some(log) => log.take(),
            None => TextChanges::Reset,
        }
    }

    /// The text as a rope. Cloning a rope shares its storage, so this is
    /// cheap and the copy can go to another thread.
    pub fn rope(&self) -> Rope {
        self.text.clone()
    }

    /// Notes that the whole text was replaced (bulk conversions, undo of
    /// them).
    pub(crate) fn text_replaced(&mut self) {
        if let Some(log) = &mut self.text_changes {
            log.reset();
        }
    }
}
