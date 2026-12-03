//! Commands the user interface sends to a document.

/// An editing or cursor command. The user interface translates keys and mouse
/// input into commands; it never changes the text itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Typed text; replaces every selection.
    InsertText(String),
    /// Line break with the document's line ending, keeping the indentation.
    Newline,
    /// A tab character.
    Tab,
    /// Delete the selection or the grapheme cluster before each cursor.
    Backspace,
    /// Delete the selection or the grapheme cluster after each cursor.
    Delete,
    /// Move every cursor; `extend` keeps the anchor (Shift).
    Move {
        motion: Motion,
        extend: bool,
    },
    /// Put the cursor at a line and a character column (mouse click).
    /// Values past the end are clamped.
    PlaceCursor {
        line: usize,
        column: usize,
        extend: bool,
    },
    Undo,
    Redo,
}

/// Cursor movements.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motion {
    Left,
    Right,
    Up,
    Down,
    /// First non-blank character; pressed again, column 0.
    LineStart,
    LineEnd,
    DocumentStart,
    DocumentEnd,
    /// Up by the given number of lines (the visible page).
    PageUp(usize),
    /// Down by the given number of lines (the visible page).
    PageDown(usize),
}
