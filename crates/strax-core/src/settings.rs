//! The settings file (`settings.toml` in the configuration folder).
//!
//! Every key is optional. A bad value is reported with its line and replaced
//! by the default; a file that is not valid TOML yields all defaults.

use std::collections::HashMap;

use crate::config::{Problem, Reader, Table};
use crate::language::Language;
use crate::line_ending::LineEnding;

/// Which renderer to use (`renderer`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RendererChoice {
    /// Software on Linux and in remote sessions, otherwise the GPU with a
    /// software fallback.
    #[default]
    Auto,
    Gpu,
    Software,
}

/// The language of the interface (`interface_language`, GOAL.md, M33).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InterfaceLanguageChoice {
    /// The language of the system, English where Strax has no
    /// translation.
    #[default]
    System,
    English,
    German,
}

/// Where the tabs are (`tab_position`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TabPosition {
    #[default]
    Top,
    Left,
    Right,
}

/// Which whitespace is drawn as symbols (`show_invisibles`). Control and
/// invisible Unicode characters are always shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Invisibles {
    None,
    /// Only inside a selection, like VS Code.
    #[default]
    Selection,
    /// Only whitespace at the end of a line.
    Trailing,
    All,
}

/// Line ending of new files (`default_eol`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DefaultEol {
    /// CRLF on Windows, LF elsewhere.
    #[default]
    Auto,
    Lf,
    CrLf,
    Cr,
}

impl DefaultEol {
    /// The line ending this choice means on the running system.
    pub fn line_ending(self) -> LineEnding {
        match self {
            DefaultEol::Auto => LineEnding::native(),
            DefaultEol::Lf => LineEnding::Lf,
            DefaultEol::CrLf => LineEnding::CrLf,
            DefaultEol::Cr => LineEnding::Cr,
        }
    }
}

/// Whether to draw sparingly for VMs and remote desktops (`remote_mode`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RemoteMode {
    /// On when a remote session or an emulated GPU is detected.
    #[default]
    Auto,
    On,
    Off,
}

/// Per-language overrides (`[language.rust]`); `None` keeps the global value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LanguageSettings {
    pub auto_close: Option<bool>,
    pub auto_close_tags: Option<bool>,
    pub tab_width: Option<usize>,
    pub insert_spaces: Option<bool>,
}

/// The values that apply to one language after the overrides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectiveSettings {
    pub auto_close: bool,
    pub auto_close_tags: bool,
    pub tab_width: usize,
    pub insert_spaces: bool,
}

/// All settings.
/// One line of the `[keys]` table: `"Ctrl+Alt+P" = "print"`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyEntry {
    /// The keys as written, such as `Ctrl+Alt+P`.
    pub keys: String,
    /// The name of the command, or `none`.
    pub command: String,
    /// The line in the file, counted from 1, for problems.
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub renderer: RendererChoice,
    pub interface_language: InterfaceLanguageChoice,
    /// Theme name: a built-in one (`dark`, `light`, `high-contrast`) or a file
    /// in the `themes` folder without `.toml`.
    pub theme: String,
    /// Replaces `theme` while the system shows light windows; see
    /// [`Settings::theme_for`].
    pub theme_light: Option<String>,
    /// Replaces `theme` while the system shows dark windows.
    pub theme_dark: Option<String>,
    pub tab_position: TabPosition,
    pub show_invisibles: Invisibles,
    /// Draw `LF`, `CRLF` or `CR` at the end of every line, whatever
    /// `show_invisibles` says (View › Show › Line endings).
    pub show_line_endings: bool,
    /// Wrap long lines at the width of the window (View › Show › Wrap
    /// lines, GOAL.md, M27).
    pub word_wrap: bool,
    /// Show the document map at the right edge of the text (Language ›
    /// Overview › Document map, GOAL.md, M30).
    pub document_map: bool,
    pub auto_close: bool,
    pub auto_close_tags: bool,
    /// Offer words of the document while typing (GOAL.md, M26).
    pub word_completion: bool,
    pub default_eol: DefaultEol,
    /// Width of a tab and of one indentation level in columns.
    pub tab_width: usize,
    /// Indent with spaces (true) or tabs, for files without indentation.
    pub insert_spaces: bool,
    /// Use the indentation found in a file instead of the two above.
    pub detect_indentation: bool,
    /// Editor font family; `None` uses the theme's (bundled JetBrains Mono).
    pub font_family: Option<String>,
    /// Editor font size in pixels at 100 % zoom; `None` uses the theme's.
    pub font_size: Option<f32>,
    /// Zoom step in percent.
    pub zoom_step: u16,
    pub remote_mode: RemoteMode,
    /// Reopen the tabs of the last session.
    pub restore_session: bool,
    /// A second start hands its files to the running instance.
    pub single_instance: bool,
    /// Look for a new release once a day, after the first frame.
    pub check_for_updates: bool,
    /// The program the terminal starts; `None` for the system's shell.
    pub terminal_shell: Option<String>,
    pub languages: HashMap<Language, LanguageSettings>,
    /// Own shortcuts from the `[keys]` table, in the order of the file
    /// (GOAL.md, M31). The application reads the keys and the command.
    pub keys: Vec<KeyEntry>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            renderer: RendererChoice::Auto,
            interface_language: InterfaceLanguageChoice::System,
            theme: "dark".into(),
            theme_light: None,
            theme_dark: None,
            tab_position: TabPosition::Top,
            show_invisibles: Invisibles::Selection,
            show_line_endings: false,
            word_wrap: false,
            document_map: false,
            auto_close: true,
            auto_close_tags: true,
            word_completion: true,
            default_eol: DefaultEol::Auto,
            tab_width: 4,
            insert_spaces: true,
            detect_indentation: true,
            font_family: None,
            font_size: None,
            zoom_step: 10,
            remote_mode: RemoteMode::Auto,
            restore_session: true,
            single_instance: true,
            check_for_updates: true,
            terminal_shell: None,
            languages: HashMap::new(),
            keys: Vec::new(),
        }
    }
}

const KEYS: &[&str] = &[
    "renderer",
    "interface_language",
    "theme",
    "theme_light",
    "theme_dark",
    "tab_position",
    "show_invisibles",
    "show_line_endings",
    "word_wrap",
    "document_map",
    "auto_close",
    "auto_close_tags",
    "word_completion",
    "default_eol",
    "tab_width",
    "insert_spaces",
    "detect_indentation",
    "font_family",
    "font_size",
    "zoom_step",
    "remote_mode",
    "restore_session",
    "single_instance",
    "check_for_updates",
    "terminal_shell",
    "language",
    "keys",
];

const LANGUAGE_KEYS: &[&str] = &[
    "auto_close",
    "auto_close_tags",
    "tab_width",
    "insert_spaces",
];

/// The file Strax writes when the user opens the settings for the first
/// time: every setting with its default, commented out.
pub const SETTINGS_TEMPLATE: &str = r#"# Strax settings. Remove the '#' in front of a line to change a value.
# Changes apply as soon as the file is saved.

# Renderer: "auto" (software on Linux and in remote sessions, else GPU),
# "gpu" or "software". Takes effect at the next start.
# renderer = "auto"

# Language of the interface: "system", "en" (English) or "de" (German).
# interface_language = "system"

# Theme: "dark", "light", "high-contrast" or the name of a file in the
# themes folder (without .toml). theme_light and theme_dark replace it
# while the system shows light or dark windows.
# theme = "dark"
# theme_light = "light"
# theme_dark = "dark"

# Tabs: "top", "left" or "right".
# tab_position = "top"

# Whitespace symbols: "none", "selection", "trailing" or "all".
# show_invisibles = "selection"

# Show LF, CRLF or CR at the end of every line.
# show_line_endings = false

# Wrap long lines at the width of the window, at spaces.
# word_wrap = false

# Show the whole file small at the right edge of the text.
# document_map = false

# Close brackets, quotes and tags automatically.
# auto_close = true
# auto_close_tags = true

# Offer words of the text after three letters (Ctrl+Space at any time).
# word_completion = true

# Line ending of new files: "auto" (CRLF on Windows, else LF), "lf",
# "crlf" or "cr". Existing files keep theirs.
# default_eol = "auto"

# Indentation for new files; detect_indentation uses what a file has.
# tab_width = 4
# insert_spaces = true
# detect_indentation = true

# Editor font. Empty means the theme's font (JetBrains Mono).
# font_family = "JetBrains Mono"
# font_size = 15.5

# Zoom step in percent (Ctrl+Plus, Ctrl+Minus).
# zoom_step = 10

# Remote mode (no animations, no cursor blinking): "auto", "on", "off".
# remote_mode = "auto"

# Reopen the tabs of the last session; hand files to a running Strax.
# restore_session = true
# single_instance = true

# Look for a new release of Strax once a day (on GitHub, after the window
# is shown) and offer it in the header. Nothing is sent but the request.
# check_for_updates = true

# The program the terminal (Ctrl+J) starts, as a path or a name on the PATH.
# Empty: $SHELL on Linux and macOS, Windows PowerShell on Windows.
# terminal_shell = ""

# Per-language overrides, by language id (rust, python, markdown, ...):
# [language.markdown]
# auto_close = false
# tab_width = 2

# Own shortcuts: the keys in quotes, then a command, or "none" to switch a
# built-in shortcut off. Own shortcuts come before the built-in ones.
# Keys: Ctrl, Shift, Alt (Option on macOS), Cmd (Windows or Super key on
# Windows and Linux), joined with '+', then a letter, digit or sign, F1 to
# F12, Enter, Tab, Space, Backspace, Delete, Insert, Escape, Home, End,
# PageUp, PageDown, Left, Right, Up or Down. A letter, digit or sign needs
# Ctrl, Alt or Cmd; it types otherwise.
# [keys]
# "Ctrl+Alt+P" = "print"
# "F5" = "insert_date_time"
# "Ctrl+R" = "none"
#
# Commands: new, open, open_recent, open_session, open_folder,
# open_from_server, quick_open, save, save_as, save_with_encoding,
# reopen_with_encoding, save_all, save_session, read_only, follow_file,
# print, export_pdf, split_view, new_window, settings, check_for_updates,
# about, exit, close_tab, reopen_closed_tab, next_tab, previous_tab, paste,
# cut, copy, undo, redo, select_all, next_occurrence, skip_occurrence,
# all_occurrences, add_cursor_above, add_cursor_below, undo_cursor, find,
# find_next, find_previous, replace, go_to_line, find_in_files, bookmarks,
# toggle_bookmark, next_bookmark, previous_bookmark, duplicate_lines,
# delete_lines, insert_date_time, insert_numbers, complete_word, file_tree,
# terminal, show_whitespace, show_line_endings, word_wrap, zoom_in,
# zoom_out, zoom_reset, compare_with_file, compare_with_tab,
# compare_with_saved, compare_with_commit, compare_with_clipboard,
# next_difference, previous_difference, encoding, line_ending,
# indent_with_spaces, indent_with_tabs, indent_width, language,
# comment_lines, comment_block, toggle_fold, fold_all, unfold_all,
# function_list, document_map, sort_lines, change_case,
# remove_duplicate_lines, trim_trailing_whitespace, remove_empty_lines,
# base64, url_encoding, format_json, checksum, hex_editor, record_macro,
# play_macro, focus_left, focus_right, toggle_ribbon.
"#;

impl Settings {
    /// The theme to show: `theme_light` or `theme_dark` when set and the
    /// system's appearance is known (`Some(true)` for dark), else `theme`.
    pub fn theme_for(&self, system_dark: Option<bool>) -> &str {
        let chosen = match system_dark {
            Some(true) => self.theme_dark.as_deref(),
            Some(false) => self.theme_light.as_deref(),
            None => None,
        };
        chosen.unwrap_or(&self.theme)
    }

    /// Reads a settings file. Problems come with their line; whatever could
    /// not be read keeps its default.
    pub fn parse(text: &str) -> (Self, Vec<Problem>) {
        let mut settings = Settings::default();
        let (mut reader, document) = match Reader::parse(text) {
            Ok(parsed) => parsed,
            Err(problem) => return (settings, vec![problem]),
        };
        let mut table = reader.table(&document);
        settings.read(&mut table);
        (settings, reader.problems)
    }

    fn read(&mut self, table: &mut Table<'_, '_>) {
        table.warn_unknown(KEYS);
        if let Some(value) = table.choice(
            "renderer",
            &[
                ("auto", RendererChoice::Auto),
                ("gpu", RendererChoice::Gpu),
                ("software", RendererChoice::Software),
            ],
        ) {
            self.renderer = value;
        }
        if let Some(value) = table.choice(
            "interface_language",
            &[
                ("system", InterfaceLanguageChoice::System),
                ("en", InterfaceLanguageChoice::English),
                ("de", InterfaceLanguageChoice::German),
            ],
        ) {
            self.interface_language = value;
        }
        if let Some(value) = table.string("theme").filter(|name| !name.is_empty()) {
            self.theme = value;
        }
        self.theme_light = table.string("theme_light").filter(|name| !name.is_empty());
        self.theme_dark = table.string("theme_dark").filter(|name| !name.is_empty());
        if let Some(value) = table.choice(
            "tab_position",
            &[
                ("top", TabPosition::Top),
                ("left", TabPosition::Left),
                ("right", TabPosition::Right),
            ],
        ) {
            self.tab_position = value;
        }
        if let Some(value) = table.choice(
            "show_invisibles",
            &[
                ("none", Invisibles::None),
                ("selection", Invisibles::Selection),
                ("trailing", Invisibles::Trailing),
                ("all", Invisibles::All),
            ],
        ) {
            self.show_invisibles = value;
        }
        read_bool(table, "show_line_endings", &mut self.show_line_endings);
        read_bool(table, "word_wrap", &mut self.word_wrap);
        read_bool(table, "document_map", &mut self.document_map);
        read_bool(table, "auto_close", &mut self.auto_close);
        read_bool(table, "auto_close_tags", &mut self.auto_close_tags);
        read_bool(table, "word_completion", &mut self.word_completion);
        if let Some(value) = table.choice(
            "default_eol",
            &[
                ("auto", DefaultEol::Auto),
                ("lf", DefaultEol::Lf),
                ("crlf", DefaultEol::CrLf),
                ("cr", DefaultEol::Cr),
            ],
        ) {
            self.default_eol = value;
        }
        if let Some(value) = table.integer("tab_width", 1..=16) {
            self.tab_width = value as usize;
        }
        read_bool(table, "insert_spaces", &mut self.insert_spaces);
        read_bool(table, "detect_indentation", &mut self.detect_indentation);
        self.font_family = table.string("font_family").filter(|name| !name.is_empty());
        self.font_size = table
            .number("font_size", 6.0..=72.0)
            .map(|size| size as f32);
        if let Some(value) = table.integer("zoom_step", 1..=100) {
            self.zoom_step = value as u16;
        }
        if let Some(value) = table.choice(
            "remote_mode",
            &[
                ("auto", RemoteMode::Auto),
                ("on", RemoteMode::On),
                ("off", RemoteMode::Off),
            ],
        ) {
            self.remote_mode = value;
        }
        read_bool(table, "restore_session", &mut self.restore_session);
        read_bool(table, "single_instance", &mut self.single_instance);
        read_bool(table, "check_for_updates", &mut self.check_for_updates);
        self.terminal_shell = table
            .string("terminal_shell")
            .filter(|shell| !shell.trim().is_empty());
        if let Some(mut languages) = table.table("language") {
            self.read_languages(&mut languages);
        }
        if let Some(mut keys) = table.table("keys") {
            self.read_keys(&mut keys);
        }
    }

    fn read_keys(&mut self, table: &mut Table<'_, '_>) {
        for (keys, at) in table.keys() {
            if let Some(command) = table.string(&keys) {
                let line = table.line(at);
                self.keys.push(KeyEntry {
                    keys,
                    command,
                    line,
                });
            }
        }
        // TOML tables need not keep the order of the file.
        self.keys.sort_by_key(|entry| entry.line);
    }

    fn read_languages(&mut self, languages: &mut Table<'_, '_>) {
        for (id, _) in languages.keys() {
            let Some(mut table) = languages.table(&id) else {
                continue;
            };
            let Some(language) = Language::from_id(&id) else {
                table.warn(format!("unknown language '{id}' is ignored"));
                continue;
            };
            table.warn_unknown(LANGUAGE_KEYS);
            let overrides = LanguageSettings {
                auto_close: table.bool("auto_close"),
                auto_close_tags: table.bool("auto_close_tags"),
                tab_width: table
                    .integer("tab_width", 1..=16)
                    .map(|width| width as usize),
                insert_spaces: table.bool("insert_spaces"),
            };
            self.languages.insert(language, overrides);
        }
    }

    /// The settings for one language: its overrides, else the global values.
    pub fn for_language(&self, language: Language) -> EffectiveSettings {
        let overrides = self.languages.get(&language).copied().unwrap_or_default();
        EffectiveSettings {
            auto_close: overrides.auto_close.unwrap_or(self.auto_close),
            auto_close_tags: overrides.auto_close_tags.unwrap_or(self.auto_close_tags),
            tab_width: overrides.tab_width.unwrap_or(self.tab_width),
            insert_spaces: overrides.insert_spaces.unwrap_or(self.insert_spaces),
        }
    }
}

fn read_bool(table: &mut Table<'_, '_>, key: &str, target: &mut bool) {
    if let Some(value) = table.bool(key) {
        *target = value;
    }
}

/// The text of a settings file with one top-level setting changed, for
/// choices made in the interface (tab position, theme, whitespace). `value`
/// is TOML (`"\"left\""`, `true`); `None` comments the setting out. The
/// rest of the file stays as it is, comments and line endings included.
///
/// An existing `key = …` line is replaced. A new line goes below the
/// commented line for the key (as in the template), else after the last
/// top-level line before the first table.
pub fn set_setting(text: &str, key: &str, value: Option<&str>) -> String {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let mut set_at = None;
    let mut commented_at = None;
    let mut last_top_level = None;
    let mut first_table = None;
    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('[') {
            first_table = Some(index);
            break;
        }
        if let Some(comment) = trimmed.strip_prefix('#') {
            if names_key(comment.trim_start(), key) {
                commented_at = Some(index);
            }
        } else if !trimmed.is_empty() {
            last_top_level = Some(index);
            if set_at.is_none() && names_key(trimmed, key) {
                set_at = Some(index);
            }
        }
    }
    match (set_at, value) {
        (Some(index), Some(value)) => lines[index] = format!("{key} = {value}"),
        (Some(index), None) => lines[index] = format!("# {}", lines[index]),
        (None, None) => return text.to_string(),
        (None, Some(value)) => {
            let index = match (commented_at, last_top_level, first_table) {
                (Some(commented), _, _) => commented + 1,
                (None, Some(last), _) => last + 1,
                (None, None, Some(table)) => table,
                (None, None, None) => lines.len(),
            };
            lines.insert(index, format!("{key} = {value}"));
        }
    }
    let mut changed = lines.join(eol);
    changed.push_str(eol);
    changed
}

/// Whether a line (without leading whitespace or `#`) assigns `key`.
fn names_key(line: &str, key: &str) -> bool {
    line.strip_prefix(key)
        .is_some_and(|rest| rest.trim_start().starts_with('='))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Severity;

    #[test]
    fn an_empty_file_means_all_defaults() {
        let (settings, problems) = Settings::parse("");
        assert_eq!(settings, Settings::default());
        assert!(problems.is_empty());
    }

    #[test]
    fn the_template_changes_nothing() {
        let (settings, problems) = Settings::parse(SETTINGS_TEMPLATE);
        assert_eq!(settings, Settings::default());
        assert!(problems.is_empty(), "{problems:?}");
    }

    #[test]
    fn the_template_mentions_every_setting() {
        for key in KEYS
            .iter()
            .filter(|&&key| key != "language" && key != "keys")
        {
            assert!(
                SETTINGS_TEMPLATE.contains(&format!("# {key} = ")),
                "{key} missing in the template"
            );
        }
    }

    #[test]
    fn own_keys_are_read_with_their_lines_in_file_order() {
        let text =
            "theme = \"x\"\n[keys]\n\"Ctrl+Alt+P\" = \"print\"\n\"F5\" = \"insert_date_time\"\n";
        let (settings, problems) = Settings::parse(text);
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(
            settings.keys,
            vec![
                KeyEntry {
                    keys: "Ctrl+Alt+P".into(),
                    command: "print".into(),
                    line: 3,
                },
                KeyEntry {
                    keys: "F5".into(),
                    command: "insert_date_time".into(),
                    line: 4,
                },
            ]
        );
    }

    #[test]
    fn an_own_key_without_a_command_name_is_skipped_with_a_warning() {
        let (settings, problems) = Settings::parse("[keys]\n\"F5\" = 5\n");
        assert!(settings.keys.is_empty());
        assert_eq!(problems.len(), 1);
        assert_eq!(problems[0].line, 2);
    }

    #[test]
    fn values_are_read() {
        let text = "theme = \"light\"\ntab_position = \"left\"\nshow_invisibles = \"all\"\n\
                    tab_width = 2\ninsert_spaces = false\nfont_size = 14\nzoom_step = 25\n\
                    default_eol = \"crlf\"\nrenderer = \"gpu\"\n";
        let (settings, problems) = Settings::parse(text);
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(settings.theme, "light");
        assert_eq!(settings.tab_position, TabPosition::Left);
        assert_eq!(settings.show_invisibles, Invisibles::All);
        assert_eq!(settings.tab_width, 2);
        assert!(!settings.insert_spaces);
        assert_eq!(settings.font_size, Some(14.0));
        assert_eq!(settings.zoom_step, 25);
        assert_eq!(settings.default_eol.line_ending(), LineEnding::CrLf);
        assert_eq!(settings.renderer, RendererChoice::Gpu);
    }

    #[test]
    fn the_interface_follows_the_system_unless_a_language_is_named() {
        assert_eq!(
            Settings::default().interface_language,
            InterfaceLanguageChoice::System
        );
        let (settings, problems) = Settings::parse("interface_language = \"de\"\n");
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(settings.interface_language, InterfaceLanguageChoice::German);
    }

    #[test]
    fn update_checks_are_on_unless_switched_off() {
        assert!(Settings::default().check_for_updates);
        let (settings, problems) = Settings::parse("check_for_updates = false\n");
        assert!(problems.is_empty(), "{problems:?}");
        assert!(!settings.check_for_updates);
    }

    #[test]
    fn the_terminal_shell_is_the_systems_unless_named() {
        assert_eq!(Settings::default().terminal_shell, None);
        let (settings, problems) = Settings::parse("terminal_shell = \"fish\"\n");
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(settings.terminal_shell.as_deref(), Some("fish"));
        let (settings, _) = Settings::parse("terminal_shell = \" \"\n");
        assert_eq!(settings.terminal_shell, None);
    }

    #[test]
    fn a_syntax_error_gives_defaults_and_its_line() {
        let (settings, problems) = Settings::parse("theme = \"light\"\n\ntab_width = = 3\n");
        assert_eq!(settings, Settings::default());
        assert_eq!(problems.len(), 1);
        assert_eq!(problems[0].line, 3);
        assert_eq!(problems[0].severity, Severity::Error);
    }

    #[test]
    fn a_bad_value_keeps_its_default_and_the_others_apply() {
        let (settings, problems) =
            Settings::parse("theme = \"light\"\ntab_position = \"bottom\"\n");
        assert_eq!(settings.theme, "light");
        assert_eq!(settings.tab_position, TabPosition::Top);
        assert_eq!(problems.len(), 1);
        assert_eq!(problems[0].line, 2);
        assert!(problems[0].message.contains("\"top\""), "{}", problems[0]);
    }

    #[test]
    fn a_value_of_the_wrong_type_is_reported_with_its_line() {
        let (settings, problems) = Settings::parse("\n\nauto_close = \"yes\"\n");
        assert!(settings.auto_close);
        assert_eq!(problems[0].line, 3);
        assert_eq!(problems[0].severity, Severity::Warning);
    }

    #[test]
    fn a_number_out_of_range_is_reported() {
        let (settings, problems) = Settings::parse("tab_width = 0\n");
        assert_eq!(settings.tab_width, 4);
        assert_eq!(problems[0].line, 1);
    }

    #[test]
    fn unknown_keys_give_a_warning_with_line() {
        let (settings, problems) = Settings::parse("theme = \"light\"\nfont_colour = 3\n");
        assert_eq!(settings.theme, "light");
        assert_eq!(problems.len(), 1);
        assert_eq!(problems[0].line, 2);
        assert!(problems[0].message.contains("font_colour"));
    }

    #[test]
    fn language_overrides_apply_only_to_their_language() {
        let text = "auto_close = true\n[language.markdown]\nauto_close = false\ntab_width = 2\n";
        let (settings, problems) = Settings::parse(text);
        assert!(problems.is_empty(), "{problems:?}");
        let markdown = settings.for_language(Language::Markdown);
        assert!(!markdown.auto_close);
        assert_eq!(markdown.tab_width, 2);
        let rust = settings.for_language(Language::Rust);
        assert!(rust.auto_close);
        assert_eq!(rust.tab_width, 4);
    }

    #[test]
    fn an_unknown_language_is_reported() {
        let (_, problems) = Settings::parse("[language.klingon]\nauto_close = false\n");
        assert_eq!(problems.len(), 1);
        assert!(problems[0].message.contains("klingon"));
    }
}
