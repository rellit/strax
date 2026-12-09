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
//! The view is editable: every hex digit and every ASCII character says
//! which byte of its line it shows (its place), and Strax edits that byte.
//! A line after the last byte is always there, so the cursor has a place
//! to append at.
//!
//! The view reads only the bytes of the lines it is asked for, so a file
//! of any size costs the same per screen.

#[cfg(target_arch = "wasm32")]
mod abi;

/// Bytes per line; `bytes_per_line` in `extension.toml` says the same.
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

/// Places of API 1: the part in the upper two bits of the code, the
/// index of the byte in its line in the lower fourteen.
pub mod place {
    /// A character that stands for no byte.
    pub const NONE: u16 = 0;

    /// The first hex digit of byte `index`.
    pub fn high_nibble(index: usize) -> u16 {
        (1 << 14) | index as u16
    }

    /// The second hex digit of byte `index`.
    pub fn low_nibble(index: usize) -> u16 {
        (2 << 14) | index as u16
    }

    /// Byte `index` as a character.
    pub fn character(index: usize) -> u16 {
        (3 << 14) | index as u16
    }
}

/// The number of lines for a file of `size` bytes: every byte's line and
/// the line where the next byte would go, so even an empty file has one.
pub fn line_count(size: u64) -> u64 {
    size / BYTES_PER_LINE + 1
}

/// Hex digits of the offsets in a file of `size` bytes: eight, or as many
/// as the offset of the last line needs, so all lines line up.
pub fn offset_digits(size: u64) -> usize {
    let last = (line_count(size) - 1) * BYTES_PER_LINE;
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

/// One line of text with a role and a place per character; all
/// characters are ASCII.
#[derive(Debug, Default)]
struct Line {
    text: Vec<u8>,
    roles: Vec<u8>,
    places: Vec<u16>,
}

impl Line {
    fn push(&mut self, character: u8, role: u8, place: u16) {
        self.text.push(character);
        self.roles.push(role);
        self.places.push(place);
    }

    fn push_offset(&mut self, value: u64, digits: usize) {
        for shift in (0..digits).rev() {
            let nibble = (value >> (shift * 4)) & 0xf;
            self.push(HEX_DIGITS[nibble as usize], role::MUTED, place::NONE);
        }
    }
}

const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

/// Appends the line for `bytes` (at most [`BYTES_PER_LINE`]) at `offset`
/// to `answer`, in the format of API 1 for an editable view: the length
/// of the text as a little-endian `u32`, the text, a role byte per
/// character, a little-endian `u16` place per character. Where bytes are
/// missing (a short last line) the spaces still have the places of those
/// bytes, so the ASCII column stays in place and the cursor finds where
/// the next byte goes.
pub fn push_line(answer: &mut Vec<u8>, offset: u64, bytes: &[u8], digits: usize) {
    let mut line = Line::default();
    line.push_offset(offset, digits);
    line.push(b' ', role::TEXT, place::NONE);
    line.push(b' ', role::TEXT, place::NONE);
    for index in 0..BYTES_PER_LINE as usize {
        if index == BYTES_PER_LINE as usize / 2 {
            line.push(b' ', role::TEXT, place::NONE);
        }
        let (high, low, role) = match bytes.get(index) {
            Some(&byte) => (
                HEX_DIGITS[usize::from(byte >> 4)],
                HEX_DIGITS[usize::from(byte & 0xf)],
                role_of(byte),
            ),
            None => (b' ', b' ', role::TEXT),
        };
        line.push(high, role, place::high_nibble(index));
        line.push(low, role, place::low_nibble(index));
        line.push(b' ', role::TEXT, place::NONE);
    }
    line.push(b' ', role::TEXT, place::NONE);
    for index in 0..BYTES_PER_LINE as usize {
        let (character, role) = match bytes.get(index) {
            Some(&byte) => (ascii_of(byte), role_of(byte)),
            None => (b' ', role::TEXT),
        };
        line.push(character, role, place::character(index));
    }
    // A line is at most 8 + 2 + 50 + 16 characters, or a few more for
    // offsets past 4 GiB.
    let length = line.text.len() as u32;
    answer.extend_from_slice(&length.to_le_bytes());
    answer.extend_from_slice(&line.text);
    answer.extend_from_slice(&line.roles);
    for place in &line.places {
        answer.extend_from_slice(&place.to_le_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line of an answer: text, roles, places.
    struct Decoded {
        text: String,
        roles: Vec<u8>,
        places: Vec<u16>,
    }

    /// The lines in an answer.
    fn lines(answer: &[u8]) -> Vec<Decoded> {
        let mut rest = answer;
        let mut lines = Vec::new();
        while !rest.is_empty() {
            let (length, tail) = rest.split_at(4);
            let length = u32::from_le_bytes(length.try_into().expect("four bytes")) as usize;
            let (text, tail) = tail.split_at(length);
            let (roles, tail) = tail.split_at(length);
            let (places, tail) = tail.split_at(length * 2);
            lines.push(Decoded {
                text: String::from_utf8(text.to_vec()).expect("ASCII"),
                roles: roles.to_vec(),
                places: places
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|code| u16::from_le_bytes(*code))
                    .collect(),
            });
            rest = tail;
        }
        lines
    }

    fn line(offset: u64, bytes: &[u8], size: u64) -> Decoded {
        let mut answer = Vec::new();
        push_line(&mut answer, offset, bytes, offset_digits(size));
        lines(&answer).remove(0)
    }

    /// The column of `place` in a line.
    fn column(line: &Decoded, place: u16) -> usize {
        line.places
            .iter()
            .position(|&found| found == place)
            .expect("the place is in the line")
    }

    #[test]
    fn a_full_line_has_offset_two_groups_and_ascii() {
        let line = line(0x10, b"Hello, World!\n\0\0", 64);
        assert_eq!(
            line.text,
            "00000010  48 65 6c 6c 6f 2c 20 57  6f 72 6c 64 21 0a 00 00  Hello, World!..."
        );
    }

    #[test]
    fn a_short_last_line_keeps_the_ascii_column_in_place() {
        let full = line(0, &[0x41; 16], 20);
        let short = line(16, b"AB\x7f", 20);
        assert_eq!(
            short.text.trim_end(),
            "00000010  41 42 7f                                          AB."
        );
        assert_eq!(full.text.find("AAAA"), short.text.find("AB."));
        assert_eq!(full.text.len(), short.text.len());
    }

    #[test]
    fn every_character_has_a_role_and_a_place() {
        let line = line(0, &[0, b'\t', b'a', 0x1b, 0xff], 5);
        assert_eq!(line.text.len(), line.roles.len());
        assert_eq!(line.text.len(), line.places.len());
        let roles = &line.roles;
        // Offset muted, then the hex digits of each byte.
        assert!(roles[..8].iter().all(|&role| role == role::MUTED));
        assert_eq!(&roles[10..12], &[role::MUTED; 2], "00");
        assert_eq!(&roles[13..15], &[role::KEYWORD; 2], "09");
        assert_eq!(&roles[16..18], &[role::TEXT; 2], "61");
        assert_eq!(&roles[19..21], &[role::SPECIAL; 2], "1b");
        assert_eq!(&roles[22..24], &[role::NUMBER; 2], "ff");
        // The ASCII column, a character per byte.
        let ascii = column(&line, place::character(0));
        assert_eq!(&line.text[ascii..ascii + 5], "..a..");
        assert_eq!(
            &roles[ascii..ascii + 5],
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
    fn every_byte_has_two_hex_digits_and_a_character_that_point_back_to_it() {
        let bytes: Vec<u8> = (0xa0..0xb0).collect();
        let line = line(0, &bytes, 16);
        for (index, byte) in bytes.iter().enumerate() {
            let high = column(&line, place::high_nibble(index));
            let low = column(&line, place::low_nibble(index));
            assert_eq!(low, high + 1);
            assert_eq!(line.text[high..=low], format!("{byte:02x}"));
            let character = column(&line, place::character(index));
            assert_eq!(&line.text[character..=character], ".");
        }
        let marked = line.places.iter().filter(|&&place| place != 0).count();
        assert_eq!(marked, 16 * 3, "nothing else points to a byte");
    }

    #[test]
    fn a_short_line_marks_where_the_next_byte_would_go() {
        let short = line(16, b"AB", 18);
        let full = line(0, &[0; 16], 18);
        for part in [place::high_nibble(2), place::character(2)] {
            assert_eq!(column(&short, part), column(&full, part));
        }
    }

    #[test]
    fn offsets_grow_past_four_gibibytes() {
        assert_eq!(offset_digits(0), 8);
        assert_eq!(offset_digits((1 << 32) - 1), 8);
        // The line after the last byte starts at 0x100000000.
        assert_eq!(offset_digits(1 << 32), 9);
        let line = line(1 << 32, b"x", (1 << 32) + 1);
        assert!(line.text.starts_with("100000000  78"), "{}", line.text);
    }

    #[test]
    fn there_is_always_a_line_after_the_last_byte() {
        assert_eq!(line_count(0), 1);
        assert_eq!(line_count(1), 1);
        assert_eq!(line_count(15), 1);
        assert_eq!(line_count(16), 2);
        assert_eq!(line_count(17), 2);
        assert_eq!(line_count(100 * 1024 * 1024), 6_553_601);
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
