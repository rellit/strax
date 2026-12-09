//! The colours of a theme by their place in a theme file
//! (`editor.background`): what the theme editor of the settings dialog
//! shows and changes (docs/DESIGN.md, "Themes bearbeiten").

use std::fmt;

use super::{Color, SyntaxStyle, Theme};

/// One colour of a theme, named like in a theme file: the table (`ui`,
/// `editor`, `syntax`, `diff`) and the key in it. Keys sort in the order of
/// [`ColorKey::ALL`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ColorKey {
    pub table: &'static str,
    pub key: &'static str,
}

impl ColorKey {
    /// The place in [`ColorKey::ALL`]; keys made elsewhere sort last.
    fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|&key| key == self)
            .unwrap_or(Self::ALL.len())
    }
}

impl Ord for ColorKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.index(), self.table, self.key).cmp(&(other.index(), other.table, other.key))
    }
}

impl PartialOrd for ColorKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

const fn key(table: &'static str, key: &'static str) -> ColorKey {
    ColorKey { table, key }
}

impl ColorKey {
    /// Every colour a theme file can set, in the order of the tables in
    /// docs/DESIGN.md, "Farben". `ui.shadow` is not among them: it is more
    /// than a colour.
    pub const ALL: [ColorKey; 40] = [
        key("ui", "chrome"),
        key("ui", "ribbon"),
        key("ui", "border"),
        key("ui", "text"),
        key("ui", "text_muted"),
        key("ui", "tab_active"),
        key("ui", "tab_hover"),
        key("ui", "accent"),
        key("ui", "accent_on"),
        key("ui", "accent_soft"),
        key("ui", "accent_strong"),
        key("editor", "background"),
        key("editor", "foreground"),
        key("editor", "current_line"),
        key("editor", "line_number"),
        key("editor", "cursor"),
        key("editor", "selection"),
        key("editor", "selection_inactive"),
        key("editor", "find_match"),
        key("editor", "whitespace"),
        key("editor", "bracket_match"),
        key("editor", "control_char"),
        key("syntax", "keyword"),
        key("syntax", "string"),
        key("syntax", "comment"),
        key("syntax", "function"),
        key("syntax", "type"),
        key("syntax", "number"),
        key("syntax", "constant"),
        key("syntax", "tag"),
        key("syntax", "attribute"),
        key("diff", "added_line"),
        key("diff", "removed_line"),
        key("diff", "changed_line"),
        key("diff", "added_char"),
        key("diff", "removed_char"),
        key("diff", "changed_char"),
        key("diff", "added_mark"),
        key("diff", "removed_mark"),
        key("diff", "changed_mark"),
    ];

    /// The key written as in a theme file, `editor.background`.
    pub fn named(path: &str) -> Option<ColorKey> {
        let (table, name) = path.split_once('.')?;
        Self::of(table, name)
    }

    /// The key of `name` in `table`, if it is a colour the editor knows.
    pub(super) fn of(table: &str, name: &str) -> Option<ColorKey> {
        Self::ALL
            .into_iter()
            .find(|key| key.table == table && key.key == name)
    }
}

/// `editor.background`.
impl fmt::Display for ColorKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.table, self.key)
    }
}

impl Theme {
    /// The colour of `key`; a syntax category without a style of its own
    /// gives the colour it falls back to.
    pub fn color(&self, key: ColorKey) -> Color {
        let (mut ui, mut editor, mut diff) = (self.ui, self.editor, self.diff);
        let slot = match key.table {
            "ui" => ui.color_mut(key.key),
            "editor" => editor.color_mut(key.key),
            "diff" => diff.color_mut(key.key),
            _ => None,
        };
        match slot {
            Some(color) => *color,
            None => self.syntax_style(key.key).color,
        }
    }

    /// Changes the colour of `key`. A syntax category keeps its bold and
    /// italic.
    pub fn set_color(&mut self, key: ColorKey, color: Color) {
        let slot = match key.table {
            "ui" => self.ui.color_mut(key.key),
            "editor" => self.editor.color_mut(key.key),
            "diff" => self.diff.color_mut(key.key),
            _ => None,
        };
        match slot {
            Some(target) => *target = color,
            None => {
                let style = SyntaxStyle {
                    color,
                    ..self.syntax_style(key.key)
                };
                self.syntax.insert(key.key.to_string(), style);
            }
        }
    }
}
