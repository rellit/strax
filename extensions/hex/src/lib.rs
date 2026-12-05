//! The hex view of Strax as a WebAssembly extension (API 1,
//! docs/EXTENSIONS.md): per line the offset, 16 bytes in two groups of
//! eight and the same bytes as ASCII.
//!
//! ```text
//! 00000000  48 65 6c 6c 6f 2c 20 57  6f 72 6c 64 21 0a 00 00  Hello, World!...
//! ```
//!
//! The roles mark what a byte is: zero bytes muted, tab, line feed and
//! carriage return as keywords, other control characters special, bytes
//! from 0x80 on as numbers, printable ASCII as text. Strax picks the
//! colours.
//!
//! The view reads only the bytes of the lines it is asked for, so a file
//! of any size costs the same per screen.

#[cfg(target_arch = "wasm32")]
mod abi;

/// Bytes per line.
pub const BYTES_PER_LINE: u64 = 16;

/// Roles of API 1, by their byte.
pub mod role {
    /// Ordinary text: spaces and printable ASCII.
    pub const TEXT: u8 = 0;
    /// Offsets and zero bytes.
    pub const MUTED: u8 = 1;
    /// Bytes from 0x80 on.
    pub const NUMBER: u8 = 2;
    /// Tab, line feed, carriage return.
    pub const KEYWORD: u8 = 4;
    /// Other control characters.
    pub const SPECIAL: u8 = 5;
}

/// The number of lines for a file of `size` bytes; none for an empty one.
pub fn line_count(size: u64) -> u64 {
    size.div_ceil(BYTES_PER_LINE)
}

/// Hex digits of the offsets in a file of `size` bytes: eight, or as many
/// as the last offset needs, so all lines line up.
pub fn offset_digits(size: u64) -> usize {
    let last = size.saturating_sub(1);
    let digits = (u64::BITS - last.leading_zeros()).div_ceil(4) as usize;
    digits.max(8)
}

/// The role of a byte.
pub fn role_of(byte: u8) -> u8 {
    match byte {
        0 => role::MUTED,
        b'\t' | b'\n' | b'\r' => role::KEYWORD,
        0x20..=0x7e => role::TEXT,
        0x80..=0xff => role::NUMBER,
        _ => role::SPECIAL,
    }
}

/// The character for a byte in the ASCII column: itself if printable,
/// else a dot.
pub fn ascii_of(byte: u8) -> u8 {
    if (0x20..=0x7e).contains(&byte) {
        byte
    } else {
        b'.'
    }
}

/// One line of text with a role per character; all characters are ASCII.
#[derive(Debug, Default)]
struct Line {
    text: Vec<u8>,
    roles: Vec<u8>,
}

impl Line {
    fn push(&mut self, character: u8, role: u8) {
        self.text.push(character);
        self.roles.push(role);
    }

    fn push_hex(&mut self, value: u64, digits: usize, role: u8) {
        for shift in (0..digits).rev() {
            let nibble = (value >> (shift * 4)) & 0xf;
            self.push(HEX_DIGITS[nibble as usize], role);
        }
    }
}

const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

/// Appends the line for `bytes` (at most [`BYTES_PER_LINE`]) at `offset`
/// to `answer`, in the format of API 1: the length of the text as a
/// little-endian `u32`, the text, a role byte per character. A short last
/// line keeps the ASCII column in place.
pub fn push_line(answer: &mut Vec<u8>, offset: u64, bytes: &[u8], digits: usize) {
    let mut line = Line::default();
    line.push_hex(offset, digits, role::MUTED);
    line.push(b' ', role::TEXT);
    line.push(b' ', role::TEXT);
    for index in 0..BYTES_PER_LINE as usize {
        if index == BYTES_PER_LINE as usize / 2 {
            line.push(b' ', role::TEXT);
        }
        match bytes.get(index) {
            Some(&byte) => line.push_hex(u64::from(byte), 2, role_of(byte)),
            None => {
                line.push(b' ', role::TEXT);
                line.push(b' ', role::TEXT);
            }
        }
        line.push(b' ', role::TEXT);
    }
    line.push(b' ', role::TEXT);
    for &byte in bytes.iter().take(BYTES_PER_LINE as usize) {
        line.push(ascii_of(byte), role_of(byte));
    }
    // A line is at most 8 + 2 + 50 + 16 characters, or a few more for
    // offsets past 4 GiB.
    let length = line.text.len() as u32;
    answer.extend_from_slice(&length.to_le_bytes());
    answer.extend_from_slice(&line.text);
    answer.extend_from_slice(&line.roles);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The text and roles of the lines in an answer.
    fn lines(answer: &[u8]) -> Vec<(String, Vec<u8>)> {
        let mut rest = answer;
        let mut lines = Vec::new();
        while !rest.is_empty() {
            let (length, tail) = rest.split_at(4);
            let length = u32::from_le_bytes(length.try_into().expect("four bytes")) as usize;
            let (text, tail) = tail.split_at(length);
            let (roles, tail) = tail.split_at(length);
            lines.push((
                String::from_utf8(text.to_vec()).expect("ASCII"),
                roles.to_vec(),
            ));
            rest = tail;
        }
        lines
    }

    fn line(offset: u64, bytes: &[u8], size: u64) -> (String, Vec<u8>) {
        let mut answer = Vec::new();
        push_line(&mut answer, offset, bytes, offset_digits(size));
        lines(&answer).remove(0)
    }

    #[test]
    fn a_full_line_has_offset_two_groups_and_ascii() {
        let (text, _) = line(0x10, b"Hello, World!\n\0\0", 64);
        assert_eq!(
            text,
            "00000010  48 65 6c 6c 6f 2c 20 57  6f 72 6c 64 21 0a 00 00  Hello, World!..."
        );
    }

    #[test]
    fn a_short_last_line_keeps_the_ascii_column_in_place() {
        let (full, _) = line(0, &[0x41; 16], 20);
        let (short, _) = line(16, b"AB\x7f", 20);
        assert_eq!(
            short,
            "00000010  41 42 7f                                          AB."
        );
        assert_eq!(full.find("AAAA"), short.find("AB."));
    }

    #[test]
    fn every_character_has_a_role() {
        let (text, roles) = line(0, &[0, b'\t', b'a', 0x1b, 0xff], 5);
        assert_eq!(text.len(), roles.len());
        // Offset muted, then the hex digits of each byte.
        assert!(roles[..8].iter().all(|&role| role == role::MUTED));
        assert_eq!(&roles[10..12], &[role::MUTED; 2], "00");
        assert_eq!(&roles[13..15], &[role::KEYWORD; 2], "09");
        assert_eq!(&roles[16..18], &[role::TEXT; 2], "61");
        assert_eq!(&roles[19..21], &[role::SPECIAL; 2], "1b");
        assert_eq!(&roles[22..24], &[role::NUMBER; 2], "ff");
        // The ASCII column ends the line, a character per byte.
        assert_eq!(&text[text.len() - 5..], "..a..");
        assert_eq!(
            &roles[roles.len() - 5..],
            &[
                role::MUTED,
                role::KEYWORD,
                role::TEXT,
                role::SPECIAL,
                role::NUMBER
            ]
        );
    }

    #[test]
    fn offsets_grow_past_four_gibibytes() {
        assert_eq!(offset_digits(0), 8);
        assert_eq!(offset_digits(1 << 32), 8);
        assert_eq!(offset_digits((1 << 32) + 1), 9);
        let (text, _) = line(1 << 32, b"x", (1 << 32) + 1);
        assert!(text.starts_with("100000000  78"), "{text}");
    }

    #[test]
    fn lines_round_up_to_whole_rows_of_sixteen() {
        assert_eq!(line_count(0), 0);
        assert_eq!(line_count(1), 1);
        assert_eq!(line_count(16), 1);
        assert_eq!(line_count(17), 2);
        assert_eq!(line_count(100 * 1024 * 1024), 6_553_600);
    }

    #[test]
    fn only_printable_ascii_shows_as_itself() {
        assert_eq!(ascii_of(b' '), b' ');
        assert_eq!(ascii_of(b'~'), b'~');
        assert_eq!(ascii_of(0x7f), b'.');
        assert_eq!(ascii_of(0xe4), b'.');
        assert_eq!(ascii_of(b'\n'), b'.');
    }
}
