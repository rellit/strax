//! Themes: colours, fonts and cursor as data. Three themes of Strax's own
//! are built in (values from docs/DESIGN.md, section „Farben“), and popular
//! free themes come ported ([`ported`]); theme files in TOML extend one of
//! them and change only what they name.

mod color_key;
mod contrast;
mod file;
mod ported;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::config::{Problem, Reader, Severity, Table};

pub use color_key::ColorKey;
pub use contrast::{ContrastGoal, ContrastIssue, ContrastRule};
pub use file::{
    ThemeEditError, ThemeFile, new_theme_file, set_theme_color, set_theme_name, theme_file_stem,
};
pub use ported::PortedTheme;

/// An sRGB colour with alpha.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    /// An opaque colour from `0xRRGGBB`.
    pub const fn rgb(hex: u32) -> Self {
        Self {
            r: (hex >> 16) as u8,
            g: (hex >> 8) as u8,
            b: hex as u8,
            a: 0xFF,
        }
    }

    /// Reads `#RRGGBB` or `#RRGGBBAA`.
    pub fn parse(text: &str) -> Option<Self> {
        let hex = text.strip_prefix('#')?;
        if !matches!(hex.len(), 6 | 8) || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        let byte = |index: usize| u8::from_str_radix(&hex[index..index + 2], 16).ok();
        Some(Self {
            r: byte(0)?,
            g: byte(2)?,
            b: byte(4)?,
            a: if hex.len() == 8 { byte(6)? } else { 0xFF },
        })
    }

    /// Relative luminance after WCAG 2.x (alpha is ignored).
    pub fn relative_luminance(self) -> f64 {
        let channel = |value: u8| {
            let value = f64::from(value) / 255.0;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(self.r) + 0.7152 * channel(self.g) + 0.0722 * channel(self.b)
    }

    /// Contrast ratio after WCAG 2.x, from 1 to 21.
    pub fn contrast(self, other: Color) -> f64 {
        let (a, b) = (self.relative_luminance(), other.relative_luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// `amount` (0 to 1) of `to` over this colour, opaque.
    pub fn mix(self, to: Color, amount: f32) -> Color {
        let channel = |from: u8, to: u8| {
            let value = f32::from(from) + (f32::from(to) - f32::from(from)) * amount;
            // The value lies between two bytes, so it fits into one.
            value.round().clamp(0.0, 255.0) as u8
        };
        Color {
            r: channel(self.r, to.r),
            g: channel(self.g, to.g),
            b: channel(self.b, to.b),
            a: 0xFF,
        }
    }
}

/// `#RRGGBB`, or `#RRGGBBAA` when the colour is not opaque, as theme files
/// write it.
impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02X}{:02X}{:02X}", self.r, self.g, self.b)?;
        if self.a != 0xFF {
            write!(f, "{:02X}", self.a)?;
        }
        Ok(())
    }
}

/// A drop shadow (Suchleiste, Aufklappmenüs).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shadow {
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub color: Color,
}

impl Shadow {
    /// Reads `"x y blur #color"` (as in DESIGN.md) or `"none"`.
    fn parse(text: &str) -> Option<Option<Self>> {
        if text.trim() == "none" {
            return Some(None);
        }
        let mut parts = text.split_whitespace();
        let mut number = || parts.next()?.parse::<f32>().ok();
        let (x, y, blur) = (number()?, number()?, number()?);
        let color = Color::parse(parts.next()?)?;
        if parts.next().is_some() {
            return None;
        }
        Some(Some(Self { x, y, blur, color }))
    }
}

/// Colours of the window around the editor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiColors {
    pub chrome: Color,
    pub ribbon: Color,
    pub border: Color,
    pub text: Color,
    pub text_muted: Color,
    pub tab_active: Color,
    pub tab_hover: Color,
    pub shadow: Option<Shadow>,
    pub accent: Color,
    pub accent_on: Color,
    pub accent_soft: Color,
    pub accent_strong: Color,
}

/// Colours of the text area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EditorColors {
    pub background: Color,
    pub foreground: Color,
    pub current_line: Color,
    pub line_number: Color,
    pub cursor: Color,
    pub selection: Color,
    /// Selection while the editor does not have the focus.
    pub selection_inactive: Color,
    pub find_match: Color,
    pub whitespace: Color,
    pub bracket_match: Color,
    pub control_char: Color,
}

/// Colours of the comparison view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiffColors {
    pub added_line: Color,
    pub removed_line: Color,
    pub changed_line: Color,
    pub added_char: Color,
    pub removed_char: Color,
    pub changed_char: Color,
    /// Marks beside the line numbers and letters in the file tree for
    /// lines and files changed since the last commit (Git).
    pub added_mark: Color,
    pub removed_mark: Color,
    pub changed_mark: Color,
}

/// How one syntax category is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyntaxStyle {
    pub color: Color,
    pub bold: bool,
    pub italic: bool,
}

impl SyntaxStyle {
    const fn plain(color: Color) -> Self {
        Self {
            color,
            bold: false,
            italic: false,
        }
    }
}

/// Fonts of a theme. `None` families mean the bundled editor font and the
/// system's interface font.
#[derive(Debug, Clone, PartialEq)]
pub struct ThemeFonts {
    pub editor_family: Option<String>,
    pub editor_fallbacks: Vec<String>,
    /// Editor text size at 100 % zoom, in logical pixels.
    pub editor_size: f32,
    pub line_height: f32,
    pub ligatures: bool,
    pub ui_family: Option<String>,
    pub ui_size: f32,
}

/// How the text cursor is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorShape {
    /// A thin vertical line before the character.
    Bar,
    /// A box over the character.
    Block,
    /// A line under the character.
    Underline,
}

/// The text cursor of a theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CursorStyle {
    pub shape: CursorShape,
    pub blink: bool,
}

/// A complete theme.
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub name: String,
    pub ui: UiColors,
    pub editor: EditorColors,
    pub diff: DiffColors,
    /// Per category (`keyword`, `string` …); see [`Theme::syntax_style`].
    pub syntax: BTreeMap<String, SyntaxStyle>,
    pub font: ThemeFonts,
    pub cursor: CursorStyle,
}

/// The values one built-in theme differs in.
struct Palette {
    name: &'static str,
    ui: UiColors,
    editor: EditorColors,
    diff: DiffColors,
    /// keyword, string, comment, function, type, number/constant, tag,
    /// attribute.
    syntax: [u32; 8],
}

const LIGHT: Palette = Palette {
    name: "light",
    ui: UiColors {
        chrome: Color::rgb(0xF2F3F7),
        ribbon: Color::rgb(0xFFFFFF),
        border: Color::rgb(0xE1E4EB),
        text: Color::rgb(0x1B1E27),
        text_muted: Color::rgb(0x5B6170),
        tab_active: Color::rgb(0xFFFFFF),
        tab_hover: Color::rgb(0xE7E9F0),
        shadow: Some(Shadow {
            x: 0.0,
            y: 12.0,
            blur: 32.0,
            color: Color {
                r: 0x14,
                g: 0x18,
                b: 0x28,
                a: 0x20,
            },
        }),
        accent: Color::rgb(0x0063FC),
        accent_on: Color::rgb(0xFFFFFF),
        accent_soft: Color::rgb(0xE3EDFF),
        accent_strong: Color::rgb(0x0049BF),
    },
    editor: EditorColors {
        background: Color::rgb(0xFFFFFF),
        foreground: Color::rgb(0x1B1E27),
        current_line: Color::rgb(0xF2F6FD),
        line_number: Color::rgb(0x656B7A),
        cursor: Color::rgb(0x0063FC),
        selection: Color::rgb(0xD6E6FF),
        selection_inactive: Color::rgb(0xD6E6FF),
        find_match: Color::rgb(0xFFE27A),
        whitespace: Color::rgb(0x8A90A0),
        bracket_match: Color::rgb(0xE1E4EB),
        control_char: Color::rgb(0xB4540A),
    },
    diff: DiffColors {
        added_line: Color::rgb(0xE3F6EA),
        removed_line: Color::rgb(0xFDE7E7),
        changed_line: Color::rgb(0xFFF3D6),
        added_char: Color::rgb(0xB8E8C8),
        removed_char: Color::rgb(0xF7C1C1),
        changed_char: Color::rgb(0xFFE08A),
        added_mark: Color::rgb(0x2B9A55),
        removed_mark: Color::rgb(0xD1353F),
        changed_mark: Color::rgb(0xB07800),
    },
    syntax: [
        0x8E2FB8, 0x0F7B4A, 0x656B7A, 0x2B54C9, 0x0B6C82, 0xB4540A, 0xB4261A, 0x2B54C9,
    ],
};

const DARK: Palette = Palette {
    name: "dark",
    ui: UiColors {
        chrome: Color::rgb(0x1C1F28),
        ribbon: Color::rgb(0x21242F),
        border: Color::rgb(0x2E3240),
        text: Color::rgb(0xE6E8EE),
        text_muted: Color::rgb(0xA2A8B6),
        tab_active: Color::rgb(0x2A2E3B),
        tab_hover: Color::rgb(0x252935),
        shadow: None,
        accent: Color::rgb(0x4DA3FF),
        accent_on: Color::rgb(0x07172C),
        accent_soft: Color::rgb(0x173A66),
        accent_strong: Color::rgb(0xBEDBFF),
    },
    editor: EditorColors {
        background: Color::rgb(0x15171E),
        foreground: Color::rgb(0xE6E8EE),
        current_line: Color::rgb(0x1E2230),
        line_number: Color::rgb(0x868DA0),
        cursor: Color::rgb(0x4DA3FF),
        selection: Color::rgb(0x1C3F75),
        selection_inactive: Color::rgb(0x1C3F75),
        find_match: Color::rgb(0x6B5A12),
        whitespace: Color::rgb(0x6A7182),
        bracket_match: Color::rgb(0x2E3240),
        control_char: Color::rgb(0xF5A962),
    },
    diff: DiffColors {
        added_line: Color::rgb(0x1B3527),
        removed_line: Color::rgb(0x3D1F22),
        changed_line: Color::rgb(0x3A3015),
        added_char: Color::rgb(0x2A5A3C),
        removed_char: Color::rgb(0x6A2C30),
        changed_char: Color::rgb(0x5E4C14),
        added_mark: Color::rgb(0x4CB874),
        removed_mark: Color::rgb(0xE5545C),
        changed_mark: Color::rgb(0xD9A633),
    },
    syntax: [
        0xD19BFF, 0x7FD6A2, 0x8D94A5, 0x8FB3FF, 0x6FD3E8, 0xF5A962, 0xFF8A7A, 0x8FB3FF,
    ],
};

const HIGH_CONTRAST: Palette = Palette {
    name: "high-contrast",
    ui: UiColors {
        chrome: Color::rgb(0x000000),
        ribbon: Color::rgb(0x0A0A0A),
        border: Color::rgb(0x7A7A7A),
        text: Color::rgb(0xFFFFFF),
        text_muted: Color::rgb(0xE0E0E0),
        tab_active: Color::rgb(0x1A1A1A),
        tab_hover: Color::rgb(0x262626),
        shadow: None,
        accent: Color::rgb(0xFFD23F),
        accent_on: Color::rgb(0x000000),
        accent_soft: Color::rgb(0x332A00),
        accent_strong: Color::rgb(0xFFE680),
    },
    editor: EditorColors {
        background: Color::rgb(0x000000),
        foreground: Color::rgb(0xFFFFFF),
        current_line: Color::rgb(0x1A1A1A),
        line_number: Color::rgb(0xC8C8C8),
        cursor: Color::rgb(0xFFD23F),
        selection: Color::rgb(0x00264D),
        selection_inactive: Color::rgb(0x00264D),
        find_match: Color::rgb(0x5C4A00),
        whitespace: Color::rgb(0xA0A0A0),
        bracket_match: Color::rgb(0x333333),
        control_char: Color::rgb(0xFFC266),
    },
    diff: DiffColors {
        added_line: Color::rgb(0x00331A),
        removed_line: Color::rgb(0x400000),
        changed_line: Color::rgb(0x332B00),
        added_char: Color::rgb(0x005A27),
        removed_char: Color::rgb(0x6B0000),
        changed_char: Color::rgb(0x5C4D00),
        added_mark: Color::rgb(0x3FDB7A),
        removed_mark: Color::rgb(0xFF6B6B),
        changed_mark: Color::rgb(0xFFD23F),
    },
    syntax: [
        0xFF9EFF, 0x7CFF9B, 0xC8C8C8, 0x8FD0FF, 0x7FF5FF, 0xFFC266, 0xFF9C8A, 0x8FD0FF,
    ],
};

impl Palette {
    fn theme(&self) -> Theme {
        let [
            keyword,
            string,
            comment,
            function,
            kind,
            number,
            tag,
            attribute,
        ] = self.syntax;
        // `variable` and `punctuation` are left out: they fall back to the
        // text colour, so a theme file that changes it changes them too.
        let mut syntax = BTreeMap::new();
        for (name, style) in [
            ("keyword", SyntaxStyle::plain(Color::rgb(keyword))),
            ("string", SyntaxStyle::plain(Color::rgb(string))),
            (
                "comment",
                SyntaxStyle {
                    italic: true,
                    ..SyntaxStyle::plain(Color::rgb(comment))
                },
            ),
            ("function", SyntaxStyle::plain(Color::rgb(function))),
            ("type", SyntaxStyle::plain(Color::rgb(kind))),
            ("number", SyntaxStyle::plain(Color::rgb(number))),
            ("constant", SyntaxStyle::plain(Color::rgb(number))),
            ("tag", SyntaxStyle::plain(Color::rgb(tag))),
            ("attribute", SyntaxStyle::plain(Color::rgb(attribute))),
        ] {
            syntax.insert(name.to_string(), style);
        }
        Theme {
            name: self.name.to_string(),
            ui: self.ui,
            editor: self.editor,
            diff: self.diff,
            syntax,
            font: ThemeFonts {
                editor_family: None,
                editor_fallbacks: Vec::new(),
                editor_size: 15.5,
                line_height: 29.0,
                ligatures: false,
                ui_family: None,
                ui_size: 14.5,
            },
            cursor: CursorStyle {
                shape: CursorShape::Bar,
                blink: true,
            },
        }
    }
}

const UI_KEYS: &[&str] = &[
    "chrome",
    "ribbon",
    "border",
    "text",
    "text_muted",
    "tab_active",
    "tab_hover",
    "shadow",
    "accent",
    "accent_on",
    "accent_soft",
    "accent_strong",
];
const EDITOR_KEYS: &[&str] = &[
    "background",
    "foreground",
    "current_line",
    "line_number",
    "cursor",
    "selection",
    "selection_inactive",
    "find_match",
    "whitespace",
    "bracket_match",
    "control_char",
];
const DIFF_KEYS: &[&str] = &[
    "added_line",
    "removed_line",
    "changed_line",
    "added_char",
    "removed_char",
    "changed_char",
    "added_mark",
    "removed_mark",
    "changed_mark",
];
const FONT_KEYS: &[&str] = &[
    "editor_family",
    "editor_fallbacks",
    "editor_size",
    "line_height",
    "ligatures",
    "ui_family",
    "ui_size",
];

/// The built-in dark theme, which settings use unless they name another.
impl Default for Theme {
    fn default() -> Self {
        DARK.theme()
    }
}

impl Theme {
    /// Names of Strax's own themes.
    pub const BUILTIN: [&str; 3] = ["light", "dark", "high-contrast"];

    /// Popular free themes that come with Strax, ported from their
    /// published palettes. [`Theme::builtin`] knows them too.
    pub const PORTED: [PortedTheme; 14] = ported::LIST;

    /// Syntax categories every theme colours; tree-sitter capture names map
    /// to them (`function.method` → `function`).
    pub const SYNTAX_CATEGORIES: [&str; 9] = [
        "keyword",
        "string",
        "comment",
        "function",
        "type",
        "number",
        "constant",
        "tag",
        "attribute",
    ];

    /// A theme that comes with Strax, its own or a ported one, by name.
    pub fn builtin(name: &str) -> Option<Theme> {
        [LIGHT, DARK, HIGH_CONTRAST]
            .iter()
            .find(|palette| palette.name == name)
            .map(Palette::theme)
            .or_else(|| ported::palette(name).as_ref().map(Palette::theme))
    }

    /// The style for a syntax category or tree-sitter capture name: the
    /// exact name, else the name without its last `.part`, else the text
    /// colour.
    pub fn syntax_style(&self, name: &str) -> SyntaxStyle {
        let mut name = name;
        loop {
            if let Some(style) = self.syntax.get(name) {
                return *style;
            }
            match name.rsplit_once('.') {
                Some((parent, _)) => name = parent,
                None => return SyntaxStyle::plain(self.editor.foreground),
            }
        }
    }

    /// Reads a theme file. It starts from the theme named by `extends`
    /// (default `dark`), which `resolve` provides (built-in or another
    /// file), and changes only the values it names. A syntax error is
    /// returned as an error; bad values are warnings and keep the base.
    pub fn parse(
        text: &str,
        resolve: &dyn Fn(&str) -> Option<Theme>,
    ) -> Result<(Theme, Vec<Problem>), Problem> {
        Self::parse_with(text, None, &|name| {
            resolve(name).ok_or_else(|| format!("unknown theme '{name}'"))
        })
    }

    /// Loads the theme `name`: `<themes_dir>/<name>.toml` if it exists,
    /// else the built-in theme of that name. Files may extend other files;
    /// a file named like a built-in theme extends the built-in one. If the
    /// theme cannot be used at all, the result is the built-in dark theme
    /// and the problems say why.
    pub fn load(name: &str, themes_dir: Option<&Path>) -> LoadedTheme {
        let loader = Loader {
            dir: themes_dir,
            chain: RefCell::new(Vec::new()),
            files: RefCell::new(Vec::new()),
            problems: RefCell::new(Vec::new()),
        };
        let theme = match loader.resolve(name) {
            Ok(theme) => theme,
            Err(failure) => {
                if !failure.reported {
                    let path = loader.path_of(name);
                    loader.report(
                        &path,
                        Problem {
                            line: 0,
                            message: format!("{}; using 'dark'", failure.reason),
                            severity: Severity::Error,
                        },
                    );
                }
                DARK.theme()
            }
        };
        LoadedTheme {
            theme,
            files: loader.files.into_inner(),
            problems: loader.problems.into_inner(),
        }
    }

    /// [`Theme::parse`] with a name for files without `name` and a resolver
    /// that says why a base cannot be used.
    fn parse_with(
        text: &str,
        default_name: Option<&str>,
        resolve: &dyn Fn(&str) -> Result<Theme, String>,
    ) -> Result<(Theme, Vec<Problem>), Problem> {
        let (mut reader, document) = Reader::parse(text)?;
        let mut table = reader.table(&document);
        table.warn_unknown(&[
            "extends", "name", "ui", "editor", "diff", "syntax", "font", "cursor",
        ]);
        let base_name = table.string("extends").unwrap_or_else(|| "dark".into());
        let mut theme = match resolve(&base_name) {
            Ok(theme) => theme,
            Err(reason) => {
                table.warn_value("extends", format!("{reason}; using 'dark'"));
                DARK.theme()
            }
        };
        match table.string("name") {
            Some(name) => theme.name = name,
            None => {
                if let Some(name) = default_name {
                    theme.name = name.to_string();
                }
            }
        }
        if let Some(mut ui) = table.table("ui") {
            theme.ui.read(&mut ui);
        }
        if let Some(mut editor) = table.table("editor") {
            theme.editor.read(&mut editor);
        }
        if let Some(mut diff) = table.table("diff") {
            theme.diff.read(&mut diff);
        }
        if let Some(mut syntax) = table.table("syntax") {
            theme.read_syntax(&mut syntax);
        }
        if let Some(mut font) = table.table("font") {
            theme.font.read(&mut font);
        }
        if let Some(mut cursor) = table.table("cursor") {
            theme.cursor.read(&mut cursor);
        }
        // Unknown keys are reported before bad values; the file's order reads
        // better.
        let mut problems = reader.problems;
        problems.sort_by_key(|problem| problem.line);
        Ok((theme, problems))
    }
}

/// A theme loaded with [`Theme::load`].
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedTheme {
    pub theme: Theme,
    /// The theme files it was read from, the named one first; watching them
    /// is enough to reload the theme when one changes.
    pub files: Vec<PathBuf>,
    pub problems: Vec<ThemeProblem>,
}

/// A problem in a theme file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeProblem {
    pub path: PathBuf,
    /// Line 0 means the file as a whole (missing, unreadable).
    pub problem: Problem,
}

impl fmt::Display for ThemeProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.problem.line == 0 {
            write!(f, "{}: {}", self.path.display(), self.problem.message)
        } else {
            write!(f, "{}: {}", self.path.display(), self.problem)
        }
    }
}

/// Why a theme could not be used; `reported` when a problem for it was
/// already recorded.
struct Failure {
    reason: String,
    reported: bool,
}

/// Resolves theme names along an `extends` chain. The cells are needed
/// because [`Theme::parse_with`] takes a plain `Fn` resolver that calls back
/// into the loader for the next file.
struct Loader<'d> {
    dir: Option<&'d Path>,
    /// Names of the files being read, outermost first.
    chain: RefCell<Vec<String>>,
    files: RefCell<Vec<PathBuf>>,
    problems: RefCell<Vec<ThemeProblem>>,
}

impl Loader<'_> {
    fn path_of(&self, name: &str) -> PathBuf {
        let file = format!("{name}.toml");
        self.dir
            .map_or_else(|| PathBuf::from(&file), |dir| dir.join(&file))
    }

    fn report(&self, path: &Path, problem: Problem) {
        self.problems.borrow_mut().push(ThemeProblem {
            path: path.to_path_buf(),
            problem,
        });
    }

    fn resolve(&self, name: &str) -> Result<Theme, Failure> {
        if self.chain.borrow().iter().any(|outer| outer == name) {
            // A file named like a built-in theme extends the built-in one.
            if let Some(theme) = Theme::builtin(name) {
                return Ok(theme);
            }
            let mut circle = self.chain.borrow().clone();
            circle.push(name.to_string());
            return Err(Failure {
                reason: format!(
                    "themes extend each other in a circle ({})",
                    circle.join(" -> ")
                ),
                reported: false,
            });
        }
        let path = self.path_of(name);
        if self.dir.is_none() || !path.is_file() {
            return Theme::builtin(name).ok_or_else(|| Failure {
                reason: format!("unknown theme '{name}'"),
                reported: false,
            });
        }
        self.read_file(name, &path)
    }

    fn read_file(&self, name: &str, path: &Path) -> Result<Theme, Failure> {
        self.files.borrow_mut().push(path.to_path_buf());
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) => {
                self.report(
                    path,
                    Problem {
                        line: 0,
                        message: format!("cannot be read: {error}"),
                        severity: Severity::Error,
                    },
                );
                return Err(Failure {
                    reason: format!("theme '{name}' cannot be read"),
                    reported: true,
                });
            }
        };
        self.chain.borrow_mut().push(name.to_string());
        let result = Theme::parse_with(&text, Some(name), &|base| {
            self.resolve(base).map_err(|failure| failure.reason)
        });
        self.chain.borrow_mut().pop();
        match result {
            Ok((theme, problems)) => {
                for problem in problems {
                    self.report(path, problem);
                }
                Ok(theme)
            }
            Err(problem) => {
                self.report(path, problem);
                Err(Failure {
                    reason: format!("theme '{name}' has errors"),
                    reported: true,
                })
            }
        }
    }
}

/// Reads `key` as a colour into `target`; a bad value warns and keeps it.
fn read_color(table: &mut Table<'_, '_>, key: &str, target: &mut Color) {
    let Some(text) = table.string(key) else {
        return;
    };
    match Color::parse(&text) {
        Some(color) => *target = color,
        None => {
            let name = table.name_of(key);
            table.warn_value(
                key,
                format!("'{name}' must be a colour like \"#RRGGBB\", found \"{text}\""),
            );
        }
    }
}

impl UiColors {
    /// The colour of `key` in `[ui]`; `None` for `shadow` and unknown keys.
    fn color_mut(&mut self, key: &str) -> Option<&mut Color> {
        Some(match key {
            "chrome" => &mut self.chrome,
            "ribbon" => &mut self.ribbon,
            "border" => &mut self.border,
            "text" => &mut self.text,
            "text_muted" => &mut self.text_muted,
            "tab_active" => &mut self.tab_active,
            "tab_hover" => &mut self.tab_hover,
            "accent" => &mut self.accent,
            "accent_on" => &mut self.accent_on,
            "accent_soft" => &mut self.accent_soft,
            "accent_strong" => &mut self.accent_strong,
            _ => return None,
        })
    }

    fn read(&mut self, table: &mut Table<'_, '_>) {
        table.warn_unknown(UI_KEYS);
        for key in UI_KEYS {
            if let Some(target) = self.color_mut(key) {
                read_color(table, key, target);
            }
        }
        if let Some(text) = table.string("shadow") {
            match Shadow::parse(&text) {
                Some(shadow) => self.shadow = shadow,
                None => table.warn_value(
                    "shadow",
                    format!(
                        "'ui.shadow' must be \"x y blur #color\" or \"none\", found \"{text}\""
                    ),
                ),
            }
        }
    }
}

impl EditorColors {
    /// The colour of `key` in `[editor]`.
    fn color_mut(&mut self, key: &str) -> Option<&mut Color> {
        Some(match key {
            "background" => &mut self.background,
            "foreground" => &mut self.foreground,
            "current_line" => &mut self.current_line,
            "line_number" => &mut self.line_number,
            "cursor" => &mut self.cursor,
            "selection" => &mut self.selection,
            "selection_inactive" => &mut self.selection_inactive,
            "find_match" => &mut self.find_match,
            "whitespace" => &mut self.whitespace,
            "bracket_match" => &mut self.bracket_match,
            "control_char" => &mut self.control_char,
            _ => return None,
        })
    }

    fn read(&mut self, table: &mut Table<'_, '_>) {
        table.warn_unknown(EDITOR_KEYS);
        for key in EDITOR_KEYS {
            if let Some(target) = self.color_mut(key) {
                read_color(table, key, target);
            }
        }
    }
}

impl DiffColors {
    /// The colour of `key` in `[diff]`.
    fn color_mut(&mut self, key: &str) -> Option<&mut Color> {
        Some(match key {
            "added_line" => &mut self.added_line,
            "removed_line" => &mut self.removed_line,
            "changed_line" => &mut self.changed_line,
            "added_char" => &mut self.added_char,
            "removed_char" => &mut self.removed_char,
            "changed_char" => &mut self.changed_char,
            "added_mark" => &mut self.added_mark,
            "removed_mark" => &mut self.removed_mark,
            "changed_mark" => &mut self.changed_mark,
            _ => return None,
        })
    }

    fn read(&mut self, table: &mut Table<'_, '_>) {
        table.warn_unknown(DIFF_KEYS);
        for key in DIFF_KEYS {
            if let Some(target) = self.color_mut(key) {
                read_color(table, key, target);
            }
        }
    }
}

impl Theme {
    /// `[syntax]`: each key is a category or capture name with a colour or
    /// a table `{ color, bold, italic }`. Unknown names are allowed
    /// (captures) and start from the style they would fall back to.
    fn read_syntax(&mut self, table: &mut Table<'_, '_>) {
        for (key, _) in table.keys() {
            let mut style = self.syntax_style(&key);
            if table.has_table(&key) {
                let Some(mut entry) = table.table(&key) else {
                    continue;
                };
                entry.warn_unknown(&["color", "bold", "italic"]);
                read_color(&mut entry, "color", &mut style.color);
                if let Some(bold) = entry.bool("bold") {
                    style.bold = bold;
                }
                if let Some(italic) = entry.bool("italic") {
                    style.italic = italic;
                }
            } else {
                read_color(table, &key, &mut style.color);
            }
            self.syntax.insert(key, style);
        }
    }
}

impl ThemeFonts {
    fn read(&mut self, table: &mut Table<'_, '_>) {
        table.warn_unknown(FONT_KEYS);
        if let Some(family) = table.string("editor_family") {
            self.editor_family = Some(family).filter(|family| !family.is_empty());
        }
        if let Some(fallbacks) = table.strings("editor_fallbacks") {
            self.editor_fallbacks = fallbacks;
        }
        if let Some(size) = table.number("editor_size", 6.0..=96.0) {
            self.editor_size = size as f32;
        }
        if let Some(height) = table.number("line_height", 6.0..=200.0) {
            self.line_height = height as f32;
        }
        if let Some(ligatures) = table.bool("ligatures") {
            self.ligatures = ligatures;
        }
        if let Some(family) = table.string("ui_family") {
            self.ui_family = Some(family).filter(|family| !family.is_empty());
        }
        if let Some(size) = table.number("ui_size", 6.0..=48.0) {
            self.ui_size = size as f32;
        }
    }
}

impl CursorStyle {
    fn read(&mut self, table: &mut Table<'_, '_>) {
        table.warn_unknown(&["shape", "blink"]);
        if let Some(shape) = table.choice(
            "shape",
            &[
                ("bar", CursorShape::Bar),
                ("block", CursorShape::Block),
                ("underline", CursorShape::Underline),
            ],
        ) {
            self.shape = shape;
        }
        if let Some(blink) = table.bool("blink") {
            self.blink = blink;
        }
    }
}
