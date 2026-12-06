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

use std::io;
use std::path::Path;

use strax_core::extension::{Part, Place, Source};
use strax_core::{ByteEdits, ByteHistory, Motion};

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
    Move(Motion),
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
    /// A click on the character at `place` of line `line`.
    Click {
        line: u64,
        place: Place,
    },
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
            insert: false,
            bytes_per_line: u64::from(bytes_per_line.max(1)),
        }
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
        let before = (self.cursor, self.insert);
        let mut bytes = false;
        match input {
            ByteInput::Type(text) => {
                for character in text.chars() {
                    bytes |= self.type_char(character)?;
                }
            }
            ByteInput::Move(motion) => self.move_cursor(motion),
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
            ByteInput::Click { line, place } => self.click(line, place),
        }
        if bytes {
            self.source.set_edits(self.history.edits().clone());
        }
        Ok(Outcome {
            bytes,
            cursor: before != (self.cursor, self.insert),
        })
    }

    /// Types one character at the cursor; returns whether a byte changed.
    fn type_char(&mut self, character: char) -> io::Result<bool> {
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
                "the file became shorter while it was edited",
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
        let offset = line * self.bytes_per_line + u64::from(place.index);
        self.cursor = ByteCursor {
            offset: offset.min(self.len()),
            side: match place.part {
                Part::Character => Side::Characters,
                Part::HighNibble | Part::LowNibble => Side::Digits,
            },
            low: place.part == Part::LowNibble && offset < self.len(),
        };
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
            .map_err(|_| io::Error::other("too many bytes to hold in memory"))?;
        let mut bytes = vec![0; len];
        let read = self.source.read_at(0, &mut bytes)?;
        bytes.truncate(read);
        Ok(bytes)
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
        apply(&mut editor, ByteInput::Move(Motion::DocumentEnd));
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
        apply(&mut editor, ByteInput::Move(Motion::Right));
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
        apply(&mut editor, ByteInput::Move(Motion::DocumentEnd));
        apply(&mut editor, ByteInput::Backspace);
        apply(&mut editor, ByteInput::Move(Motion::DocumentStart));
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
            apply(&mut editor, ByteInput::Move(motion));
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
        apply(&mut editor, ByteInput::Move(Motion::Left));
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
        apply(&mut editor, ByteInput::Move(Motion::Down));
        apply(&mut editor, ByteInput::Move(Motion::Right));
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
}
