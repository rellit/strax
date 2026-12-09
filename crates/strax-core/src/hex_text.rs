//! Bytes as text, for the clipboard and the search of the hex editor
//! (GOAL.md, M20): as hex digits, which keep every byte, and as the
//! printable characters the hex view shows.

use std::fmt;

/// Why text is not hex digits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HexError {
    /// A character that is no hex digit, at this character index.
    NotADigit { character: char, index: usize },
    /// A group of digits of odd length ends at this character index: a
    /// byte needs two digits.
    HalfByte { index: usize },
}

impl fmt::Display for HexError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotADigit { character, index } => write!(
                formatter,
                "{character:?} at character {} is not a hex digit",
                index + 1
            ),
            Self::HalfByte { index } => write!(
                formatter,
                "the digits before character {} are not whole bytes (two digits each)",
                index + 1
            ),
        }
    }
}

impl std::error::Error for HexError {}

/// Bytes as the hex view shows them: two lowercase digits a byte, with a
/// space between bytes.
pub fn format_hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut text = String::with_capacity(bytes.len() * 3);
    for (index, byte) in bytes.iter().enumerate() {
        if index > 0 {
            text.push(' ');
        }
        text.push(char::from(DIGITS[usize::from(byte >> 4)]));
        text.push(char::from(DIGITS[usize::from(byte & 0xf)]));
    }
    text
}

/// Bytes as the characters column of the hex view shows them: printable
/// ASCII as itself, every other byte as `.`.
pub fn printable_ascii(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|&byte| {
            if (0x20..=0x7e).contains(&byte) {
                char::from(byte)
            } else {
                '.'
            }
        })
        .collect()
}

/// The bytes written as hex digits in `text`: groups of digits in upper
/// or lower case, each of whole bytes, separated by spaces, tabs, line
/// breaks or commas; a group may start with `0x`. So `48 65 6c`,
/// `48656c` and `0x48, 0x65, 0x6C` are the same bytes.
pub fn parse_hex(text: &str) -> Result<Vec<u8>, HexError> {
    let mut bytes = Vec::new();
    let mut high: Option<u8> = None;
    let mut previous: Option<char> = None;
    let mut characters = text.chars().enumerate().peekable();
    while let Some((index, character)) = characters.next() {
        let starts_group = previous.is_none_or(is_separator);
        previous = Some(character);
        if is_separator(character) {
            if high.is_some() {
                return Err(HexError::HalfByte { index });
            }
            continue;
        }
        // "0x" before a group, not inside one.
        if character == '0'
            && starts_group
            && characters
                .peek()
                .is_some_and(|(_, next)| matches!(next, 'x' | 'X'))
        {
            characters.next();
            previous = Some('x');
            continue;
        }
        let Some(digit) = character.to_digit(16) else {
            return Err(HexError::NotADigit { character, index });
        };
        // A hex digit is below 16.
        let digit = digit as u8;
        match high.take() {
            Some(high) => bytes.push(high << 4 | digit),
            None => high = Some(digit),
        }
    }
    if high.is_some() {
        return Err(HexError::HalfByte {
            index: text.chars().count(),
        });
    }
    Ok(bytes)
}

/// What may stand between groups of hex digits.
fn is_separator(character: char) -> bool {
    character.is_whitespace() || character == ','
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_are_written_as_the_hex_view_shows_them() {
        assert_eq!(format_hex(&[0x48, 0x65, 0x0c, 0xff]), "48 65 0c ff");
        assert_eq!(format_hex(&[]), "");
    }

    #[test]
    fn only_printable_ascii_stays_as_it_is() {
        assert_eq!(printable_ascii(b"Hi!\0\n\x7f\xe4~"), "Hi!....~");
    }

    #[test]
    fn hex_digits_are_read_in_the_usual_spellings() {
        let expected = vec![0x48, 0x65, 0x6c];
        for text in [
            "48 65 6c",
            "48656c",
            "0x48, 0x65, 0x6C",
            "48\n65\t6C",
            " 4865 6c ",
            "0x48656c",
        ] {
            assert_eq!(parse_hex(text), Ok(expected.clone()), "{text:?}");
        }
        assert_eq!(parse_hex(""), Ok(Vec::new()));
    }

    #[test]
    fn written_hex_round_trips() {
        let bytes: Vec<u8> = (0..=255).collect();
        assert_eq!(parse_hex(&format_hex(&bytes)), Ok(bytes));
    }

    #[test]
    fn other_characters_are_refused_with_their_place() {
        assert_eq!(
            parse_hex("48 6g"),
            Err(HexError::NotADigit {
                character: 'g',
                index: 4
            })
        );
        assert_eq!(
            parse_hex("Hello"),
            Err(HexError::NotADigit {
                character: 'H',
                index: 0
            })
        );
        assert_eq!(
            parse_hex("4x"),
            Err(HexError::NotADigit {
                character: 'x',
                index: 1
            }),
            "0x only before a group"
        );
    }

    #[test]
    fn half_bytes_are_refused() {
        assert_eq!(parse_hex("486"), Err(HexError::HalfByte { index: 3 }));
        assert_eq!(parse_hex("4 86"), Err(HexError::HalfByte { index: 1 }));
    }

    #[test]
    fn errors_name_the_character_counted_from_one() {
        let error = parse_hex("48 6g").expect_err("not hex");
        assert_eq!(error.to_string(), "'g' at character 5 is not a hex digit");
    }
}
