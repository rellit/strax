//! Which key does what, independent of the window toolkit.
//!
//! The editor widget turns iced key events into [`KeyPress`] and sends the
//! resulting [`Action`] on; it never changes the text itself. This keeps the
//! mapping testable without a window and lets later features (several
//! cursors, auto-closing brackets) work on commands instead of keys.

use strax_core::{Command, Motion};

use crate::key_bindings;
use crate::ribbon::UiAction;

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
    Escape,
    /// The space bar; without Ctrl it types a space.
    Space,
    Insert,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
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
    /// The Latin letter of the key without modifiers, also on other layouts
    /// (for shortcuts).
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
    /// Ctrl+Comma: Menu › Settings, the settings dialog.
    OpenSettings,
    /// Ctrl+Plus (also Ctrl+= and Ctrl+wheel up): larger editor text.
    ZoomIn,
    /// Ctrl+Minus (and Ctrl+wheel down): smaller editor text.
    ZoomOut,
    /// Ctrl+0: editor text at 100 %.
    ZoomReset,
    /// Ctrl+F: the search bar, with the search text selected.
    Find,
    /// Ctrl+H: the search bar with the replace field.
    Replace,
    /// Ctrl+G: the search bar asking for a line number.
    GoToLine,
    /// Ctrl+Space: the words of the text that complete the word at the
    /// cursor.
    Complete,
    /// F3: the next match of the search text.
    FindNext,
    /// Shift+F3: the previous match.
    FindPrevious,
    /// Ctrl+Shift+8: spaces, tabs and line endings shown or as the settings say.
    ToggleInvisibles,
    /// Ctrl+C: the selections, or the lines without one, to the clipboard.
    Copy,
    /// Ctrl+X: as Copy, and removed from the text.
    Cut,
    /// Ctrl+V: the clipboard at every cursor.
    Paste,
    /// Ctrl+P: a file of the folder, or a recent file, by a few letters.
    QuickOpen,
    /// Ctrl+R: the definitions of the file, to jump to one (GOAL.md, M30).
    FunctionList,
    /// Ctrl+B: the file tree of the folder shown or hidden.
    ToggleFileTree,
    /// Ctrl+Shift+F: a search through the files of the folder.
    FindInFiles,
    /// Ctrl+J and Ctrl+` (Cmd+J on macOS): the terminal of the tab shown,
    /// focused or hidden.
    ToggleTerminal,
    /// F7 and Shift+F7: the next or previous difference of a comparison.
    NextDifference { backward: bool },
    /// Alt+Right and Alt+Left in a comparison: the difference at the cursor
    /// is taken over to the right or left side.
    TakeBlock { to_right: bool },
    /// Ctrl+1 and Ctrl+2: the keyboard to the left or right side of the
    /// split view; Ctrl+2 opens it (GOAL.md, M29).
    FocusSide { right: bool },
    /// A button or menu entry, from an own shortcut of the settings
    /// (`key_bindings`).
    Ui(UiAction),
}

/// The action for a key press. `page_lines` is how many lines Page Up and
/// Page Down move.
/// Own shortcuts of the settings come before the built-in ones.
pub fn action(press: &KeyPress<'_>, page_lines: usize) -> Option<Action> {
    if let Some(bound) = key_bindings::bound(press) {
        return bound;
    }
    let modifiers = press.modifiers;
    if let Some(action) = tab_switch(press) {
        return Some(action);
    }
    let shortcut = modifiers.command() && !modifiers.alt;
    if shortcut && let Some(action) = shortcut_action(press.latin, modifiers.shift) {
        return Some(action);
    }
    if let Some(command) = alt_keys(press) {
        return Some(Action::Edit(command));
    }

    match press.named {
        // Ctrl+Space also on macOS, where Cmd+Space opens Spotlight.
        Some(NamedKey::Space) if modifiers.control && !modifiers.alt && !modifiers.shift => {
            return Some(Action::Complete);
        }
        // Space types as text.
        Some(NamedKey::Space) | None => {}
        Some(key) => return named(key, modifiers, page_lines),
    }

    // With Ctrl (Cmd) a key is a shortcut, never text. AltGr reports Ctrl+Alt
    // on Windows and still types.
    if shortcut {
        return None;
    }
    let text: String = press.text?.chars().filter(|c| !c.is_control()).collect();
    (!text.is_empty()).then_some(Action::Edit(Command::InsertText(text)))
}

/// Who a key press in a text field (the search field, say) is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKey {
    /// A shortcut of the application, such as Ctrl+, Ctrl+P or Ctrl+Tab: it
    /// works from a field too.
    Application,
    /// Typing, editing keys and the field's own Ctrl+A, Ctrl+C, Ctrl+X and
    /// Ctrl+V. What the field has no use for (Ctrl+Z, Page Down, Ctrl+K) is
    /// lost; it never edits the text behind the field.
    Field,
    /// A key without a meaning here (Alt alone, Ctrl+F1, Shift+Tab), for
    /// whoever else wants it, such as the key tips of the chrome.
    Other,
}

/// Who a key press in a text field is for; see [`FieldKey`].
pub fn field_key(press: &KeyPress<'_>) -> FieldKey {
    if chord_prefix(press).is_some() {
        return FieldKey::Field;
    }
    match action(press, 1) {
        None => FieldKey::Other,
        Some(Action::Edit(_) | Action::Copy | Action::Cut | Action::Paste) => FieldKey::Field,
        Some(_) => FieldKey::Application,
    }
}

/// The first key of a two-key shortcut (Ctrl+K), as the letter to pass to
/// [`chord_action`] with the next key.
/// Not if an own shortcut has the keys.
pub fn chord_prefix(press: &KeyPress<'_>) -> Option<char> {
    if key_bindings::bound(press).is_some() {
        return None;
    }
    let modifiers = press.modifiers;
    let plain_command = modifiers.command() && !modifiers.alt && !modifiers.shift;
    (plain_command && press.latin.map(|latin| latin.to_ascii_lowercase()) == Some('k'))
        .then_some('k')
}

/// The action of the second key of a two-key shortcut; `None` ends the
/// shortcut without an action.
pub fn chord_action(prefix: char, press: &KeyPress<'_>) -> Option<Action> {
    let modifiers = press.modifiers;
    if !modifiers.command() || modifiers.alt || modifiers.shift {
        return None;
    }
    match (prefix, press.latin?.to_ascii_lowercase()) {
        ('k', 'd') => Some(Action::Edit(Command::SkipOccurrence)),
        // Folding as in VS Code (GOAL.md, M28).
        ('k', 'l') => Some(Action::Edit(Command::ToggleFold)),
        ('k', '0') => Some(Action::Edit(Command::FoldAll)),
        ('k', 'j') => Some(Action::Edit(Command::UnfoldAll)),
        _ => None,
    }
}

/// The application's keys while the terminal has the keyboard; every other
/// key goes to the shell, which needs Ctrl+letter for itself (Ctrl+W
/// deletes a word, Ctrl+P is the previous command). The application keeps:
/// - Ctrl+J and Ctrl+`, which hide the terminal again;
/// - Ctrl+Tab and Ctrl+Page Up/Down, which switch tabs;
/// - Ctrl+Comma and the zoom keys, which mean nothing to a shell;
/// - Ctrl+Shift with a letter, as in the terminals of Linux desktops:
///   Ctrl+Shift+C copies, Ctrl+Shift+V pastes, Ctrl+Shift+T and
///   Ctrl+Shift+N work as in the text. A shell cannot tell Ctrl+Shift+X
///   from Ctrl+X, so it misses nothing.
///
/// On macOS Cmd never reaches the shell; the terminal leaves Cmd keys to
/// the application, which handles them as [`action`] does.
pub fn terminal_action(press: &KeyPress<'_>) -> Option<Action> {
    if let Some(action) = tab_switch(press) {
        return Some(action);
    }
    let modifiers = press.modifiers;
    if cfg!(target_os = "macos") || !modifiers.control || modifiers.alt || modifiers.logo {
        return None;
    }
    let latin = press.latin?.to_ascii_lowercase();
    if modifiers.shift {
        return match latin {
            'c' => Some(Action::Copy),
            'v' => Some(Action::Paste),
            _ => match shortcut_action(Some(latin), true)? {
                Action::Edit(_) => None,
                action => Some(action),
            },
        };
    }
    match shortcut_action(Some(latin), false)? {
        action @ (Action::ToggleTerminal
        | Action::OpenSettings
        | Action::ZoomIn
        | Action::ZoomOut
        | Action::ZoomReset) => Some(action),
        _ => None,
    }
}

/// Keys that only mean something in a comparison, where they come before
/// [`action`]: Alt+Right and Alt+Left take a block over, as in WinMerge.
pub fn compare_action(press: &KeyPress<'_>) -> Option<Action> {
    let modifiers = press.modifiers;
    if !modifiers.alt || modifiers.shift || modifiers.control || modifiers.logo {
        return None;
    }
    match press.named? {
        NamedKey::ArrowRight => Some(Action::TakeBlock { to_right: true }),
        NamedKey::ArrowLeft => Some(Action::TakeBlock { to_right: false }),
        _ => None,
    }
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

/// Ctrl (Cmd) plus a key; `latin` is the key's Latin letter on any layout,
/// without Shift (Ctrl+Shift+8 reports `8`).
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
        ('1', false) => Action::FocusSide { right: false },
        ('2', false) => Action::FocusSide { right: true },
        ('z', true) | ('y', false) => Action::Edit(Command::Redo),
        ('z', false) => Action::Edit(Command::Undo),
        // Plus is Shift+= on US layouts and a key of its own elsewhere.
        ('+' | '=', _) => Action::ZoomIn,
        ('-', false) => Action::ZoomOut,
        ('0', false) => Action::ZoomReset,
        ('f', false) => Action::Find,
        ('f', true) => Action::FindInFiles,
        ('p', false) => Action::QuickOpen,
        ('r', false) => Action::FunctionList,
        ('b', false) => Action::ToggleFileTree,
        ('j', false) => Action::ToggleTerminal,
        // Cmd+` cycles through the windows on macOS.
        ('`', false) if !cfg!(target_os = "macos") => Action::ToggleTerminal,
        ('h', false) => Action::Replace,
        ('g', false) => Action::GoToLine,
        ('8', true) => Action::ToggleInvisibles,
        ('a', false) => Action::Edit(Command::SelectAll),
        ('d', false) => Action::Edit(Command::AddNextOccurrence),
        ('l', true) => Action::Edit(Command::SelectAllOccurrences),
        ('u', false) => Action::Edit(Command::UndoCursor),
        ('c', false) => Action::Copy,
        ('x', false) => Action::Cut,
        ('v', false) => Action::Paste,
        ('k', true) => Action::Edit(Command::DeleteLines),
        ('/', false) => Action::Edit(Command::ToggleLineComment),
        // Shift+Alt+A elsewhere (see `alt_keys`), as in VS Code.
        ('a', true) if cfg!(target_os = "linux") => Action::Edit(Command::ToggleBlockComment),
        _ => return None,
    };
    Some(action)
}

/// Keys with Alt (Option on macOS), as VS Code has them on each system
/// (docs/KONZEPT-LANG.md, "Mehrfachcursor"):
/// - cursors above and below: Ctrl+Alt with an arrow, Cmd+Option on macOS,
///   Shift+Alt on Linux, whose desktops often take Ctrl+Alt+arrow;
/// - copying the lines down: Shift+Alt+Down, on Linux Ctrl+Shift+Alt+Down
///   because Shift+Alt+Down adds a cursor there;
/// - Shift+Alt+I: a cursor at every line end of the selection;
/// - Shift+Alt+A: block comment (Ctrl+Shift+A on Linux, see
///   `shortcut_action`).
fn alt_keys(press: &KeyPress<'_>) -> Option<Command> {
    let modifiers = press.modifiers;
    if !modifiers.alt {
        return None;
    }
    let linux = cfg!(target_os = "linux");
    let vertical = if linux {
        modifiers.shift && !modifiers.control
    } else {
        modifiers.command() && !modifiers.shift
    };
    let copy_lines = modifiers.shift && !modifiers.logo && modifiers.control == linux;
    match press.named {
        Some(NamedKey::ArrowUp) if vertical => return Some(Command::AddCursorAbove),
        Some(NamedKey::ArrowDown) if vertical => return Some(Command::AddCursorBelow),
        Some(NamedKey::ArrowDown) if copy_lines => return Some(Command::DuplicateLines),
        _ => {}
    }
    let shift_alt = modifiers.shift && !modifiers.command();
    match press.latin.map(|latin| latin.to_ascii_lowercase()) {
        Some('i') if shift_alt => Some(Command::CursorsAtLineEnds),
        Some('a') if shift_alt && !linux => Some(Command::ToggleBlockComment),
        _ => None,
    }
}

fn named(key: NamedKey, modifiers: Modifiers, page_lines: usize) -> Option<Action> {
    let mac_command = cfg!(target_os = "macos") && modifiers.logo;
    let jump = modifiers.command();
    let motion = match key {
        NamedKey::Enter => return Some(Action::Edit(Command::Newline)),
        NamedKey::Tab if !modifiers.shift && !jump => return Some(Action::Edit(Command::Tab)),
        NamedKey::Tab => return None,
        NamedKey::Backspace => return Some(Action::Edit(Command::Backspace)),
        NamedKey::Delete => return Some(Action::Edit(Command::Delete)),
        NamedKey::Escape => return Some(Action::Edit(Command::SingleCursor)),
        // `action` types it; other callers have no use for it.
        NamedKey::Space => return None,
        NamedKey::F2 if jump => return Some(Action::Edit(Command::ToggleBookmark)),
        NamedKey::F2 if modifiers.shift => return Some(Action::Edit(Command::PreviousBookmark)),
        NamedKey::F2 => return Some(Action::Edit(Command::NextBookmark)),
        NamedKey::F3 if modifiers.shift => return Some(Action::FindPrevious),
        NamedKey::F3 => return Some(Action::FindNext),
        NamedKey::F7 => {
            return Some(Action::NextDifference {
                backward: modifiers.shift,
            });
        }
        // Free for own shortcuts; Ctrl+F1 is taken by the chrome.
        NamedKey::Insert
        | NamedKey::F1
        | NamedKey::F4
        | NamedKey::F5
        | NamedKey::F6
        | NamedKey::F8
        | NamedKey::F9
        | NamedKey::F10
        | NamedKey::F11
        | NamedKey::F12 => return None,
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
    Some(Action::Edit(Command::Move {
        motion,
        extend: modifiers.shift,
    }))
}
