//! Theme files as text, for the theme editor of the settings dialog
//! (docs/DESIGN.md, "Themes bearbeiten"): what a file sets itself, a new
//! file, and one colour changed without touching the rest of the file. Like
//! `set_setting` for settings.toml, a change replaces, adds or removes one
//! line; comments, order, line endings and everything the editor does not
//! know stay as they are.

use std::collections::BTreeMap;
use std::fmt;

use super::{Color, ColorKey, Theme};
use crate::config::{Problem, Reader};
use crate::settings::set_setting;

/// What a theme file says itself, without what it extends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeFile {
    /// `name`, the name the settings dialog shows.
    pub name: Option<String>,
    /// `extends`; `dark` when the file names none.
    pub extends: String,
    /// The colours the file sets, in the order of [`ColorKey::ALL`].
    pub colors: BTreeMap<ColorKey, Color>,
}

impl ThemeFile {
    /// Reads the text of a theme file. Values that are not colours are
    /// left out; loading the theme reports them.
    pub fn read(text: &str) -> Result<ThemeFile, Problem> {
        let (mut reader, document) = Reader::parse(text)?;
        let mut table = reader.table(&document);
        let name = table.string("name");
        let extends = table.string("extends").unwrap_or_else(|| "dark".into());
        let mut colors = BTreeMap::new();
        for section in ["ui", "editor", "diff", "syntax"] {
            let Some(mut sub) = table.table(section) else {
                continue;
            };
            for (name, _) in sub.keys() {
                let Some(key) = ColorKey::of(section, &name) else {
                    continue;
                };
                // A syntax category may be a style: `{ color = …, italic = … }`.
                let value = if sub.has_table(&name) {
                    sub.table(&name).and_then(|mut style| style.string("color"))
                } else {
                    sub.string(&name)
                };
                if let Some(color) = value.as_deref().and_then(Color::parse) {
                    colors.insert(key, color);
                }
            }
        }
        Ok(ThemeFile {
            name,
            extends,
            colors,
        })
    }
}

/// Why a colour could not be changed in a theme file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThemeEditError {
    /// The file is not valid TOML.
    Syntax(Problem),
    /// The file is laid out in a way one changed line cannot follow, such
    /// as `editor = { … }` on one line or dotted keys (`editor.cursor = …`).
    Layout,
}

impl fmt::Display for ThemeEditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ThemeEditError::Syntax(problem) => write!(f, "{problem}"),
            ThemeEditError::Layout => f.write_str(
                "the file is laid out in a way that cannot be changed one line at a time",
            ),
        }
    }
}

/// The text of a new theme file called `name` that extends `base` and
/// sets no colour yet.
pub fn new_theme_file(name: &str, base: &str) -> String {
    format!(
        "# Made in Strax: only the colours that differ from \"{base}\".\nname = {}\nextends = {}\n",
        toml_string(name),
        toml_string(base)
    )
}

/// The text of a theme file with `name` changed; `None` comments it out,
/// so the file name is shown instead.
pub fn set_theme_name(text: &str, name: Option<&str>) -> String {
    set_setting(text, "name", name.map(toml_string).as_deref())
}

/// The text of a theme file with the colour of `key` set, or removed with
/// `None` so the colour of the base applies again. The result is read back:
/// if it does not say exactly what was asked, the file is left alone and
/// the answer is [`ThemeEditError::Layout`].
pub fn set_theme_color(
    text: &str,
    key: ColorKey,
    color: Option<Color>,
) -> Result<String, ThemeEditError> {
    let before = ThemeFile::read(text).map_err(ThemeEditError::Syntax)?;
    if color.is_none() && !before.colors.contains_key(&key) {
        return Ok(text.to_string());
    }
    let mut expected = before;
    match color {
        Some(color) => expected.colors.insert(key, color),
        None => expected.colors.remove(&key),
    };
    let mut lines = Lines::new(text);
    match color {
        Some(color) => lines.set(key, &color.to_string()),
        None => lines.remove(key),
    }
    let changed = lines.text();
    match ThemeFile::read(&changed) {
        Ok(after) if after == expected => Ok(changed),
        _ => Err(ThemeEditError::Layout),
    }
}

/// A name for the file of a theme called `name`, without `.toml`: lower
/// case, words joined by `-`. A name that is `taken`, belongs to a theme of
/// Strax (a file of that name would change that theme) or is reserved on
/// Windows gets a number.
pub fn theme_file_stem(name: &str, taken: &dyn Fn(&str) -> bool) -> String {
    let mut stem = String::new();
    for character in name.chars() {
        if character.is_alphanumeric() {
            stem.extend(character.to_lowercase());
        } else if !stem.is_empty() && !stem.ends_with('-') {
            stem.push('-');
        }
    }
    let stem = match stem.trim_end_matches('-') {
        "" => "theme",
        trimmed => trimmed,
    };
    let free = |candidate: &str| {
        !taken(candidate) && Theme::builtin(candidate).is_none() && !reserved_on_windows(candidate)
    };
    if free(stem) {
        return stem.to_string();
    }
    let mut number = 2;
    loop {
        let candidate = format!("{stem}-{number}");
        if free(&candidate) {
            return candidate;
        }
        number += 1;
    }
}

/// Device names Windows does not allow as file names, with any extension.
fn reserved_on_windows(stem: &str) -> bool {
    matches!(stem, "con" | "prn" | "aux" | "nul")
        || ["com", "lpt"].iter().any(|device| {
            stem.strip_prefix(device).is_some_and(|digit| {
                matches!(digit, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9")
            })
        })
}

/// A TOML basic string.
fn toml_string(value: &str) -> String {
    let mut quoted = String::from('"');
    for character in value.chars() {
        match character {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            control if control.is_control() => {
                quoted.push_str(&format!("\\u{:04X}", u32::from(control)));
            }
            other => quoted.push(other),
        }
    }
    quoted.push('"');
    quoted
}

/// The lines of a theme file, changed one at a time.
struct Lines {
    lines: Vec<String>,
    eol: &'static str,
}

/// Where a colour is written: the lines of its table (after the header)
/// and its key there.
struct Place {
    header: usize,
    end: usize,
    key: String,
}

impl Lines {
    fn new(text: &str) -> Self {
        Self {
            lines: text.lines().map(str::to_string).collect(),
            eol: if text.contains("\r\n") { "\r\n" } else { "\n" },
        }
    }

    fn text(&self) -> String {
        let mut text = self.lines.join(self.eol);
        text.push_str(self.eol);
        text
    }

    /// The lines of `[name]`: the header and the index after its last line.
    fn table(&self, name: &str) -> Option<(usize, usize)> {
        let header = self
            .lines
            .iter()
            .position(|line| header_name(line).is_some_and(|header| header == name))?;
        let end = (header + 1..self.lines.len())
            .find(|&index| header_name(&self.lines[index]).is_some())
            .unwrap_or(self.lines.len());
        Some((header, end))
    }

    /// Where `key` is written: a syntax category with a table of its own
    /// (`[syntax.comment]`) keeps its colour as `color` there.
    fn place(&self, key: ColorKey) -> Option<Place> {
        if key.table == "syntax"
            && let Some((header, end)) = self.table(&format!("syntax.{}", key.key))
        {
            return Some(Place {
                header,
                end,
                key: "color".into(),
            });
        }
        self.table(key.table).map(|(header, end)| Place {
            header,
            end,
            key: key.key.to_string(),
        })
    }

    /// The line in `place` that assigns its key.
    fn line_of(&self, place: &Place) -> Option<usize> {
        (place.header + 1..place.end).find(|&index| {
            let line = self.lines[index].trim_start();
            !line.starts_with('#') && assigns(line, &place.key)
        })
    }

    fn set(&mut self, key: ColorKey, hex: &str) {
        let Some(place) = self.place(key) else {
            if self
                .lines
                .last()
                .is_some_and(|line| !line.trim().is_empty())
            {
                self.lines.push(String::new());
            }
            self.lines.push(format!("[{}]", key.table));
            self.lines.push(format!("{} = \"{hex}\"", key.key));
            return;
        };
        if let Some(index) = self.line_of(&place) {
            self.lines[index] = with_color(&self.lines[index], hex);
            return;
        }
        // After the last setting of the table, so blank lines and comments
        // before the next table stay with it.
        let last = (place.header + 1..place.end).rev().find(|&index| {
            let line = self.lines[index].trim_start();
            !line.is_empty() && !line.starts_with('#')
        });
        let indent = last.map_or("", |index| {
            let line = &self.lines[index];
            &line[..line.len() - line.trim_start().len()]
        });
        let line = format!("{indent}{} = \"{hex}\"", place.key);
        self.lines.insert(last.unwrap_or(place.header) + 1, line);
    }

    fn remove(&mut self, key: ColorKey) {
        let Some(place) = self.place(key) else {
            return;
        };
        let Some(index) = self.line_of(&place) else {
            return;
        };
        match without_color(&self.lines[index]) {
            Some(line) => self.lines[index] = line,
            None => {
                self.lines.remove(index);
                self.drop_if_empty(place.header);
            }
        }
    }

    /// Removes the table whose header is at `header` when nothing but blank
    /// lines is left in it, so taking back the last colour of a table leaves
    /// the file as it was before. A table with comments stays: they are the
    /// user's.
    fn drop_if_empty(&mut self, header: usize) {
        let end = (header + 1..self.lines.len())
            .find(|&index| header_name(&self.lines[index]).is_some())
            .unwrap_or(self.lines.len());
        let bare_header = self.lines[header].trim_end().ends_with(']');
        let empty = self.lines[header + 1..end]
            .iter()
            .all(|line| line.trim().is_empty());
        if !bare_header || !empty {
            return;
        }
        self.lines.drain(header..end);
        if header == self.lines.len() {
            while self.lines.last().is_some_and(|line| line.trim().is_empty()) {
                self.lines.pop();
            }
        }
    }
}

/// The name of a table header line (`[editor]` → `editor`), not of arrays
/// of tables.
fn header_name(line: &str) -> Option<&str> {
    let line = line.trim_start();
    if line.starts_with("[[") {
        return None;
    }
    let inner = line.strip_prefix('[')?;
    inner.split_once(']').map(|(name, _)| name.trim())
}

/// Whether `line` (without leading whitespace) assigns `key`.
fn assigns(line: &str, key: &str) -> bool {
    line.strip_prefix(key)
        .is_some_and(|rest| rest.trim_start().starts_with('='))
}

/// The value part of `key = value`: the text after the first `=`.
fn split_value(line: &str) -> (&str, &str) {
    match line.find('=') {
        Some(at) => line.split_at(at + 1),
        None => (line, ""),
    }
}

/// `line` (`key = …`) with its colour set to `hex`: the string replaced in
/// place, or in a style table the `color` in it.
fn with_color(line: &str, hex: &str) -> String {
    let (head, value) = split_value(line);
    let Some(brace) = value.find('{').filter(|&at| value[..at].trim().is_empty()) else {
        return format!("{head}{}", replace_string(value, hex));
    };
    match find_key(value, "color") {
        Some(at) => {
            let (before, after) = value.split_at(at);
            let (name, rest) = split_value(after);
            format!("{head}{before}{name}{}", replace_string(rest, hex))
        }
        None => {
            let inner = value[brace + 1..].trim_start();
            let separator = if inner.starts_with('}') { " " } else { ", " };
            format!(
                "{head}{}{{ color = \"{hex}\"{separator}{inner}",
                &value[..brace]
            )
        }
    }
}

/// `line` without its colour: `None` when the whole line goes, else the
/// style table without `color`.
fn without_color(line: &str) -> Option<String> {
    let (head, value) = split_value(line);
    value
        .find('{')
        .filter(|&at| value[..at].trim().is_empty())?;
    let at = find_key(value, "color")?;
    let (_, rest) = split_value(&value[at..]);
    let string_end = value.len() - rest.len() + string_end(rest)?;
    let after = &value[string_end..];
    let (start, end) = match after.trim_start().strip_prefix(',') {
        // `color = "…", italic = true`: the comma and the space after it go.
        Some(behind) => (at, value.len() - behind.trim_start().len()),
        // `italic = true, color = "…"`: the comma before it goes.
        None => {
            let before = value[..at].trim_end();
            let start = before.strip_suffix(',').map_or(at, str::len);
            (start, string_end)
        }
    };
    let changed = format!("{}{}", &value[..start], &value[end..]);
    let inner = changed.trim().trim_start_matches('{').trim_end_matches('}');
    if inner.trim().is_empty() {
        None
    } else {
        Some(format!("{head}{changed}"))
    }
}

/// The byte offset of `key` as a key in an inline table (after `{`, `,` or
/// whitespace, before `=`).
fn find_key(value: &str, key: &str) -> Option<usize> {
    value.match_indices(key).map(|(at, _)| at).find(|&at| {
        let before = value[..at].chars().next_back();
        let separated = before.is_some_and(|c| c == '{' || c == ',' || c.is_whitespace());
        separated && value[at + key.len()..].trim_start().starts_with('=')
    })
}

/// The offset just after the first quoted string in `value`.
fn string_end(value: &str) -> Option<usize> {
    let open = value.find(['"', '\''])?;
    let quote = &value[open..=open];
    let close = value[open + 1..].find(quote)? + open + 1;
    Some(close + 1)
}

/// `value` with its first quoted string holding `hex`; a value without a
/// string becomes one.
fn replace_string(value: &str, hex: &str) -> String {
    match (value.find(['"', '\'']), string_end(value)) {
        (Some(open), Some(end)) => format!("{}\"{hex}\"{}", &value[..open], &value[end..]),
        _ => format!(" \"{hex}\""),
    }
}
