//! The answer of a view: lines of text with a role for every character.
//! Strax picks the colours from the theme; an extension never sees them.
//!
//! Format (docs/EXTENSIONS.md), little-endian, per line: the length of the
//! text in bytes as a `u32`, the text in UTF-8, then one role byte per
//! character.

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

/// One line of a view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewLine {
    /// The text, without control characters.
    pub text: String,
    /// One role per character of `text`.
    pub roles: Vec<Role>,
}

/// Reads an answer of at most `wanted` lines.
pub(crate) fn decode(mut bytes: &[u8], wanted: u32) -> Result<Vec<ViewLine>, ExtensionError> {
    let mut lines = Vec::new();
    while !bytes.is_empty() {
        if lines.len() >= wanted as usize {
            return Err(broken(format!("more lines than the {wanted} asked for")));
        }
        let (line, rest) = decode_line(bytes)?;
        lines.push(line);
        bytes = rest;
    }
    Ok(lines)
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

    fn reason(result: Result<Vec<ViewLine>, ExtensionError>) -> String {
        match result {
            Err(ExtensionError::BrokenAnswer { reason }) => reason,
            other => panic!("expected a broken answer, got {other:?}"),
        }
    }

    #[test]
    fn lines_carry_one_role_per_character() {
        let bytes = encode(&[("0a ü", &[1, 2, 0, 5]), ("", &[])]);
        let lines = decode(&bytes, 2).expect("valid answer");
        assert_eq!(
            lines,
            vec![
                ViewLine {
                    text: "0a ü".into(),
                    roles: vec![Role::Muted, Role::Number, Role::Text, Role::Special],
                },
                ViewLine {
                    text: String::new(),
                    roles: Vec::new(),
                },
            ]
        );
    }

    #[test]
    fn an_empty_answer_has_no_lines() {
        assert_eq!(decode(&[], 10).expect("valid answer"), Vec::new());
    }

    #[test]
    fn more_lines_than_asked_for_are_refused() {
        let bytes = encode(&[("a", &[0]), ("b", &[0])]);
        assert!(reason(decode(&bytes, 1)).contains("more lines"));
    }

    #[test]
    fn an_unknown_role_is_refused() {
        let bytes = encode(&[("a", &[6])]);
        assert!(reason(decode(&bytes, 1)).contains("unknown role 6"));
    }

    #[test]
    fn missing_roles_are_refused() {
        let bytes = encode(&[("ab", &[0])]);
        assert!(reason(decode(&bytes, 1)).contains("cut short"));
    }

    #[test]
    fn invalid_utf8_is_refused() {
        let mut bytes = 1u32.to_le_bytes().to_vec();
        bytes.extend_from_slice(&[0xff, 0]);
        assert!(reason(decode(&bytes, 1)).contains("not UTF-8"));
    }

    #[test]
    fn control_characters_are_refused() {
        let bytes = encode(&[("a\nb", &[0, 0, 0])]);
        assert!(reason(decode(&bytes, 1)).contains("U+000A"));
    }

    #[test]
    fn overlong_lines_are_refused() {
        let text = "x".repeat(MAX_LINE_CHARS + 1);
        let roles = vec![0; text.len()];
        let bytes = encode(&[(&text, &roles)]);
        assert!(reason(decode(&bytes, 1)).contains("4097 characters"));
    }
}
