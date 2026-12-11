//! Commands the user interface sends to a document.

use crate::indent::Indentation;
use crate::line_ending::LineEnding;
use crate::lines::Case;
use crate::number_sequence::NumberSequence;
use crate::search::SearchQuery;
use crate::transform::Transform;

/// An editing or cursor command. The user interface translates keys and mouse
/// input into commands; it never changes the text itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Typed text; replaces every selection.
    InsertText(String),
    /// Line break with the document's line ending, keeping the indentation.
    Newline,
    /// Tab key: indents a selection over several lines, else inserts one
    /// indentation step (a tab, or spaces up to the next tab stop).
    Tab,
    /// Indent the lines of every selection by one level.
    Indent,
    /// Remove one level of indentation from the lines of every selection.
    Outdent,
    /// Delete the selection or the grapheme cluster before each cursor.
    Backspace,
    /// Delete the selection or the grapheme cluster after each cursor.
    Delete,
    /// Delete the selection or back to the start of the word (Ctrl+Backspace).
    DeleteWordBackward,
    /// Delete the selection or up to the end of the word (Ctrl+Delete).
    DeleteWordForward,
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
    /// Select the whole document.
    SelectAll,
    /// Alt+Click: add a cursor, or remove the one that is there.
    ToggleCursor {
        line: usize,
        column: usize,
    },
    /// Add a cursor one line above every cursor, in the same visual column.
    AddCursorAbove,
    /// Add a cursor one line below every cursor, in the same visual column.
    AddCursorBelow,
    /// Ctrl+D: select the word at each cursor, or add the next occurrence of
    /// the primary selection.
    AddNextOccurrence,
    /// Ctrl+K Ctrl+D: replace the last added occurrence by the next one.
    SkipOccurrence,
    /// Ctrl+Shift+L: select every occurrence of the selection or word.
    SelectAllOccurrences,
    /// Shift+Alt+I: a cursor at the end of every line of the selections.
    CursorsAtLineEnds,
    /// Column (box) selection between two points given as line and visual
    /// column (tabs count up to the next tab stop).
    ColumnSelect {
        anchor: (usize, usize),
        head: (usize, usize),
    },
    /// Ctrl+U: take back the last change of the cursors.
    UndoCursor,
    /// Esc: keep only the primary cursor; with one selection, clear it.
    SingleCursor,
    /// Paste text from the clipboard.
    Paste(Paste),
    /// Delete the selections; where a cursor has none, its whole line.
    Cut,
    Undo,
    Redo,
    /// Convert every line break to one kind, as one undo step; new lines get
    /// it from then on.
    ConvertLineEndings(LineEnding),
    /// Rewrite the leading whitespace of every line for another indentation,
    /// keeping the levels, as one undo step.
    ConvertIndentation(Indentation),
    /// Select the next match after the primary selection, wrapping around.
    FindNext(SearchQuery),
    /// Select the match before the primary selection, wrapping around.
    FindPrevious(SearchQuery),
    /// Replace the selected match and select the next; without a selected
    /// match only select the next.
    ReplaceNext {
        query: SearchQuery,
        replacement: String,
    },
    /// Replace every match as one undo step.
    ReplaceAll {
        query: SearchQuery,
        replacement: String,
    },
    /// Copy the lines of every selection below them (Shift+Alt+Down).
    DuplicateLines,
    /// Delete the lines of every selection (Ctrl+Shift+K).
    DeleteLines,
    /// Sort the selected lines, or all lines when nothing is selected.
    SortLines {
        descending: bool,
    },
    /// Upper or lower case for every selection or the word at a cursor.
    ChangeCase(Case),
    /// Comment or uncomment the lines of every selection (Ctrl+/).
    ToggleLineComment,
    /// Wrap every selection in a block comment or unwrap it (Shift+Alt+A).
    ToggleBlockComment,
    /// Remove repeated lines from the selected lines, or from all lines.
    RemoveDuplicateLines,
    /// Remove whitespace at the end of the selected lines, or of all lines.
    TrimTrailingWhitespace,
    /// Remove empty and blank lines from the selected lines, or all lines.
    RemoveEmptyLines,
    /// Base64, URL encoding or JSON formatting on the selections, or on the
    /// whole text without a selection. A failure changes nothing; use
    /// [`crate::Document::transform`] to learn why.
    Transform(Transform),
    /// Replaces every selection with the next number of a sequence, in
    /// the order of the text (the column editor of Notepad++).
    InsertNumbers(NumberSequence),
    /// Bookmark the line of every cursor, or remove its bookmark (Ctrl+F2).
    ToggleBookmark,
    /// Bookmark one line or remove its bookmark (a click beside its number).
    ToggleBookmarkOn(usize),
    /// A cursor at the next bookmarked line, wrapping around (F2).
    NextBookmark,
    /// A cursor at the bookmarked line before, wrapping around (Shift+F2).
    PreviousBookmark,
    /// Bookmark every line on which a match starts.
    BookmarkMatches(SearchQuery),
    /// Bookmark the lines without a bookmark and remove the others.
    InvertBookmarks,
    /// Remove every bookmark.
    ClearBookmarks,
    /// Delete the bookmarked lines as one undo step.
    DeleteBookmarkedLines,
    /// Delete every line without a bookmark as one undo step.
    DeleteUnbookmarkedLines,
    /// Move the head of every selection, in the order of the text, to a
    /// line and column (clamped); with `extend` the anchors stay. For
    /// moving by the rows of wrapped lines, which only the view knows.
    SetHeads {
        heads: Vec<(usize, usize)>,
        extend: bool,
    },
    /// Fold the innermost block around every cursor, or unfold it on its
    /// first line (GOAL.md, M28).
    ToggleFold,
    /// Fold or unfold the block that starts at this line (a click beside it).
    ToggleFoldAt(usize),
    FoldAll,
    UnfoldAll,
    /// Replace the letters before every cursor with this word where they
    /// start it, as one undo step (word completion).
    CompleteWord(String),
}

/// Cursor movements.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motion {
    Left,
    Right,
    Up,
    Down,
    /// To the start of the word before the cursor (Ctrl+Left).
    WordLeft,
    /// To the end of the word after the cursor (Ctrl+Right).
    WordRight,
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

/// Text to paste. Strax remembers how it copied text (parts per selection,
/// whole lines); for text from other programs `parts` is `None`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paste {
    pub text: String,
    /// One part per selection that was copied.
    pub parts: Option<Vec<String>>,
    /// Copied without a selection: whole lines, pasted above the cursor line.
    pub whole_lines: bool,
}

/// What [`Document::copy`](crate::Document::copy) puts on the clipboard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipboardText {
    /// The text for the system clipboard: the parts joined by line breaks.
    pub text: String,
    /// The text of every selection, in document order.
    pub parts: Vec<String>,
    /// Copied without a selection: each part is a whole line with its ending.
    pub whole_lines: bool,
}

impl Command {
    /// Whether the command changes the text (or would, given a selection):
    /// editing, pasting, undo and redo, conversions and replacing. Moving
    /// cursors, selecting and finding do not.
    pub fn changes_text(&self) -> bool {
        !matches!(
            self,
            Command::Move { .. }
                | Command::PlaceCursor { .. }
                | Command::SelectAll
                | Command::ToggleCursor { .. }
                | Command::AddCursorAbove
                | Command::AddCursorBelow
                | Command::AddNextOccurrence
                | Command::SkipOccurrence
                | Command::SelectAllOccurrences
                | Command::CursorsAtLineEnds
                | Command::ColumnSelect { .. }
                | Command::UndoCursor
                | Command::SingleCursor
                | Command::FindNext(_)
                | Command::FindPrevious(_)
                | Command::ToggleBookmark
                | Command::ToggleBookmarkOn(_)
                | Command::NextBookmark
                | Command::PreviousBookmark
                | Command::BookmarkMatches(_)
                | Command::InvertBookmarks
                | Command::ClearBookmarks
                | Command::SetHeads { .. }
                | Command::ToggleFold
                | Command::ToggleFoldAt(_)
                | Command::FoldAll
                | Command::UnfoldAll
        )
    }
}

impl From<ClipboardText> for Paste {
    fn from(copied: ClipboardText) -> Self {
        Paste {
            text: copied.text,
            parts: Some(copied.parts),
            whole_lines: copied.whole_lines,
        }
    }
}
