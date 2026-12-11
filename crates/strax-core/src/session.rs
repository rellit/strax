//! The session state (`session.toml` in the data folder): open tabs per
//! window, cursors, zoom, recent files. Strax writes it; people rarely do.
//! Kept apart from the settings so that a session never rewrites them.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::config::{Problem, Reader, Table as ConfigTable};

/// Format version written into the file.
const VERSION: i64 = 1;
/// How many recent files and encodings are kept.
pub const RECENT_LIMIT: usize = 20;

/// One tab as it is restored.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TabState {
    /// The file; `None` for a new document that was never saved.
    pub path: Option<PathBuf>,
    /// Name of the recovery copy of unsaved changes, if there is one.
    pub backup: Option<String>,
    /// Primary cursor as line and character column.
    pub cursor: (usize, usize),
    /// First visible line.
    pub scroll_line: usize,
    /// A language chosen by hand (language id), if any.
    pub language: Option<String>,
    /// An encoding chosen by hand ("Reopen with"), if any.
    pub encoding: Option<String>,
    /// The tab was read-only (GOAL.md, M23).
    pub read_only: bool,
    /// Bookmarked lines, counted from 0 (GOAL.md, M25).
    pub bookmarks: Vec<usize>,
}

/// One window with its tabs.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WindowState {
    pub tabs: Vec<TabState>,
    /// Index of the active tab.
    pub active: usize,
    /// The folder opened in this window, if any.
    pub folder: Option<PathBuf>,
    /// Whether the file tree column is shown.
    pub file_tree_open: bool,
}

/// Everything that is restored at the next start.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Session {
    pub windows: Vec<WindowState>,
    /// Editor zoom in percent (100 = no zoom).
    pub zoom_percent: u16,
    pub ribbon_collapsed: bool,
    /// Most recent first.
    pub recent_files: Vec<PathBuf>,
    /// Encoding names, most recent first.
    pub recent_encodings: Vec<String>,
    /// When Strax last looked for a new release, in seconds since the Unix
    /// epoch; `None` if it never did.
    pub update_checked: Option<i64>,
    /// A release the user chose to skip: it is not offered again, a newer
    /// one is.
    pub skipped_version: Option<String>,
}

impl Session {
    /// An empty session at 100 % zoom.
    pub fn new() -> Self {
        Self {
            zoom_percent: 100,
            ..Self::default()
        }
    }

    /// Reads a session file. A broken file yields an empty session and the
    /// problem; unreadable values are skipped.
    pub fn parse(text: &str) -> (Self, Vec<Problem>) {
        let mut session = Session::new();
        let (mut reader, document) = match Reader::parse(text) {
            Ok(parsed) => parsed,
            Err(problem) => return (session, vec![problem]),
        };
        let mut table = reader.table(&document);
        if let Some(zoom) = table.integer("zoom_percent", 50..=400) {
            session.zoom_percent = zoom as u16;
        }
        session.ribbon_collapsed = table.bool("ribbon_collapsed").unwrap_or(false);
        session.recent_files = table
            .strings("recent_files")
            .unwrap_or_default()
            .into_iter()
            .map(PathBuf::from)
            .collect();
        session.recent_encodings = table.strings("recent_encodings").unwrap_or_default();
        session.update_checked = table.integer("update_checked", 0..=i64::MAX);
        session.skipped_version = table.string("skipped_version");
        table.for_each_table("window", |window| session.windows.push(read_window(window)));
        (session, reader.problems)
    }

    /// The session as TOML text.
    pub fn to_toml(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "# Strax session state, written by Strax.");
        let _ = writeln!(out, "version = {VERSION}");
        let _ = writeln!(out, "zoom_percent = {}", self.zoom_percent);
        let _ = writeln!(out, "ribbon_collapsed = {}", self.ribbon_collapsed);
        let files: Vec<String> = self
            .recent_files
            .iter()
            .map(|path| path_string(path))
            .collect();
        let _ = writeln!(out, "recent_files = {}", string_array(&files));
        let _ = writeln!(
            out,
            "recent_encodings = {}",
            string_array(&self.recent_encodings)
        );
        if let Some(checked) = self.update_checked {
            let _ = writeln!(out, "update_checked = {checked}");
        }
        if let Some(version) = &self.skipped_version {
            let _ = writeln!(out, "skipped_version = {}", string(version));
        }
        for window in &self.windows {
            write_window(&mut out, window);
        }
        out
    }

    /// Puts `path` first in the recent files, without duplicates.
    pub fn remember_file(&mut self, path: PathBuf) {
        self.recent_files.retain(|known| *known != path);
        self.recent_files.insert(0, path);
        self.recent_files.truncate(RECENT_LIMIT);
    }

    /// Puts an encoding name first in the recent encodings.
    pub fn remember_encoding(&mut self, name: &str) {
        self.recent_encodings.retain(|known| known != name);
        self.recent_encodings.insert(0, name.to_string());
        self.recent_encodings.truncate(RECENT_LIMIT);
    }
}

fn read_window(table: &mut ConfigTable<'_, '_>) -> WindowState {
    let mut window = WindowState {
        folder: table.string("folder").map(PathBuf::from),
        file_tree_open: table.bool("file_tree_open").unwrap_or(false),
        ..WindowState::default()
    };
    let active = table.integer("active", 0..=i64::MAX).unwrap_or(0) as usize;
    table.for_each_table("tab", |tab| {
        let cursor = (
            tab.integer("line", 0..=i64::MAX).unwrap_or(0) as usize,
            tab.integer("column", 0..=i64::MAX).unwrap_or(0) as usize,
        );
        window.tabs.push(TabState {
            path: tab.string("path").map(PathBuf::from),
            backup: tab.string("backup"),
            cursor,
            scroll_line: tab.integer("scroll_line", 0..=i64::MAX).unwrap_or(0) as usize,
            language: tab.string("language"),
            encoding: tab.string("encoding"),
            read_only: tab.bool("read_only").unwrap_or(false),
            bookmarks: tab
                .integers("bookmarks", 0..=i64::MAX)
                .unwrap_or_default()
                .into_iter()
                .map(|line| line as usize)
                .collect(),
        });
    });
    window.active = active.min(window.tabs.len().saturating_sub(1));
    window
}

fn write_window(out: &mut String, window: &WindowState) {
    let _ = writeln!(out, "\n[[window]]");
    let _ = writeln!(out, "active = {}", window.active);
    if let Some(folder) = &window.folder {
        let _ = writeln!(out, "folder = {}", string(&path_string(folder)));
    }
    let _ = writeln!(out, "file_tree_open = {}", window.file_tree_open);
    for tab in &window.tabs {
        let _ = writeln!(out, "\n[[window.tab]]");
        if let Some(path) = &tab.path {
            let _ = writeln!(out, "path = {}", string(&path_string(path)));
        }
        let optional = [
            ("backup", &tab.backup),
            ("language", &tab.language),
            ("encoding", &tab.encoding),
        ];
        for (key, value) in optional {
            if let Some(value) = value {
                let _ = writeln!(out, "{key} = {}", string(value));
            }
        }
        let _ = writeln!(out, "line = {}", tab.cursor.0);
        let _ = writeln!(out, "column = {}", tab.cursor.1);
        let _ = writeln!(out, "scroll_line = {}", tab.scroll_line);
        if tab.read_only {
            let _ = writeln!(out, "read_only = true");
        }
        if !tab.bookmarks.is_empty() {
            let lines: Vec<String> = tab.bookmarks.iter().map(usize::to_string).collect();
            let _ = writeln!(out, "bookmarks = [{}]", lines.join(", "));
        }
    }
}

/// Paths that are not valid Unicode lose their invalid bytes here; such
/// paths are rare, and the session is only a convenience.
fn path_string(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

/// A TOML basic string with every character escaped that needs it.
fn string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            ch if ch.is_control() => {
                let _ = write!(out, "\\u{:04X}", ch as u32);
            }
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

fn string_array(values: &[String]) -> String {
    let items: Vec<String> = values.iter().map(|value| string(value)).collect();
    format!("[{}]", items.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Session {
        Session {
            windows: vec![
                WindowState {
                    tabs: vec![
                        TabState {
                            path: Some(PathBuf::from("/home/u/notes.md")),
                            cursor: (12, 7),
                            scroll_line: 3,
                            ..TabState::default()
                        },
                        TabState {
                            path: None,
                            backup: Some("untitled-1".into()),
                            language: Some("rust".into()),
                            encoding: Some("windows-1252".into()),
                            read_only: true,
                            bookmarks: vec![0, 41],
                            ..TabState::default()
                        },
                    ],
                    active: 1,
                    folder: Some(PathBuf::from("/home/u/project")),
                    file_tree_open: true,
                },
                WindowState::default(),
            ],
            zoom_percent: 130,
            ribbon_collapsed: true,
            recent_files: vec![PathBuf::from("/a \"quoted\" \\ path\twith tab.txt")],
            recent_encodings: vec!["Shift_JIS".into()],
            update_checked: Some(1_764_850_000),
            skipped_version: Some("0.2.0".into()),
        }
    }

    #[test]
    fn a_session_survives_writing_and_reading() {
        let session = sample();
        let (read, problems) = Session::parse(&session.to_toml());
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(read, session);
    }

    #[test]
    fn a_missing_session_is_empty_at_full_zoom() {
        let (session, problems) = Session::parse("");
        assert_eq!(session, Session::new());
        assert_eq!(session.zoom_percent, 100);
        assert!(problems.is_empty());
    }

    #[test]
    fn a_broken_session_is_empty_and_reported() {
        let (session, problems) = Session::parse("zoom_percent = [\n");
        assert_eq!(session, Session::new());
        assert_eq!(problems.len(), 1);
    }

    #[test]
    fn a_session_from_before_update_checks_has_never_checked() {
        let (session, problems) = Session::parse("version = 1\nzoom_percent = 120\n");
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(session.update_checked, None);
        assert_eq!(session.skipped_version, None);
    }

    #[test]
    fn an_active_tab_beyond_the_tabs_is_clamped() {
        let (session, _) = Session::parse("[[window]]\nactive = 5\n[[window.tab]]\npath = \"a\"\n");
        assert_eq!(session.windows[0].active, 0);
    }

    #[test]
    fn recent_files_have_no_duplicates_and_newest_first() {
        let mut session = Session::new();
        session.remember_file("a".into());
        session.remember_file("b".into());
        session.remember_file("a".into());
        assert_eq!(
            session.recent_files,
            vec![PathBuf::from("a"), PathBuf::from("b")]
        );
    }

    #[test]
    fn recent_lists_are_limited() {
        let mut session = Session::new();
        for index in 0..RECENT_LIMIT + 5 {
            session.remember_encoding(&format!("encoding-{index}"));
        }
        assert_eq!(session.recent_encodings.len(), RECENT_LIMIT);
        assert_eq!(
            session.recent_encodings[0],
            format!("encoding-{}", RECENT_LIMIT + 4)
        );
    }
}
