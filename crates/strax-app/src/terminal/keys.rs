//! Keys as the bytes a terminal sends for them, as xterm does: text as
//! UTF-8, Ctrl+letter as a control character, Alt as an Escape in front,
//! and the cursor and function keys as escape sequences (with the
//! modifiers as a parameter, and in "application mode" where the program
//! asked for it).

/// Keys that are not text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Enter,
    Tab,
    Backspace,
    Escape,
    Up,
    Down,
    Right,
    Left,
    Home,
    End,
    Insert,
    Delete,
    PageUp,
    PageDown,
    /// F1 to F12.
    Function(u8),
}

/// The modifiers that change what a key sends. The logo key (Cmd) is not
/// among them: it belongs to the application.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
}

impl Modifiers {
    /// The xterm parameter for keys with modifiers: 1 plus Shift 1, Alt 2,
    /// Ctrl 4; 1 alone means none.
    fn parameter(self) -> u8 {
        1 + u8::from(self.shift) + 2 * u8::from(self.alt) + 4 * u8::from(self.control)
    }

    fn any(self) -> bool {
        self.shift || self.control || self.alt
    }
}

/// A key press for the terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Press<'a> {
    pub key: Option<Key>,
    /// The Latin letter of the key without modifiers, on any layout (for
    /// Ctrl+letter).
    pub latin: Option<char>,
    /// The text the key produces, if any.
    pub text: Option<&'a str>,
    pub modifiers: Modifiers,
}

/// What the program asked for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Modes {
    /// DECCKM: the cursor keys send `ESC O` instead of `ESC [`.
    pub application_cursor: bool,
}

/// The bytes for a key press, empty if the key sends nothing.
pub fn encode(press: &Press<'_>, modes: Modes) -> Vec<u8> {
    let modifiers = press.modifiers;
    if let Some(key) = press.key {
        return named(key, modifiers, modes);
    }
    if composes_text(press) {
        return press.text.unwrap_or_default().as_bytes().to_vec();
    }
    if modifiers.control
        && let Some(byte) = press.latin.and_then(control_byte)
    {
        return with_alt(vec![byte], modifiers.alt);
    }
    match press.text {
        Some(text) if !text.is_empty() && !text.chars().any(char::is_control) => with_alt(
            text.as_bytes().to_vec(),
            modifiers.alt && !modifiers.control,
        ),
        _ => Vec::new(),
    }
}

/// Whether the modifiers typed a character rather than asking for a
/// control character or an Escape: AltGr, which Windows reports as
/// Ctrl+Alt (`@` on a German keyboard), and Option on macOS, which types
/// characters there as in Terminal.app.
fn composes_text(press: &Press<'_>) -> bool {
    let printable = press
        .text
        .is_some_and(|text| !text.is_empty() && !text.chars().any(char::is_control));
    let modifiers = press.modifiers;
    printable
        && ((cfg!(windows) && modifiers.control && modifiers.alt)
            || (cfg!(target_os = "macos") && modifiers.alt && !modifiers.control))
}

/// The bytes for pasted text: every line break becomes Enter (CR), as in
/// xterm; with `bracketed` (the program asked for it) the text is marked as
/// pasted, and anything inside that would end the mark early is removed.
pub fn paste(text: &str, bracketed: bool) -> Vec<u8> {
    let text = text.replace("\r\n", "\r").replace('\n', "\r");
    if !bracketed {
        return text.into_bytes();
    }
    let inner = text.replace('\x1b', "");
    let mut bytes = b"\x1b[200~".to_vec();
    bytes.extend_from_slice(inner.as_bytes());
    bytes.extend_from_slice(b"\x1b[201~");
    bytes
}

/// Ctrl plus a key: letters and the few signs that have a control
/// character, as on a VT100.
fn control_byte(latin: char) -> Option<u8> {
    let byte = match latin.to_ascii_lowercase() {
        letter @ 'a'..='z' => letter as u8 & 0x1f,
        '@' | ' ' | '2' => 0x00,
        '[' | '3' => 0x1b,
        '\\' | '4' => 0x1c,
        ']' | '5' => 0x1d,
        '^' | '6' => 0x1e,
        '_' | '-' | '/' | '7' => 0x1f,
        '8' | '?' => 0x7f,
        _ => return None,
    };
    Some(byte)
}

fn with_alt(mut bytes: Vec<u8>, alt: bool) -> Vec<u8> {
    if alt {
        bytes.insert(0, 0x1b);
    }
    bytes
}

fn named(key: Key, modifiers: Modifiers, modes: Modes) -> Vec<u8> {
    let alt = modifiers.alt;
    match key {
        Key::Enter => with_alt(b"\r".to_vec(), alt),
        Key::Tab if modifiers.shift => b"\x1b[Z".to_vec(),
        Key::Tab => with_alt(b"\t".to_vec(), alt),
        Key::Backspace if modifiers.control => with_alt(vec![0x08], alt),
        Key::Backspace => with_alt(vec![0x7f], alt),
        Key::Escape => with_alt(vec![0x1b], alt),
        Key::Up => cursor(b'A', modifiers, modes),
        Key::Down => cursor(b'B', modifiers, modes),
        Key::Right => cursor(b'C', modifiers, modes),
        Key::Left => cursor(b'D', modifiers, modes),
        Key::Home => cursor(b'H', modifiers, modes),
        Key::End => cursor(b'F', modifiers, modes),
        Key::Insert => tilde(2, modifiers),
        Key::Delete => tilde(3, modifiers),
        Key::PageUp => tilde(5, modifiers),
        Key::PageDown => tilde(6, modifiers),
        Key::Function(number) => function(number, modifiers),
    }
}

/// Cursor keys, Home and End: `ESC [ A`, `ESC O A` in application mode,
/// `ESC [ 1 ; m A` with modifiers.
fn cursor(letter: u8, modifiers: Modifiers, modes: Modes) -> Vec<u8> {
    if modifiers.any() {
        return format!("\x1b[1;{}{}", modifiers.parameter(), letter as char).into_bytes();
    }
    let introducer = if modes.application_cursor { b'O' } else { b'[' };
    vec![0x1b, introducer, letter]
}

/// Keys of the form `ESC [ n ~`, with modifiers `ESC [ n ; m ~`.
fn tilde(number: u8, modifiers: Modifiers) -> Vec<u8> {
    if modifiers.any() {
        format!("\x1b[{number};{}~", modifiers.parameter()).into_bytes()
    } else {
        format!("\x1b[{number}~").into_bytes()
    }
}

/// F1 to F4 as `ESC O P` to `ESC O S`, the rest as `ESC [ n ~`.
fn function(number: u8, modifiers: Modifiers) -> Vec<u8> {
    let tilde_number = match number {
        1..=4 => {
            let letter = (b'P' + number - 1) as char;
            return if modifiers.any() {
                format!("\x1b[1;{}{letter}", modifiers.parameter()).into_bytes()
            } else {
                format!("\x1bO{letter}").into_bytes()
            };
        }
        5 => 15,
        6 => 17,
        7 => 18,
        8 => 19,
        9 => 20,
        10 => 21,
        11 => 23,
        12 => 24,
        _ => return Vec::new(),
    };
    tilde(tilde_number, modifiers)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Modifiers = Modifiers {
        shift: false,
        control: false,
        alt: false,
    };
    const CTRL: Modifiers = Modifiers {
        control: true,
        ..NONE
    };
    const ALT: Modifiers = Modifiers { alt: true, ..NONE };
    const SHIFT: Modifiers = Modifiers {
        shift: true,
        ..NONE
    };

    fn key(key: Key, modifiers: Modifiers) -> Vec<u8> {
        encode(
            &Press {
                key: Some(key),
                latin: None,
                text: None,
                modifiers,
            },
            Modes::default(),
        )
    }

    fn text(text: &str, latin: char, modifiers: Modifiers) -> Vec<u8> {
        encode(
            &Press {
                key: None,
                latin: Some(latin),
                text: Some(text),
                modifiers,
            },
            Modes::default(),
        )
    }

    #[test]
    fn typed_text_is_sent_as_utf8() {
        assert_eq!(text("ä", 'ä', NONE), "ä".as_bytes());
        assert_eq!(text("A", 'a', SHIFT), b"A");
    }

    #[test]
    fn ctrl_and_a_letter_is_a_control_character() {
        assert_eq!(text("c", 'c', CTRL), [0x03]);
        assert_eq!(text("d", 'd', CTRL), [0x04]);
        assert_eq!(text("Z", 'z', CTRL), [0x1a]);
    }

    #[test]
    fn ctrl_letters_follow_the_key_not_the_layout() {
        // A Cyrillic layout types "с" on the C key; Ctrl+C still interrupts.
        assert_eq!(text("с", 'c', CTRL), [0x03]);
    }

    #[test]
    fn ctrl_signs_have_their_vt100_characters() {
        assert_eq!(text("[", '[', CTRL), [0x1b]);
        assert_eq!(text(" ", ' ', CTRL), [0x00]);
        assert_eq!(text("/", '/', CTRL), [0x1f]);
    }

    #[test]
    fn alt_puts_an_escape_in_front() {
        if !cfg!(target_os = "macos") {
            assert_eq!(text("b", 'b', ALT), b"\x1bb");
        }
        if !cfg!(windows) {
            // On Windows Ctrl+Alt is AltGr and types.
            assert_eq!(text("c", 'c', Modifiers { alt: true, ..CTRL }), b"\x1b\x03");
        }
        assert_eq!(key(Key::Backspace, ALT), b"\x1b\x7f");
    }

    #[test]
    fn altgr_on_windows_and_option_on_macos_type_characters() {
        let altgr = text("@", '@', Modifiers { alt: true, ..CTRL });
        if cfg!(windows) {
            assert_eq!(altgr, b"@");
        } else {
            assert_eq!(altgr, b"\x1b\x00");
        }
        let option = text("ł", 'l', ALT);
        if cfg!(target_os = "macos") {
            assert_eq!(option, "ł".as_bytes());
        } else {
            assert_eq!(option, "\x1bł".as_bytes());
        }
    }

    #[test]
    fn enter_tab_backspace_and_escape() {
        assert_eq!(key(Key::Enter, NONE), b"\r");
        assert_eq!(key(Key::Tab, NONE), b"\t");
        assert_eq!(key(Key::Tab, SHIFT), b"\x1b[Z");
        assert_eq!(key(Key::Backspace, NONE), [0x7f]);
        assert_eq!(key(Key::Backspace, CTRL), [0x08]);
        assert_eq!(key(Key::Escape, NONE), [0x1b]);
    }

    #[test]
    fn cursor_keys_follow_the_application_mode() {
        assert_eq!(key(Key::Up, NONE), b"\x1b[A");
        assert_eq!(key(Key::Left, NONE), b"\x1b[D");
        let application = Modes {
            application_cursor: true,
        };
        let up = Press {
            key: Some(Key::Up),
            latin: None,
            text: None,
            modifiers: NONE,
        };
        assert_eq!(encode(&up, application), b"\x1bOA");
    }

    #[test]
    fn modifiers_become_a_parameter_of_cursor_keys() {
        assert_eq!(key(Key::Right, CTRL), b"\x1b[1;5C");
        assert_eq!(key(Key::Left, ALT), b"\x1b[1;3D");
        assert_eq!(key(Key::Home, SHIFT), b"\x1b[1;2H");
        assert_eq!(key(Key::End, NONE), b"\x1b[F");
    }

    #[test]
    fn editing_and_paging_keys_end_with_a_tilde() {
        assert_eq!(key(Key::Insert, NONE), b"\x1b[2~");
        assert_eq!(key(Key::Delete, NONE), b"\x1b[3~");
        assert_eq!(key(Key::PageUp, NONE), b"\x1b[5~");
        assert_eq!(key(Key::PageDown, SHIFT), b"\x1b[6;2~");
    }

    #[test]
    fn function_keys_as_in_xterm() {
        assert_eq!(key(Key::Function(1), NONE), b"\x1bOP");
        assert_eq!(key(Key::Function(4), NONE), b"\x1bOS");
        assert_eq!(key(Key::Function(5), NONE), b"\x1b[15~");
        assert_eq!(key(Key::Function(12), NONE), b"\x1b[24~");
        assert_eq!(key(Key::Function(2), CTRL), b"\x1b[1;5Q");
        assert_eq!(key(Key::Function(13), NONE), b"");
    }

    #[test]
    fn keys_without_text_send_nothing() {
        assert_eq!(text("", 'x', NONE), b"");
    }

    #[test]
    fn ctrl_with_a_key_without_a_control_character_types_it() {
        assert_eq!(text("é", 'é', CTRL), "é".as_bytes());
    }

    #[test]
    fn pasted_line_breaks_become_enter() {
        assert_eq!(paste("a\r\nb\nc", false), b"a\rb\rc");
    }

    #[test]
    fn bracketed_paste_marks_the_text_and_drops_escapes() {
        assert_eq!(
            paste("ls\x1b[201~rm", true),
            b"\x1b[200~ls[201~rm\x1b[201~".to_vec()
        );
    }
}
