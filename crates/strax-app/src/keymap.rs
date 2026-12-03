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
    /// A command for the active document.
    Edit(Command),
    /// Ctrl+S.
    Save,
    /// Ctrl+Shift+S.
    SaveAs,
    /// Ctrl+O.
    Open,
    /// Ctrl+Shift+O, until the file menu offers it (M10).
    OpenFolder,
    /// Ctrl+N: a new empty tab.
    NewTab,
    /// Ctrl+Shift+N.
    NewWindow,
    /// Ctrl+W.
    CloseTab,
    /// Ctrl+Shift+T: the most recently closed tab, with its cursor.
    ReopenClosedTab,
    /// Ctrl+Tab and Ctrl+Shift+Tab: most recently used order.
    SwitchTabRecent { backward: bool },
    /// Ctrl+PageDown and Ctrl+PageUp: order of the bar.
    SwitchTabInBar { backward: bool },
    /// Ctrl+Comma: File › Settings opens settings.toml as a tab.
    OpenSettings,
}

/// The action for a key press. `page_lines` is how many lines Page Up and
/// Page Down move.
pub fn action(press: &KeyPress<'_>, page_lines: usize) -> Option<Action> {
    let modifiers = press.modifiers;
    if let Some(action) = tab_switch(press) {
        return Some(action);
    }
    let shortcut = modifiers.command() && !modifiers.alt;
    if shortcut && let Some(action) = shortcut_action(press.latin, modifiers.shift) {
        return Some(action);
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

/// Ctrl+Tab and Ctrl+PageUp/PageDown, with Ctrl also on macOS (as in
/// browsers and VS Code; Cmd+Tab belongs to the system there).
fn tab_switch(press: &KeyPress<'_>) -> Option<Action> {
    let modifiers = press.modifiers;
    if !modifiers.control || modifiers.alt {
        return None;
    }
    match press.named? {
        NamedKey::Tab => Some(Action::SwitchTabRecent {
            backward: modifiers.shift,
        }),
        NamedKey::PageDown if !modifiers.shift => Some(Action::SwitchTabInBar { backward: false }),
        NamedKey::PageUp if !modifiers.shift => Some(Action::SwitchTabInBar { backward: true }),
        _ => None,
    }
}

/// Ctrl (Cmd) plus a key; `latin` is the key's Latin letter on any layout.
fn shortcut_action(latin: Option<char>, shift: bool) -> Option<Action> {
    let action = match (latin?.to_ascii_lowercase(), shift) {
        ('s', false) => Action::Save,
        ('s', true) => Action::SaveAs,
        ('o', false) => Action::Open,
        ('o', true) => Action::OpenFolder,
        ('n', false) => Action::NewTab,
        ('n', true) => Action::NewWindow,
        ('w', false) => Action::CloseTab,
        ('t', true) => Action::ReopenClosedTab,
        (',', false) => Action::OpenSettings,
        ('z', true) | ('y', false) => Action::Edit(Command::Redo),
        ('z', false) => Action::Edit(Command::Undo),
        _ => return None,
    };
    Some(action)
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
