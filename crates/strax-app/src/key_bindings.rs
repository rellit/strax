//! Own shortcuts from the `[keys]` table of settings.toml (GOAL.md, M31;
//! docs/DESIGN.md, "Eigene Tastenkürzel"): `"Ctrl+Alt+P" = "print"`. An
//! own shortcut comes before the built-in one with the same keys; the
//! command `none` switches a built-in shortcut off. The commands are the
//! buttons of the ribbon and the entries of the menu, by a name that does
//! not change with their labels, and a few keys that have no button.

use std::fmt;
use std::sync::{Arc, RwLock};

use strax_core::{Command, KeyEntry, Problem, Severity};

use crate::keymap::{Action, KeyPress, Modifiers, NamedKey};
use crate::locale::key_label;
use crate::ribbon::{Shortcut, UiAction};

/// The command that switches a shortcut off.
const NONE: &str = "none";

/// The commands of the ribbon and the menu, by name.
const UI_COMMANDS: &[(&str, UiAction)] = &[
    ("new", UiAction::New),
    ("open", UiAction::Open),
    ("open_recent", UiAction::OpenRecent),
    ("open_session", UiAction::OpenSession),
    ("open_folder", UiAction::OpenFolder),
    ("open_from_server", UiAction::OpenFromServer),
    ("quick_open", UiAction::QuickOpen),
    ("save", UiAction::Save),
    ("save_as", UiAction::SaveAs),
    ("save_with_encoding", UiAction::SaveWithEncoding),
    ("reopen_with_encoding", UiAction::ReopenWithEncoding),
    ("save_all", UiAction::SaveAll),
    ("save_session", UiAction::SaveSession),
    ("read_only", UiAction::ReadOnly),
    ("follow_file", UiAction::Follow),
    ("print", UiAction::Print),
    ("export_pdf", UiAction::ExportPdf),
    ("split_view", UiAction::SplitView),
    ("new_window", UiAction::NewWindow),
    ("settings", UiAction::Settings),
    ("check_for_updates", UiAction::Updates),
    ("about", UiAction::About),
    ("exit", UiAction::Exit),
    ("paste", UiAction::Paste),
    ("cut", UiAction::Cut),
    ("copy", UiAction::Copy),
    ("undo", UiAction::Undo),
    ("redo", UiAction::Redo),
    ("next_occurrence", UiAction::NextOccurrence),
    ("all_occurrences", UiAction::AllOccurrences),
    ("find", UiAction::Find),
    ("replace", UiAction::Replace),
    ("go_to_line", UiAction::GoToLine),
    ("find_in_files", UiAction::FindInFiles),
    ("bookmarks", UiAction::Bookmarks),
    ("duplicate_lines", UiAction::DuplicateLines),
    ("delete_lines", UiAction::DeleteLines),
    ("insert_date_time", UiAction::InsertDateTime),
    ("insert_numbers", UiAction::InsertNumbers),
    ("file_tree", UiAction::FileTree),
    ("terminal", UiAction::Terminal),
    ("show_whitespace", UiAction::Whitespace),
    ("show_line_endings", UiAction::LineEndingMarks),
    ("word_wrap", UiAction::WordWrap),
    ("zoom_in", UiAction::ZoomIn),
    ("zoom_out", UiAction::ZoomOut),
    ("zoom_reset", UiAction::ZoomReset),
    ("compare_with_file", UiAction::CompareWithFile),
    ("compare_with_tab", UiAction::CompareWithActiveTab),
    ("compare_with_saved", UiAction::CompareWithSaved),
    ("compare_with_commit", UiAction::CompareWithCommit),
    ("compare_with_clipboard", UiAction::CompareWithClipboard),
    ("encoding", UiAction::EncodingMenu),
    ("line_ending", UiAction::LineEndingMenu),
    ("indent_with_spaces", UiAction::IndentSpaces),
    ("indent_with_tabs", UiAction::IndentTabs),
    ("indent_width", UiAction::IndentWidth),
    ("language", UiAction::LanguageMenu),
    ("comment_lines", UiAction::ToggleLineComment),
    ("comment_block", UiAction::ToggleBlockComment),
    ("fold_all", UiAction::FoldAll),
    ("unfold_all", UiAction::UnfoldAll),
    ("function_list", UiAction::FunctionList),
    ("document_map", UiAction::DocumentMap),
    ("sort_lines", UiAction::SortLines),
    ("change_case", UiAction::ChangeCase),
    ("remove_duplicate_lines", UiAction::RemoveDuplicateLines),
    ("trim_trailing_whitespace", UiAction::TrimTrailingWhitespace),
    ("remove_empty_lines", UiAction::RemoveEmptyLines),
    ("base64", UiAction::Base64),
    ("url_encoding", UiAction::UrlEncoding),
    ("format_json", UiAction::FormatJson),
    ("checksum", UiAction::Checksum),
    ("hex_editor", UiAction::Hex),
    ("record_macro", UiAction::RecordMacro),
    ("play_macro", UiAction::PlayMacro),
    ("toggle_ribbon", UiAction::ToggleRibbon),
];

/// Commands that only keys have, by name.
fn key_commands() -> [(&'static str, Action); 20] {
    [
        ("close_tab", Action::CloseTab),
        ("reopen_closed_tab", Action::ReopenClosedTab),
        ("next_tab", Action::SwitchTabInBar { backward: false }),
        ("previous_tab", Action::SwitchTabInBar { backward: true }),
        ("select_all", Action::Edit(Command::SelectAll)),
        ("skip_occurrence", Action::Edit(Command::SkipOccurrence)),
        ("add_cursor_above", Action::Edit(Command::AddCursorAbove)),
        ("add_cursor_below", Action::Edit(Command::AddCursorBelow)),
        ("undo_cursor", Action::Edit(Command::UndoCursor)),
        ("find_next", Action::FindNext),
        ("find_previous", Action::FindPrevious),
        ("toggle_bookmark", Action::Edit(Command::ToggleBookmark)),
        ("next_bookmark", Action::Edit(Command::NextBookmark)),
        ("previous_bookmark", Action::Edit(Command::PreviousBookmark)),
        ("complete_word", Action::Complete),
        (
            "next_difference",
            Action::NextDifference { backward: false },
        ),
        (
            "previous_difference",
            Action::NextDifference { backward: true },
        ),
        ("toggle_fold", Action::Edit(Command::ToggleFold)),
        ("focus_left", Action::FocusSide { right: false }),
        ("focus_right", Action::FocusSide { right: true }),
    ]
}

/// Every command name, `none` included.
pub fn command_names() -> Vec<&'static str> {
    UI_COMMANDS
        .iter()
        .map(|(name, _)| *name)
        .chain(key_commands().into_iter().map(|(name, _)| name))
        .chain([NONE])
        .collect()
}

/// What the command `name` does: `Some(None)` for `none`.
fn command(name: &str) -> Option<Option<Action>> {
    if name == NONE {
        return Some(None);
    }
    if let Some((_, action)) = UI_COMMANDS.iter().find(|(known, _)| *known == name) {
        return Some(Some(Action::Ui(*action)));
    }
    key_commands()
        .into_iter()
        .find(|(known, _)| *known == name)
        .map(|(_, action)| Some(action))
}

/// The key of a chord without modifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChordKey {
    /// A letter, digit or sign, lower case: the Latin letter of the key
    /// on any layout, as [`KeyPress::latin`].
    Char(char),
    Named(NamedKey),
}

/// Keys pressed together, such as Ctrl+Alt+P.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyChord {
    pub modifiers: Modifiers,
    pub key: ChordKey,
}

/// Why keys as written cannot be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChordError {
    /// Only modifiers, or nothing.
    NoKey,
    /// Not Ctrl, Shift, Alt or Cmd.
    Modifier(String),
    /// Not a key this table knows.
    Key(String),
    /// A letter, digit, sign or Space without Ctrl, Alt or Cmd, which types.
    TypesText,
}

impl fmt::Display for ChordError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ChordError::NoKey => write!(formatter, "a key is missing after the modifiers"),
            ChordError::Modifier(name) => write!(
                formatter,
                "'{name}' is not a modifier; use Ctrl, Shift, Alt or Cmd"
            ),
            ChordError::Key(name) => write!(
                formatter,
                "'{name}' is not a key; use a letter, digit or sign, F1 to F12 or a key name such as PageDown"
            ),
            ChordError::TypesText => {
                write!(formatter, "without Ctrl, Alt or Cmd this key types text")
            }
        }
    }
}

impl KeyChord {
    /// Reads keys as written in settings.toml: modifiers and a key joined
    /// with `+`, in any order and case (`Shift+Ctrl+p`).
    pub fn parse(text: &str) -> Result<Self, ChordError> {
        let text = text.trim();
        // "Ctrl++" and "+": the key is the plus sign.
        let (modifier_text, key_text) = if text == "+" {
            ("", "+")
        } else if let Some(modifiers) = text.strip_suffix("++") {
            (modifiers, "+")
        } else {
            text.rsplit_once('+').unwrap_or(("", text))
        };
        let mut modifiers = Modifiers::default();
        if !modifier_text.is_empty() {
            for name in modifier_text.split('+') {
                match name.trim().to_ascii_lowercase().as_str() {
                    "ctrl" | "control" => modifiers.control = true,
                    "shift" => modifiers.shift = true,
                    "alt" | "option" | "opt" => modifiers.alt = true,
                    "cmd" | "command" | "super" | "win" | "windows" | "meta" => {
                        modifiers.logo = true;
                    }
                    _ => return Err(ChordError::Modifier(name.trim().to_string())),
                }
            }
        }
        let key = key_text.trim();
        if key.is_empty() {
            return Err(ChordError::NoKey);
        }
        let key = parse_key(key).ok_or_else(|| ChordError::Key(key.to_string()))?;
        let types = matches!(key, ChordKey::Char(_) | ChordKey::Named(NamedKey::Space));
        if types && !modifiers.control && !modifiers.alt && !modifiers.logo {
            return Err(ChordError::TypesText);
        }
        Ok(Self { modifiers, key })
    }

    /// The keys of a built-in shortcut of the menus on macOS (`macos`) or
    /// the other systems; `None` for two-key shortcuts such as Ctrl+K
    /// Ctrl+0.
    pub fn of_shortcut(shortcut: &Shortcut, macos: bool) -> Option<Self> {
        if shortcut.after.is_some() {
            return None;
        }
        Some(Self {
            modifiers: Modifiers {
                shift: shortcut.shift,
                control: shortcut.command && !macos,
                alt: shortcut.alt,
                logo: shortcut.command && macos,
            },
            key: parse_key(shortcut.key)?,
        })
    }

    /// The keys of a key press.
    fn of_press(press: &KeyPress<'_>) -> Option<Self> {
        let key = match press.named {
            Some(named) => ChordKey::Named(named),
            None => ChordKey::Char(lower(press.latin?)),
        };
        Some(Self {
            modifiers: press.modifiers,
            key,
        })
    }

    /// The keys as this system writes shortcuts: `Ctrl+Alt+P`, on macOS
    /// `⌥⌘P`.
    pub fn label(&self) -> String {
        self.label_for(cfg!(target_os = "macos"))
    }

    /// The keys in the form of macOS (`macos`) or of the other systems.
    pub fn label_for(&self, macos: bool) -> String {
        let key = match self.key {
            ChordKey::Char(char) => char.to_uppercase().collect(),
            ChordKey::Named(named) => key_label(key_name(named)).to_string(),
        };
        let modifiers = self.modifiers;
        if macos {
            let signs = [
                (modifiers.control, '⌃'),
                (modifiers.alt, '⌥'),
                (modifiers.shift, '⇧'),
                (modifiers.logo, '⌘'),
            ];
            let mut label: String = signs
                .iter()
                .filter(|(held, _)| *held)
                .map(|(_, sign)| sign)
                .collect();
            label.push_str(&key);
            return label;
        }
        let logo = if cfg!(target_os = "windows") {
            "Win"
        } else {
            "Super"
        };
        let names = [
            (modifiers.control, key_label("Ctrl")),
            (modifiers.shift, key_label("Shift")),
            (modifiers.alt, key_label("Alt")),
            (modifiers.logo, logo),
        ];
        let mut parts: Vec<&str> = names
            .iter()
            .filter(|(held, _)| *held)
            .map(|(_, name)| *name)
            .collect();
        parts.push(&key);
        parts.join("+")
    }
}

/// The key of a name: one character, or the name of a key that types
/// nothing.
fn parse_key(name: &str) -> Option<ChordKey> {
    let mut chars = name.chars();
    if let (Some(char), None) = (chars.next(), chars.next()) {
        return Some(ChordKey::Char(lower(char)));
    }
    let named = match name.to_ascii_lowercase().as_str() {
        "enter" | "return" => NamedKey::Enter,
        "tab" => NamedKey::Tab,
        "space" => NamedKey::Space,
        "backspace" => NamedKey::Backspace,
        "delete" | "del" => NamedKey::Delete,
        "insert" | "ins" => NamedKey::Insert,
        "escape" | "esc" => NamedKey::Escape,
        "home" => NamedKey::Home,
        "end" => NamedKey::End,
        "pageup" | "pgup" => NamedKey::PageUp,
        "pagedown" | "pgdn" => NamedKey::PageDown,
        "left" | "arrowleft" => NamedKey::ArrowLeft,
        "right" | "arrowright" => NamedKey::ArrowRight,
        "up" | "arrowup" => NamedKey::ArrowUp,
        "down" | "arrowdown" => NamedKey::ArrowDown,
        "f1" => NamedKey::F1,
        "f2" => NamedKey::F2,
        "f3" => NamedKey::F3,
        "f4" => NamedKey::F4,
        "f5" => NamedKey::F5,
        "f6" => NamedKey::F6,
        "f7" => NamedKey::F7,
        "f8" => NamedKey::F8,
        "f9" => NamedKey::F9,
        "f10" => NamedKey::F10,
        "f11" => NamedKey::F11,
        "f12" => NamedKey::F12,
        _ => return None,
    };
    Some(ChordKey::Named(named))
}

/// The name of a key as labels show it.
fn key_name(key: NamedKey) -> &'static str {
    match key {
        NamedKey::Enter => "Enter",
        NamedKey::Tab => "Tab",
        NamedKey::Space => "Space",
        NamedKey::Backspace => "Backspace",
        NamedKey::Delete => "Delete",
        NamedKey::Insert => "Insert",
        NamedKey::Escape => "Escape",
        NamedKey::Home => "Home",
        NamedKey::End => "End",
        NamedKey::PageUp => "PageUp",
        NamedKey::PageDown => "PageDown",
        NamedKey::ArrowLeft => "Left",
        NamedKey::ArrowRight => "Right",
        NamedKey::ArrowUp => "Up",
        NamedKey::ArrowDown => "Down",
        NamedKey::F1 => "F1",
        NamedKey::F2 => "F2",
        NamedKey::F3 => "F3",
        NamedKey::F4 => "F4",
        NamedKey::F5 => "F5",
        NamedKey::F6 => "F6",
        NamedKey::F7 => "F7",
        NamedKey::F8 => "F8",
        NamedKey::F9 => "F9",
        NamedKey::F10 => "F10",
        NamedKey::F11 => "F11",
        NamedKey::F12 => "F12",
    }
}

fn lower(char: char) -> char {
    char.to_lowercase().next().unwrap_or(char)
}

/// One own shortcut.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Binding {
    chord: KeyChord,
    /// `None` switches the keys off.
    action: Option<Action>,
    line: usize,
}

/// The own shortcuts of the settings.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyBindings {
    bound: Vec<Binding>,
}

impl KeyBindings {
    /// The shortcuts of the `[keys]` table; lines that cannot be read are
    /// left out and reported with their line.
    pub fn new(entries: &[KeyEntry]) -> (Self, Vec<Problem>) {
        let mut bound: Vec<Binding> = Vec::new();
        let mut problems = Vec::new();
        let mut warn = |line: usize, message: String| {
            problems.push(Problem {
                line,
                message,
                severity: Severity::Warning,
            });
        };
        for entry in entries {
            let chord = match KeyChord::parse(&entry.keys) {
                Ok(chord) => chord,
                Err(error) => {
                    warn(entry.line, format!("keys '{}': {error}", entry.keys));
                    continue;
                }
            };
            let Some(action) = command(entry.command.trim()) else {
                warn(entry.line, unknown_command(&entry.command));
                continue;
            };
            if let Some(index) = bound.iter().position(|binding| binding.chord == chord) {
                let earlier = bound.remove(index);
                warn(
                    entry.line,
                    format!(
                        "'{}' are the keys of line {} too; this line applies",
                        entry.keys, earlier.line
                    ),
                );
            }
            bound.push(Binding {
                chord,
                action,
                line: entry.line,
            });
        }
        (Self { bound }, problems)
    }

    /// Whether there are no own shortcuts.
    pub fn is_empty(&self) -> bool {
        self.bound.is_empty()
    }

    /// What the own shortcuts say about a key press: `None` if they do not
    /// have its keys, `Some(None)` if they switch them off.
    pub fn action(&self, press: &KeyPress<'_>) -> Option<Option<Action>> {
        let chord = KeyChord::of_press(press)?;
        self.bound
            .iter()
            .find(|binding| binding.chord == chord)
            .map(|binding| binding.action.clone())
    }

    /// The shortcut to show for `action` in the menus, in the form of
    /// macOS (`macos`) or the other systems: the own one, else the
    /// built-in `default` unless its keys were given to another command.
    pub fn label_for(
        &self,
        action: UiAction,
        default: Option<Shortcut>,
        macos: bool,
    ) -> Option<String> {
        let own = Some(Action::Ui(action));
        if let Some(binding) = self.bound.iter().find(|binding| binding.action == own) {
            return Some(binding.chord.label_for(macos));
        }
        let default = default?;
        let taken = KeyChord::of_shortcut(&default, macos)
            .is_some_and(|chord| self.bound.iter().any(|binding| binding.chord == chord));
        (!taken).then(|| default.label_for(macos))
    }

    /// The command name of a button or menu entry.
    pub fn name_of(action: UiAction) -> Option<&'static str> {
        UI_COMMANDS
            .iter()
            .find(|(_, known)| *known == action)
            .map(|(name, _)| *name)
    }
}

/// The message for an unknown command, with the nearest name if one is
/// close.
fn unknown_command(name: &str) -> String {
    let nearest = command_names()
        .into_iter()
        .map(|known| (edit_distance(name, known), known))
        .min()
        .filter(|(distance, _)| *distance <= 3);
    match nearest {
        Some((_, known)) => format!("unknown command '{name}', perhaps '{known}'"),
        None => {
            format!("unknown command '{name}' (the template of settings.toml lists the commands)")
        }
    }
}

/// How many characters to insert, delete or replace to turn `a` into `b`.
fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    for (row, a_char) in a.chars().enumerate() {
        let mut current = vec![row + 1];
        for (column, b_char) in b.iter().enumerate() {
            let replace = previous[column] + usize::from(a_char != *b_char);
            let delete = previous[column + 1] + 1;
            let insert = current[column] + 1;
            current.push(replace.min(delete).min(insert));
        }
        previous = current;
    }
    previous[b.len()]
}

/// The own shortcuts in effect: every key handler of the application
/// reads them through [`bound`], so they are kept here rather than handed
/// to each widget.
static CURRENT: RwLock<Option<Arc<KeyBindings>>> = RwLock::new(None);

/// Puts `bindings` into effect, as read from the settings.
pub fn install(bindings: KeyBindings) {
    let bindings = (!bindings.is_empty()).then(|| Arc::new(bindings));
    if let Ok(mut current) = CURRENT.write() {
        *current = bindings;
    }
}

fn current() -> Option<Arc<KeyBindings>> {
    CURRENT.read().ok()?.clone()
}

/// What the own shortcuts in effect say about a key press; see
/// [`KeyBindings::action`].
pub fn bound(press: &KeyPress<'_>) -> Option<Option<Action>> {
    current()?.action(press)
}

/// The shortcut to show for `action` in the menus with the own shortcuts
/// in effect; see [`KeyBindings::label_for`].
pub fn shortcut_label(action: UiAction, default: Option<Shortcut>) -> Option<String> {
    let macos = cfg!(target_os = "macos");
    match current() {
        Some(bindings) => bindings.label_for(action, default, macos),
        None => default.map(|shortcut| shortcut.label_for(macos)),
    }
}
