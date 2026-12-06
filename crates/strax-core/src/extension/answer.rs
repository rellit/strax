//! The answer of a view: lines of text with a role for every character.
//! Strax picks the colours from the theme; an extension never sees them.
//!
//! Format (docs/EXTENSIONS.md), little-endian, per line: the length of the
//! text in bytes as a `u32`, the text in UTF-8, then one role byte per
//! character. An editable view (one with `bytes_per_line` in its manifest)
//! adds a place per character as a `u16`: which byte of the line the
//! character stands for, and whether as a hex digit or as a character.

use super::ExtensionError;

/// The most characters a line may have.
pub const MAX_LINE_CHARS: usize = 4096;

/// What a character is, for its colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    /// Ordinary text.
    Text,
    /// Less important: addresses, padding, zeros.
    Muted,
    /// A number.
    Number,
    /// Text inside a value, such as printable characters.
    String,
    /// A word with a meaning of its own, such as a name or a heading.
    Keyword,
    /// Stands out: control characters, unusual values.
    Special,
}

impl Role {
    /// The role with the byte `code` of the API, if it has one.
    pub fn from_code(code: u8) -> Option<Self> {
        Some(match code {
            0 => Self::Text,
            1 => Self::Muted,
            2 => Self::Number,
            3 => Self::String,
            4 => Self::Keyword,
            5 => Self::Special,
            _ => return None,
        })
    }
}

/// Which byte of its line a character of an editable view stands for, and
/// how; Strax puts the cursor there and edits that byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Place {
    /// The byte, counted from the first byte of the line.
    pub index: u16,
    pub part: Part,
}

/// How a character shows its byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    /// The first hex digit: the upper four bits.
    HighNibble,
    /// The second hex digit: the lower four bits.
    LowNibble,
    /// The byte as one character.
    Character,
}

impl Place {
    /// The place with the code `code` of the API: none for 0, else the
    /// part in the upper two bits and the index in the lower fourteen.
    pub fn from_code(code: u16) -> Result<Option<Self>, u16> {
        let index = code & 0x3fff;
        let part = match code >> 14 {
            0 if index == 0 => return Ok(None),
            1 => Part::HighNibble,
            2 => Part::LowNibble,
            3 => Part::Character,
            _ => return Err(code),
        };
        Ok(Some(Self { index, part }))
    }
}

/// One line of a view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewLine {
    /// The text, without control characters.
    pub text: String,
    /// One role per character of `text`.
    pub roles: Vec<Role>,
    /// In an editable view one place per character of `text`; else empty.
    pub places: Vec<Option<Place>>,
}

/// Reads an answer of at most `wanted` lines; with `places` each line
/// carries the places of an editable view.
pub(crate) fn decode(
    mut bytes: &[u8],
    wanted: u32,
    places: bool,
) -> Result<Vec<ViewLine>, ExtensionError> {
    let mut lines = Vec::new();
    while !bytes.is_empty() {
        if lines.len() >= wanted as usize {
            return Err(broken(format!("more lines than the {wanted} asked for")));
        }
        let (mut line, mut rest) = decode_line(bytes)?;
        if places {
            (line.places, rest) = decode_places(rest, line.roles.len())?;
        }
        lines.push(line);
        bytes = rest;
    }
    Ok(lines)
}

fn decode_places(
    bytes: &[u8],
    chars: usize,
) -> Result<(Vec<Option<Place>>, &[u8]), ExtensionError> {
    let (codes, rest) = bytes
        .split_at_checked(chars * 2)
        .ok_or_else(|| broken("a line cut short in its places".into()))?;
    let places = codes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|code| {
            let code = u16::from_le_bytes(*code);
            Place::from_code(code).map_err(|code| broken(format!("the unknown place {code:#06x}")))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok((places, rest))
}

fn decode_line(bytes: &[u8]) -> Result<(ViewLine, &[u8]), ExtensionError> {
    let (length, rest) = bytes
        .split_first_chunk::<4>()
        .ok_or_else(|| broken("a line cut short before its length".into()))?;
    let length = u32::from_le_bytes(*length) as usize;
    if length > MAX_LINE_CHARS * 4 {
        return Err(broken(format!("a line of {length} bytes")));
    }
    let (text, rest) = rest
        .split_at_checked(length)
        .ok_or_else(|| broken("a line cut short in its text".into()))?;
    let text = std::str::from_utf8(text).map_err(|_| broken("a line that is not UTF-8".into()))?;
    if let Some(control) = text.chars().find(|c| c.is_control()) {
        return Err(broken(format!(
            "the control character U+{:04X} in a line",
            u32::from(control)
        )));
    }
    let chars = text.chars().count();
    if chars > MAX_LINE_CHARS {
        return Err(broken(format!("a line of {chars} characters")));
    }
    let (codes, rest) = rest
        .split_at_checked(chars)
        .ok_or_else(|| broken("a line cut short in its roles".into()))?;
    let roles = codes
        .iter()
        .map(|&code| {
            Role::from_code(code).ok_or_else(|| broken(format!("the unknown role {code}")))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let line = ViewLine {
        text: text.to_owned(),
        roles,
        places: Vec::new(),
    };
    Ok((line, rest))
}

fn broken(reason: String) -> ExtensionError {
    ExtensionError::BrokenAnswer { reason }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode(lines: &[(&str, &[u8])]) -> Vec<u8> {
        let mut bytes = Vec::new();
        for (text, roles) in lines {
            let length = u32::try_from(text.len()).expect("short line");
            bytes.extend_from_slice(&length.to_le_bytes());
            bytes.extend_from_slice(text.as_bytes());
            bytes.extend_from_slice(roles);
        }
        bytes
    }

    /// `encode` with a place code per character after the roles.
    fn encode_with_places(lines: &[(&str, &[u8], &[u16])]) -> Vec<u8> {
        let mut bytes = Vec::new();
        for (text, roles, places) in lines {
            bytes.extend(encode(&[(text, roles)]));
            for place in *places {
                bytes.extend_from_slice(&place.to_le_bytes());
            }
        }
        bytes
    }

    fn reason(result: Result<Vec<ViewLine>, ExtensionError>) -> String {
        match result {
            Err(ExtensionError::BrokenAnswer { reason }) => reason,
            other => panic!("expected a broken answer, got {other:?}"),
        }
    }

    #[test]
    fn lines_carry_one_role_per_character() {
        let bytes = encode(&[("0a ü", &[1, 2, 0, 5]), ("", &[])]);
        let lines = decode(&bytes, 2, false).expect("valid answer");
        assert_eq!(
            lines,
            vec![
                ViewLine {
                    text: "0a ü".into(),
                    roles: vec![Role::Muted, Role::Number, Role::Text, Role::Special],
                    places: Vec::new(),
                },
                ViewLine {
                    text: String::new(),
                    roles: Vec::new(),
                    places: Vec::new(),
                },
            ]
        );
    }

    #[test]
    fn an_editable_view_says_which_byte_each_character_shows() {
        let high = |index: u16| (1 << 14) | index;
        let low = |index: u16| (2 << 14) | index;
        let character = |index: u16| (3 << 14) | index;
        let bytes = encode_with_places(&[(
            "0 4f O",
            &[1, 0, 0, 0, 0, 0],
            &[0, 0, high(1), low(1), 0, character(1)],
        )]);
        let lines = decode(&bytes, 1, true).expect("valid answer");
        let place = |index, part| Some(Place { index, part });
        assert_eq!(
            lines[0].places,
            vec![
                None,
                None,
                place(1, Part::HighNibble),
                place(1, Part::LowNibble),
                None,
                place(1, Part::Character),
            ]
        );
    }

    #[test]
    fn a_place_without_a_part_is_refused() {
        let bytes = encode_with_places(&[("a", &[0], &[5])]);
        assert!(reason(decode(&bytes, 1, true)).contains("unknown place 0x0005"));
    }

    #[test]
    fn missing_places_are_refused() {
        let bytes = encode_with_places(&[("ab", &[0, 0], &[0])]);
        assert!(reason(decode(&bytes, 1, true)).contains("cut short in its places"));
    }

    #[test]
    fn an_empty_answer_has_no_lines() {
        assert_eq!(decode(&[], 10, false).expect("valid answer"), Vec::new());
    }

    #[test]
    fn more_lines_than_asked_for_are_refused() {
        let bytes = encode(&[("a", &[0]), ("b", &[0])]);
        assert!(reason(decode(&bytes, 1, false)).contains("more lines"));
    }

    #[test]
    fn an_unknown_role_is_refused() {
        let bytes = encode(&[("a", &[6])]);
        assert!(reason(decode(&bytes, 1, false)).contains("unknown role 6"));
    }

    #[test]
    fn missing_roles_are_refused() {
        let bytes = encode(&[("ab", &[0])]);
        assert!(reason(decode(&bytes, 1, false)).contains("cut short"));
    }

    #[test]
    fn invalid_utf8_is_refused() {
        let mut bytes = 1u32.to_le_bytes().to_vec();
        bytes.extend_from_slice(&[0xff, 0]);
        assert!(reason(decode(&bytes, 1, false)).contains("not UTF-8"));
    }

    #[test]
    fn control_characters_are_refused() {
        let bytes = encode(&[("a\nb", &[0, 0, 0])]);
        assert!(reason(decode(&bytes, 1, false)).contains("U+000A"));
    }

    #[test]
    fn overlong_lines_are_refused() {
        let text = "x".repeat(MAX_LINE_CHARS + 1);
        let roles = vec![0; text.len()];
        let bytes = encode(&[(&text, &roles)]);
        assert!(reason(decode(&bytes, 1, false)).contains("4097 characters"));
    }
}
