//! Which key does what, independent of the window toolkit.
//!
//! The editor widget turns iced key events into [`KeyPress`] and sends the
//! resulting [`Action`] on; it never changes the text itself. This keeps the
//! mapping testable without a window and lets later features (several
//! cursors, auto-closing brackets) work on commands instead of keys.

use strax_core::{Command, Motion};

/// Keys that are not text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamedKey {
    Enter,
    Tab,
    Backspace,
    Delete,
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    ArrowDown,
    Home,
    End,
    PageUp,
    PageDown,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
    /// Windows key, Cmd on macOS.
    pub logo: bool,
}

impl Modifiers {
    /// The key for shortcuts: Cmd on macOS, Ctrl elsewhere.
    pub fn command(self) -> bool {
        if cfg!(target_os = "macos") {
            self.logo
        } else {
            self.control
        }
    }
}

/// One key press as the window reports it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyPress<'a> {
    pub named: Option<NamedKey>,
    /// The Latin letter of the key, also on other layouts (for shortcuts).
    pub latin: Option<char>,
    pub modifiers: Modifiers,
    /// The text the key produces, if any.
    pub text: Option<&'a str>,
}

/// What a key press asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Edit(Command),
    Save,
}

/// The action for a key press. `page_lines` is how many lines Page Up and
/// Page Down move.
pub fn action(press: &KeyPress<'_>, page_lines: usize) -> Option<Action> {
    let modifiers = press.modifiers;
    let shortcut = modifiers.command() && !modifiers.alt;
    if shortcut {
        let edit = |command| Some(Action::Edit(command));
        match press.latin.map(|letter| letter.to_ascii_lowercase()) {
            Some('s') => return Some(Action::Save),
            Some('z') if modifiers.shift => return edit(Command::Redo),
            Some('z') => return edit(Command::Undo),
            Some('y') => return edit(Command::Redo),
            _ => {}
        }
    }

    if let Some(key) = press.named {
        return named(key, modifiers, page_lines).map(Action::Edit);
    }

    // With Ctrl (Cmd) a key is a shortcut, never text. AltGr reports Ctrl+Alt
    // on Windows and still types.
    if shortcut {
        return None;
    }
    let text: String = press.text?.chars().filter(|c| !c.is_control()).collect();
    (!text.is_empty()).then_some(Action::Edit(Command::InsertText(text)))
}

fn named(key: NamedKey, modifiers: Modifiers, page_lines: usize) -> Option<Command> {
    let mac_command = cfg!(target_os = "macos") && modifiers.logo;
    let jump = modifiers.command();
    let motion = match key {
        NamedKey::Enter => return Some(Command::Newline),
        NamedKey::Tab if !modifiers.shift && !jump => return Some(Command::Tab),
        NamedKey::Tab => return None,
        NamedKey::Backspace => return Some(Command::Backspace),
        NamedKey::Delete => return Some(Command::Delete),
        NamedKey::ArrowLeft if mac_command => Motion::LineStart,
        NamedKey::ArrowRight if mac_command => Motion::LineEnd,
        NamedKey::ArrowUp if mac_command => Motion::DocumentStart,
        NamedKey::ArrowDown if mac_command => Motion::DocumentEnd,
        NamedKey::ArrowLeft => Motion::Left,
        NamedKey::ArrowRight => Motion::Right,
        NamedKey::ArrowUp => Motion::Up,
        NamedKey::ArrowDown => Motion::Down,
        NamedKey::Home if jump => Motion::DocumentStart,
        NamedKey::End if jump => Motion::DocumentEnd,
        NamedKey::Home => Motion::LineStart,
        NamedKey::End => Motion::LineEnd,
        NamedKey::PageUp => Motion::PageUp(page_lines),
        NamedKey::PageDown => Motion::PageDown(page_lines),
    };
    Some(Command::Move {
        motion,
        extend: modifiers.shift,
    })
}
