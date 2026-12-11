//! Editing bytes in an editable view, the hex editor (GOAL.md, M19): a
//! cursor on a byte, on the side of the hex digits or of the characters,
//! and what keys and clicks do to the bytes there.
//!
//! The bytes are the view's bytes as the application holds them: the
//! file or the bytes saving would write ([`Source`]), with the edits made
//! here ([`ByteHistory`]). The extension only shows them; it gets the
//! edits and draws the lines.
//!
//! Typing overwrites, or inserts in insert mode (the Insert key); a hex
//! digit sets half a byte, so two make one. Delete and Backspace remove
//! bytes. At the end, typing appends.
//!
//! A selection (M20) runs from an anchor to the cursor; typing, Delete,
//! Backspace and pasting replace it. Copying gives the selected bytes as
//! the side the cursor is on shows them: hex digits, which keep every
//! byte, or printable characters. Pasting reads hex digits on the digits
//! side and takes the text's UTF-8 bytes on the other.

use std::cmp::Ordering;
use std::io;
use std::ops::Range;
use std::path::Path;

use strax_core::extension::{Part, Place, Source};
use strax_core::{
    ByteEdits, ByteHistory, HexError, Motion, format_hex, parse_hex, printable_ascii,
};

use crate::locale::{tr, trf};

/// The most bytes copied at once: their hex digits take three times as
/// much on the clipboard.
pub const MAX_COPY_BYTES: u64 = 16 << 20;

/// Which side of the view the cursor is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The hex digits: typing 0–9 and a–f sets half a byte.
    Digits,
    /// The characters: typing a printable ASCII character sets a byte.
    Characters,
}

/// Where the cursor is: before the byte at `offset` (at the end, where the
/// next byte goes), on one side; on the digits after the first of two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteCursor {
    pub offset: u64,
    pub side: Side,
    /// The second hex digit of the byte is next.
    pub low: bool,
}

/// What a key or a click asks of the editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ByteInput {
    /// Typed text: hex digits on the digits side, characters on the other.
    Type(String),
    /// A cursor key; with `extend` (Shift) the selection grows or shrinks.
    Move {
        motion: Motion,
        extend: bool,
    },
    /// Removes the byte at the cursor.
    Delete,
    /// Removes the byte before the cursor.
    Backspace,
    /// The Insert key: between overwriting and inserting.
    ToggleInsert,
    /// The Tab key: to the other side.
    SwitchSide,
    Undo,
    Redo,
    /// A click on the character at `place` of line `line`; with `extend`
    /// (Shift) it selects from the cursor to there.
    Click {
        line: u64,
        place: Place,
        extend: bool,
    },
    /// The mouse moved with the button held after a click: the bytes from
    /// the clicked one to the one at `place` are selected.
    Drag {
        line: u64,
        place: Place,
    },
    SelectAll,
    /// Esc: no selection.
    ClearSelection,
}

/// What an input changed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Outcome {
    /// The bytes changed: the view needs the new edits.
    pub bytes: bool,
    /// The cursor or the mode changed.
    pub cursor: bool,
}

/// See the module documentation.
#[derive(Debug)]
pub struct ByteEditor {
    source: Source,
    history: ByteHistory,
    cursor: ByteCursor,
    /// Where the selection starts; it ends at the cursor.
    anchor: Option<u64>,
    /// The byte a drag with the mouse started on.
    drag_from: Option<u64>,
    insert: bool,
    bytes_per_line: u64,
}

impl ByteEditor {
    /// Edits the bytes of `source`, shown with `bytes_per_line` bytes a
    /// line; the cursor at the first byte, on the digits, overwriting.
    pub fn new(source: Source, bytes_per_line: u16) -> Self {
        let history = ByteHistory::new(source.base_len());
        Self {
            source,
            history,
            cursor: ByteCursor {
                offset: 0,
                side: Side::Digits,
                low: false,
            },
            anchor: None,
            drag_from: None,
            insert: false,
            bytes_per_line: u64::from(bytes_per_line.max(1)),
        }
    }

    /// How many bytes a line of the view shows.
    pub fn bytes_per_line(&self) -> u64 {
        self.bytes_per_line
    }

    /// The selected bytes, if any.
    pub fn selection(&self) -> Option<Range<u64>> {
        let anchor = self.anchor?;
        let offset = self.cursor.offset;
        (anchor != offset).then(|| anchor.min(offset)..anchor.max(offset))
    }

    /// Selects `range` (a match of the search), the cursor at its end.
    pub fn select(&mut self, range: Range<u64>) {
        let len = self.len();
        self.anchor = Some(range.start.min(len));
        self.cursor.offset = range.end.min(len);
        self.cursor.low = false;
    }

    pub fn cursor(&self) -> ByteCursor {
        self.cursor
    }

    /// Puts the cursor at `cursor`, within the bytes.
    pub fn set_cursor(&mut self, cursor: ByteCursor) {
        self.cursor = ByteCursor {
            offset: cursor.offset.min(self.len()),
            ..cursor
        };
        self.anchor = None;
    }

    /// How many bytes there are, edits included.
    pub fn len(&self) -> u64 {
        self.history.len()
    }

    /// Whether there are no bytes.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Whether typing inserts rather than overwrites.
    pub fn inserts(&self) -> bool {
        self.insert
    }

    /// Whether the bytes differ from those the editor opened with.
    pub fn is_dirty(&self) -> bool {
        self.history.is_dirty()
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    /// The edits, for the view on the extension thread.
    pub fn edits(&self) -> &ByteEdits {
        self.history.edits()
    }

    /// The line the cursor is on.
    pub fn cursor_line(&self) -> u64 {
        self.cursor.offset / self.bytes_per_line
    }

    /// Where the cursor is drawn: its line, the character of the side it is
    /// on, and the same byte on the other side.
    pub fn cursor_places(&self) -> (u64, Place, Place) {
        let index = (self.cursor.offset % self.bytes_per_line) as u16;
        let place = |part| Place { index, part };
        match self.cursor.side {
            Side::Digits if self.cursor.low => (
                self.cursor_line(),
                place(Part::LowNibble),
                place(Part::Character),
            ),
            Side::Digits => (
                self.cursor_line(),
                place(Part::HighNibble),
                place(Part::Character),
            ),
            Side::Characters => (
                self.cursor_line(),
                place(Part::Character),
                place(Part::HighNibble),
            ),
        }
    }

    /// Applies `input`. Reading a byte that is overwritten can fail; then
    /// nothing changes.
    pub fn apply(&mut self, input: ByteInput) -> io::Result<Outcome> {
        let before = (self.cursor, self.insert, self.selection());
        let mut bytes = false;
        match input {
            ByteInput::Type(text) => {
                for character in text.chars() {
                    bytes |= self.type_char(character)?;
                }
            }
            ByteInput::Move { motion, extend } => {
                self.extend_or_clear(extend);
                self.move_cursor(motion);
            }
            ByteInput::Delete | ByteInput::Backspace if self.selection().is_some() => {
                bytes = self.replace_selection(&[]);
            }
            ByteInput::Delete => {
                bytes = self.cursor.offset < self.len();
                self.remove(self.cursor.offset);
            }
            ByteInput::Backspace => {
                if self.cursor.offset > 0 {
                    self.cursor.offset -= 1;
                    self.remove(self.cursor.offset);
                    bytes = true;
                }
            }
            ByteInput::ToggleInsert => self.insert = !self.insert,
            ByteInput::SwitchSide => {
                self.cursor.side = match self.cursor.side {
                    Side::Digits => Side::Characters,
                    Side::Characters => Side::Digits,
                };
                self.cursor.low = false;
            }
            ByteInput::Undo => {
                let at = self.history.undo();
                bytes = self.back_to(at);
            }
            ByteInput::Redo => {
                let at = self.history.redo();
                bytes = self.back_to(at);
            }
            ByteInput::Click {
                line,
                place,
                extend,
            } => {
                self.extend_or_clear(extend);
                self.click(line, place);
                self.drag_from = (!extend).then_some(self.cursor.offset);
            }
            ByteInput::Drag { line, place } => self.drag(line, place),
            ByteInput::SelectAll => {
                self.anchor = Some(0);
                self.cursor.offset = self.len();
                self.cursor.low = false;
            }
            ByteInput::ClearSelection => self.anchor = None,
        }
        if bytes {
            self.source.set_edits(self.history.edits().clone());
        }
        Ok(Outcome {
            bytes,
            cursor: before != (self.cursor, self.insert, self.selection()),
        })
    }

    /// The selected bytes as the side the cursor is on shows them: hex
    /// digits or printable characters. `None` without a selection; more
    /// than [`MAX_COPY_BYTES`] is an error.
    pub fn copy(&mut self) -> io::Result<Option<String>> {
        let Some(bytes) = self.selected_bytes()? else {
            return Ok(None);
        };
        Ok(Some(match self.cursor.side {
            Side::Digits => format_hex(&bytes),
            Side::Characters => printable_ascii(&bytes),
        }))
    }

    /// The selected bytes; `None` without a selection, more than
    /// [`MAX_COPY_BYTES`] is an error.
    pub fn selected_bytes(&mut self) -> io::Result<Option<Vec<u8>>> {
        let Some(range) = self.selection() else {
            return Ok(None);
        };
        if range.end - range.start > MAX_COPY_BYTES {
            return Err(io::Error::other(trf(
                "at most {} MiB can be copied at once",
                &[&(MAX_COPY_BYTES >> 20)],
            )));
        }
        // At most MAX_COPY_BYTES, which fits a usize.
        let mut bytes = vec![0; (range.end - range.start) as usize];
        let read = self.source.read_at(range.start, &mut bytes)?;
        bytes.truncate(read);
        Ok(Some(bytes))
    }

    /// Copies the selection and removes it, as one step to undo.
    pub fn cut(&mut self) -> io::Result<Option<(String, Outcome)>> {
        let Some(text) = self.copy()? else {
            return Ok(None);
        };
        let bytes = self.replace_selection(&[]);
        self.source.set_edits(self.history.edits().clone());
        Ok(Some((
            text,
            Outcome {
                bytes,
                cursor: true,
            },
        )))
    }

    /// Pastes `text` at the cursor, or over the selection: on the digits
    /// side the bytes its hex digits spell, on the characters side its
    /// UTF-8 bytes. Without a selection it overwrites as many bytes as it
    /// brings, or inserts them in insert mode, as typing does.
    pub fn paste(&mut self, text: &str) -> Result<Outcome, HexError> {
        let bytes = match self.cursor.side {
            Side::Digits => parse_hex(text)?,
            Side::Characters => text.as_bytes().to_vec(),
        };
        if bytes.is_empty() {
            return Ok(Outcome::default());
        }
        let changed = if self.selection().is_some() {
            self.replace_selection(&bytes)
        } else {
            let offset = self.cursor.offset;
            let end = if self.insert {
                offset
            } else {
                offset.saturating_add(bytes.len() as u64).min(self.len())
            };
            self.history.replace(offset..end, &bytes);
            self.cursor.offset = offset + bytes.len() as u64;
            true
        };
        self.anchor = None;
        self.cursor.low = false;
        self.source.set_edits(self.history.edits().clone());
        Ok(Outcome {
            bytes: changed,
            cursor: true,
        })
    }

    /// The bytes with their edits as a source of their own, for a search
    /// on another thread.
    pub fn reader(&self) -> io::Result<Source> {
        let mut source = self.source.reopen()?;
        source.set_edits(self.history.edits().clone());
        Ok(source)
    }

    /// With `extend` the selection starts where the cursor is now, unless
    /// it has started already; without, there is none.
    fn extend_or_clear(&mut self, extend: bool) {
        if extend {
            self.anchor.get_or_insert(self.cursor.offset);
        } else {
            self.anchor = None;
        }
    }

    /// Replaces the selected bytes with `bytes`, the cursor after them;
    /// returns whether bytes changed.
    fn replace_selection(&mut self, bytes: &[u8]) -> bool {
        let Some(range) = self.selection() else {
            return false;
        };
        let start = range.start;
        self.history.replace(range, bytes);
        self.anchor = None;
        self.cursor.offset = start + bytes.len() as u64;
        self.cursor.low = false;
        true
    }

    /// Types one character at the cursor; returns whether a byte changed.
    fn type_char(&mut self, character: char) -> io::Result<bool> {
        if let Some(range) = self.selection() {
            // The selection gives way to the new byte: a hex digit starts
            // it, a character is it.
            let byte = match self.cursor.side {
                Side::Digits => character.to_digit(16).map(|digit| (digit as u8) << 4),
                Side::Characters => (' '..='~').contains(&character).then_some(character as u8),
            };
            let Some(byte) = byte else {
                return Ok(false);
            };
            self.replace_selection(&[byte]);
            if self.cursor.side == Side::Digits {
                self.cursor.offset = range.start;
                self.cursor.low = true;
            }
            return Ok(true);
        }
        let offset = self.cursor.offset;
        match self.cursor.side {
            Side::Digits => {
                let Some(digit) = character.to_digit(16) else {
                    return Ok(false);
                };
                // A hex digit is below 16.
                let digit = digit as u8;
                let at_end = offset >= self.len();
                if !self.cursor.low && (self.insert || at_end) {
                    self.history.replace(offset..offset, &[digit << 4]);
                } else {
                    let old = self.byte_at(offset)?;
                    let new = if self.cursor.low {
                        (old & 0xf0) | digit
                    } else {
                        (digit << 4) | (old & 0x0f)
                    };
                    self.history.replace(offset..offset + 1, &[new]);
                }
                if self.cursor.low {
                    self.cursor.offset += 1;
                }
                self.cursor.low = !self.cursor.low;
            }
            Side::Characters => {
                if !(' '..='~').contains(&character) {
                    return Ok(false);
                }
                // Printable ASCII is one byte.
                let byte = character as u8;
                let end = if self.insert { offset } else { offset + 1 };
                self.history.replace(offset..end, &[byte]);
                self.cursor.offset += 1;
            }
        }
        Ok(true)
    }

    /// The byte at `offset`, edits included.
    fn byte_at(&mut self, offset: u64) -> io::Result<u8> {
        let mut byte = [0];
        self.source.set_edits(self.history.edits().clone());
        if self.source.read_at(offset, &mut byte)? == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                tr("the file became shorter while it was edited"),
            ));
        }
        Ok(byte[0])
    }

    fn remove(&mut self, offset: u64) {
        self.history.replace(offset..offset + 1, &[]);
        self.cursor.low = false;
    }

    /// After undo or redo: the cursor where the change was.
    fn back_to(&mut self, at: Option<u64>) -> bool {
        let Some(at) = at else {
            return false;
        };
        self.cursor.offset = at.min(self.len());
        self.cursor.low = false;
        self.anchor = None;
        true
    }

    fn move_cursor(&mut self, motion: Motion) {
        let per_line = self.bytes_per_line;
        let offset = self.cursor.offset;
        let len = self.len();
        let line_start = offset - offset % per_line;
        self.cursor.offset = match motion {
            Motion::Left | Motion::WordLeft if self.cursor.low => offset,
            Motion::Left | Motion::WordLeft => offset.saturating_sub(1),
            Motion::Right | Motion::WordRight => (offset + 1).min(len),
            Motion::Up if offset >= per_line => offset - per_line,
            Motion::Up => offset,
            Motion::Down if offset / per_line < len / per_line => (offset + per_line).min(len),
            Motion::Down => offset,
            Motion::PageUp(lines) => {
                let by = (lines.max(1) as u64).saturating_mul(per_line);
                offset.checked_sub(by).unwrap_or(offset % per_line)
            }
            Motion::PageDown(lines) => {
                let by = (lines.max(1) as u64).saturating_mul(per_line);
                offset.saturating_add(by).min(len)
            }
            Motion::LineStart => line_start,
            Motion::LineEnd => (line_start + per_line - 1).min(len),
            Motion::DocumentStart => 0,
            Motion::DocumentEnd => len,
        };
        self.cursor.low = false;
    }

    fn click(&mut self, line: u64, place: Place) {
        let offset = self.offset_of(line, place);
        self.cursor = ByteCursor {
            offset,
            side: side_of(place),
            low: place.part == Part::LowNibble && self.anchor.is_none() && offset < self.len(),
        };
    }

    /// The bytes from the one the drag started on to the one at `place`,
    /// both included; nothing while the mouse stays on the first.
    fn drag(&mut self, line: u64, place: Place) {
        let Some(from) = self.drag_from else {
            return;
        };
        let to = self.offset_of(line, place);
        let len = self.len();
        let (anchor, offset) = match to.cmp(&from) {
            Ordering::Equal => {
                // Back on the first byte, or never off it: the cursor as
                // the click put it, on the digit it hit.
                self.anchor = None;
                self.cursor.offset = from;
                return;
            }
            Ordering::Greater => (from, (to + 1).min(len)),
            Ordering::Less => ((from + 1).min(len), to),
        };
        self.anchor = Some(anchor);
        self.cursor = ByteCursor {
            offset,
            side: side_of(place),
            low: false,
        };
    }

    /// The offset of the byte at `place` of line `line`, within the bytes.
    fn offset_of(&self, line: u64, place: Place) -> u64 {
        line.saturating_mul(self.bytes_per_line)
            .saturating_add(u64::from(place.index))
            .min(self.len())
    }

    /// Writes the bytes, edits included, to `path` (which may be the file
    /// they came from), so that readers see the old or the new file.
    pub fn save(&mut self, path: &Path) -> io::Result<()> {
        self.source.set_edits(self.history.edits().clone());
        self.source.write_to(path)
    }

    /// All bytes, edits included, to read them as text again.
    pub fn to_bytes(&mut self) -> io::Result<Vec<u8>> {
        self.source.set_edits(self.history.edits().clone());
        let len = usize::try_from(self.len())
            .map_err(|_| io::Error::other(tr("too many bytes to hold in memory")))?;
        let mut bytes = vec![0; len];
        let read = self.source.read_at(0, &mut bytes)?;
        bytes.truncate(read);
        Ok(bytes)
    }
}

/// The side a character of the view belongs to.
fn side_of(place: Place) -> Side {
    match place.part {
        Part::Character => Side::Characters,
        Part::HighNibble | Part::LowNibble => Side::Digits,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn editor(bytes: &[u8]) -> ByteEditor {
        ByteEditor::new(Source::from_bytes(bytes.to_vec()), 4)
    }

    fn apply(editor: &mut ByteEditor, input: ByteInput) -> Outcome {
        editor.apply(input).expect("no error")
    }

    fn mv(motion: Motion) -> ByteInput {
        ByteInput::Move {
            motion,
            extend: false,
        }
    }

    fn shift(motion: Motion) -> ByteInput {
        ByteInput::Move {
            motion,
            extend: true,
        }
    }

    fn typed(editor: &mut ByteEditor, text: &str) {
        apply(editor, ByteInput::Type(text.into()));
    }

    fn bytes(editor: &mut ByteEditor) -> Vec<u8> {
        editor.to_bytes().expect("bytes")
    }

    fn at(offset: u64, side: Side) -> ByteCursor {
        ByteCursor {
            offset,
            side,
            low: false,
        }
    }

    #[test]
    fn two_hex_digits_overwrite_a_byte() {
        let mut editor = editor(b"\x00\x11\x22");
        typed(&mut editor, "a");
        assert_eq!(bytes(&mut editor), b"\xa0\x11\x22");
        assert!(editor.cursor().low);
        typed(&mut editor, "B");
        assert_eq!(bytes(&mut editor), b"\xab\x11\x22");
        assert_eq!(editor.cursor(), at(1, Side::Digits));
    }

    #[test]
    fn other_characters_on_the_digits_side_change_nothing() {
        let mut editor = editor(b"\x00");
        let outcome = apply(&mut editor, ByteInput::Type("g ".into()));
        assert_eq!(outcome, Outcome::default());
        assert!(!editor.is_dirty());
    }

    #[test]
    fn a_character_overwrites_a_byte_on_the_characters_side() {
        let mut editor = editor(b"abc");
        apply(&mut editor, ByteInput::SwitchSide);
        typed(&mut editor, "XY");
        assert_eq!(bytes(&mut editor), b"XYc");
        assert_eq!(editor.cursor(), at(2, Side::Characters));
    }

    #[test]
    fn only_printable_ascii_is_typed_as_a_character() {
        let mut editor = editor(b"abc");
        apply(&mut editor, ByteInput::SwitchSide);
        typed(&mut editor, "ä\u{7f}");
        assert_eq!(bytes(&mut editor), b"abc");
    }

    #[test]
    fn typing_at_the_end_appends() {
        let mut editor = editor(b"ab");
        apply(
            &mut editor,
            ByteInput::Move {
                motion: Motion::DocumentEnd,
                extend: false,
            },
        );
        typed(&mut editor, "4");
        typed(&mut editor, "1");
        apply(&mut editor, ByteInput::SwitchSide);
        typed(&mut editor, "!");
        assert_eq!(bytes(&mut editor), b"abA!");
    }

    #[test]
    fn insert_mode_inserts_on_both_sides() {
        let mut editor = editor(b"ab");
        apply(&mut editor, ByteInput::ToggleInsert);
        assert!(editor.inserts());
        typed(&mut editor, "7e");
        apply(&mut editor, ByteInput::SwitchSide);
        typed(&mut editor, "_");
        assert_eq!(bytes(&mut editor), b"~_ab");
    }

    #[test]
    fn delete_and_backspace_remove_bytes() {
        let mut editor = editor(b"abcd");
        apply(&mut editor, mv(Motion::Right));
        apply(&mut editor, ByteInput::Delete);
        assert_eq!(bytes(&mut editor), b"acd");
        apply(&mut editor, ByteInput::Backspace);
        assert_eq!(bytes(&mut editor), b"cd");
        assert_eq!(editor.cursor().offset, 0);
        let outcome = apply(&mut editor, ByteInput::Backspace);
        assert!(!outcome.bytes, "nothing before the first byte");
    }

    #[test]
    fn undo_and_redo_put_the_cursor_where_the_change_was() {
        let mut editor = editor(b"abcd");
        apply(
            &mut editor,
            ByteInput::Move {
                motion: Motion::DocumentEnd,
                extend: false,
            },
        );
        apply(&mut editor, ByteInput::Backspace);
        apply(&mut editor, mv(Motion::DocumentStart));
        assert!(apply(&mut editor, ByteInput::Undo).bytes);
        assert_eq!(bytes(&mut editor), b"abcd");
        assert_eq!(editor.cursor().offset, 3);
        assert!(!editor.is_dirty());
        apply(&mut editor, ByteInput::Redo);
        assert_eq!(bytes(&mut editor), b"abc");
        assert!(editor.is_dirty());
    }

    #[test]
    fn arrows_move_by_byte_and_by_line() {
        // Four bytes a line: 0123 / 4567 / 89
        let mut editor = editor(b"0123456789");
        let mut moved = |motion| {
            apply(&mut editor, mv(motion));
            editor.cursor().offset
        };
        assert_eq!(moved(Motion::Down), 4);
        assert_eq!(moved(Motion::Right), 5);
        assert_eq!(moved(Motion::Down), 9);
        assert_eq!(moved(Motion::Down), 9, "the last line");
        assert_eq!(moved(Motion::Right), 10, "the end, where a byte goes");
        assert_eq!(moved(Motion::Up), 6);
        assert_eq!(moved(Motion::LineStart), 4);
        assert_eq!(moved(Motion::LineEnd), 7);
        assert_eq!(moved(Motion::PageUp(2)), 3);
        assert_eq!(moved(Motion::PageDown(2)), 10);
        assert_eq!(moved(Motion::DocumentStart), 0);
        assert_eq!(moved(Motion::Left), 0);
    }

    #[test]
    fn left_after_the_first_digit_goes_back_to_it() {
        let mut editor = editor(b"\x00\x00");
        typed(&mut editor, "f");
        apply(&mut editor, mv(Motion::Left));
        assert_eq!(editor.cursor(), at(0, Side::Digits));
    }

    #[test]
    fn a_click_puts_the_cursor_on_the_byte_and_side_it_hits() {
        let mut editor = editor(b"0123456789");
        let click = |editor: &mut ByteEditor, line, index, part| {
            apply(
                editor,
                ByteInput::Click {
                    line,
                    place: Place { index, part },
                    extend: false,
                },
            );
            editor.cursor()
        };
        assert_eq!(
            click(&mut editor, 1, 2, Part::Character),
            at(6, Side::Characters)
        );
        let low = click(&mut editor, 0, 1, Part::LowNibble);
        assert_eq!((low.offset, low.side, low.low), (1, Side::Digits, true));
        assert_eq!(
            click(&mut editor, 2, 3, Part::HighNibble),
            at(10, Side::Digits),
            "past the end is the end"
        );
    }

    #[test]
    fn the_cursor_is_drawn_on_both_sides() {
        let mut editor = editor(b"0123456789");
        apply(&mut editor, mv(Motion::Down));
        apply(&mut editor, mv(Motion::Right));
        let (line, active, other) = editor.cursor_places();
        assert_eq!(line, 1);
        assert_eq!((active.index, active.part), (1, Part::HighNibble));
        assert_eq!((other.index, other.part), (1, Part::Character));
        apply(&mut editor, ByteInput::SwitchSide);
        let (_, active, other) = editor.cursor_places();
        assert_eq!(active.part, Part::Character);
        assert_eq!(other.part, Part::HighNibble);
    }

    #[test]
    fn edited_bytes_are_saved_to_a_file() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("data.bin");
        std::fs::write(&path, b"\x01\x02").expect("write");
        let mut editor = ByteEditor::new(Source::open(&path).expect("open"), 16);
        typed(&mut editor, "ff");
        editor.save(&path).expect("saved");
        assert_eq!(std::fs::read(&path).expect("read"), b"\xff\x02");
    }

    #[test]
    fn shift_with_arrows_selects_bytes() {
        let mut editor = editor(b"abcdef");
        apply(&mut editor, mv(Motion::Right));
        apply(&mut editor, shift(Motion::Right));
        apply(&mut editor, shift(Motion::Right));
        assert_eq!(editor.selection(), Some(1..3));
        apply(&mut editor, shift(Motion::Left));
        assert_eq!(editor.selection(), Some(1..2));
        apply(&mut editor, mv(Motion::Right));
        assert_eq!(editor.selection(), None);
    }

    #[test]
    fn typing_replaces_the_selection_on_both_sides() {
        let mut editor = editor(b"abcdef");
        apply(&mut editor, shift(Motion::Right));
        apply(&mut editor, shift(Motion::Right));
        typed(&mut editor, "41");
        assert_eq!(bytes(&mut editor), b"Acdef");
        assert_eq!(editor.cursor(), at(1, Side::Digits));
        apply(&mut editor, ByteInput::SwitchSide);
        apply(&mut editor, shift(Motion::LineEnd));
        typed(&mut editor, "!");
        assert_eq!(bytes(&mut editor), b"A!ef");
    }

    #[test]
    fn delete_and_backspace_remove_the_selection() {
        let mut editor = editor(b"abcdef");
        apply(&mut editor, shift(Motion::Right));
        apply(&mut editor, ByteInput::Delete);
        assert_eq!(bytes(&mut editor), b"bcdef");
        apply(&mut editor, mv(Motion::DocumentEnd));
        apply(&mut editor, shift(Motion::Left));
        apply(&mut editor, shift(Motion::Left));
        apply(&mut editor, ByteInput::Backspace);
        assert_eq!(bytes(&mut editor), b"bcd");
        assert_eq!(editor.cursor().offset, 3);
    }

    #[test]
    fn copying_gives_hex_digits_or_the_characters_the_side_shows() {
        let mut editor = editor(b"Hi\n\xff");
        assert_eq!(editor.copy().expect("read"), None, "nothing selected");
        apply(&mut editor, ByteInput::SelectAll);
        assert_eq!(editor.copy().expect("read").as_deref(), Some("48 69 0a ff"));
        apply(&mut editor, ByteInput::SwitchSide);
        assert_eq!(editor.copy().expect("read").as_deref(), Some("Hi.."));
    }

    #[test]
    fn cutting_removes_what_it_copies_as_one_step() {
        let mut editor = editor(b"abcdef");
        apply(&mut editor, ByteInput::SwitchSide);
        apply(&mut editor, mv(Motion::Right));
        apply(&mut editor, shift(Motion::Right));
        apply(&mut editor, shift(Motion::Right));
        let (text, outcome) = editor.cut().expect("read").expect("a selection");
        assert_eq!(text, "bc");
        assert!(outcome.bytes);
        assert_eq!(bytes(&mut editor), b"adef");
        apply(&mut editor, ByteInput::Undo);
        assert_eq!(bytes(&mut editor), b"abcdef");
    }

    #[test]
    fn pasting_hex_overwrites_as_typing_does() {
        let mut editor = editor(b"abcdef");
        let outcome = editor.paste("41 42").expect("hex");
        assert!(outcome.bytes);
        assert_eq!(bytes(&mut editor), b"ABcdef");
        assert_eq!(editor.cursor().offset, 2);
        apply(&mut editor, mv(Motion::DocumentEnd));
        editor.paste("0x2e2E").expect("hex");
        assert_eq!(bytes(&mut editor), b"ABcdef..", "appends at the end");
    }

    #[test]
    fn pasted_text_brings_its_utf8_bytes_on_the_characters_side() {
        let mut editor = editor(b"ab");
        apply(&mut editor, ByteInput::SwitchSide);
        apply(&mut editor, ByteInput::ToggleInsert);
        apply(&mut editor, mv(Motion::Right));
        editor.paste("ä").expect("text");
        assert_eq!(bytes(&mut editor), b"a\xc3\xa4b");
    }

    #[test]
    fn pasting_replaces_the_selection() {
        let mut editor = editor(b"abcdef");
        apply(&mut editor, ByteInput::SelectAll);
        editor.paste("00").expect("hex");
        assert_eq!(bytes(&mut editor), b"\0");
        assert_eq!(editor.selection(), None);
    }

    #[test]
    fn text_that_is_no_hex_is_not_pasted_on_the_digits_side() {
        let mut editor = editor(b"abc");
        let error = editor.paste("hello").expect_err("not hex");
        assert!(error.to_string().contains("'h'"), "{error}");
        assert_eq!(bytes(&mut editor), b"abc");
        assert!(!editor.can_undo());
    }

    #[test]
    fn dragging_selects_from_the_first_byte_to_the_one_under_the_mouse() {
        // Four bytes a line: 0123 / 4567 / 89
        let mut editor = editor(b"0123456789");
        let place = |index| Place {
            index,
            part: Part::HighNibble,
        };
        apply(
            &mut editor,
            ByteInput::Click {
                line: 0,
                place: place(2),
                extend: false,
            },
        );
        apply(
            &mut editor,
            ByteInput::Drag {
                line: 0,
                place: place(2),
            },
        );
        assert_eq!(editor.selection(), None, "still on the first byte");
        assert_eq!(editor.cursor().offset, 2);
        apply(
            &mut editor,
            ByteInput::Drag {
                line: 1,
                place: place(1),
            },
        );
        assert_eq!(editor.selection(), Some(2..6));
        apply(
            &mut editor,
            ByteInput::Drag {
                line: 0,
                place: place(0),
            },
        );
        assert_eq!(editor.selection(), Some(0..3));
    }

    #[test]
    fn shift_with_a_click_selects_from_the_cursor() {
        let mut editor = editor(b"0123456789");
        apply(&mut editor, mv(Motion::Right));
        apply(
            &mut editor,
            ByteInput::Click {
                line: 1,
                place: Place {
                    index: 0,
                    part: Part::Character,
                },
                extend: true,
            },
        );
        assert_eq!(editor.selection(), Some(1..4));
        apply(&mut editor, ByteInput::ClearSelection);
        assert_eq!(editor.selection(), None);
    }

    #[test]
    fn copying_more_than_the_limit_is_refused() {
        let len = MAX_COPY_BYTES as usize + 1;
        let mut editor = ByteEditor::new(Source::from_bytes(vec![0; len]), 16);
        apply(&mut editor, ByteInput::SelectAll);
        assert!(editor.copy().is_err());
    }

    #[test]
    fn a_reader_sees_the_edits() {
        let mut editor = editor(b"abc");
        typed(&mut editor, "58");
        let mut reader = editor.reader().expect("reader");
        let mut buffer = [0; 3];
        reader.read_at(0, &mut buffer).expect("read");
        assert_eq!(&buffer, b"Xbc");
    }

    #[test]
    fn moving_the_mouse_within_the_clicked_byte_keeps_the_digit_it_hit() {
        let mut editor = editor(b"0123");
        let low = Place {
            index: 1,
            part: Part::LowNibble,
        };
        apply(
            &mut editor,
            ByteInput::Click {
                line: 0,
                place: low,
                extend: false,
            },
        );
        apply(
            &mut editor,
            ByteInput::Drag {
                line: 0,
                place: low,
            },
        );
        assert!(editor.cursor().low);
        assert_eq!(editor.selection(), None);
    }
}
