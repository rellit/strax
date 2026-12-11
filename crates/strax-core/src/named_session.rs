//! Named sessions (GOAL.md, M31; docs/DESIGN.md, "Benannte Sitzungen"):
//! the open windows with their folders and files, saved under a name in
//! the data folder and opened again later. Unlike the session Strax keeps
//! by itself, a named session holds only what is on disk: tabs without a
//! file and recovery copies of unsaved text stay out, so a named session
//! never depends on files Strax may clean up.

use std::fmt;

use crate::config::Problem;
use crate::session::{Session, TabState, WindowState};

/// The extension of session files.
const EXTENSION: &str = ".toml";
/// The longest name, in characters; leaves room for the extension and
/// the path of the data folder on every system.
const MAX_NAME_CHARS: usize = 100;
/// Characters a file name may not hold on Windows, macOS or Linux.
const FORBIDDEN: [char; 9] = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];
/// Names Windows keeps for devices, whatever the extension.
const RESERVED: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Why a name cannot be the name of a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionNameError {
    Empty,
    TooLong,
    /// A character a file name may not hold, or a dot at the start.
    Character(char),
    /// A name Windows keeps for a device.
    Reserved,
}

impl fmt::Display for SessionNameError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SessionNameError::Empty => write!(formatter, "Type a name for the session."),
            SessionNameError::TooLong => {
                write!(formatter, "A name has at most {MAX_NAME_CHARS} characters.")
            }
            SessionNameError::Character('.') => {
                write!(formatter, "A name cannot start with a dot.")
            }
            SessionNameError::Character(char) if char.is_control() => {
                write!(formatter, "A name cannot hold control characters.")
            }
            SessionNameError::Character(char) => {
                write!(formatter, "A name cannot hold {char}")
            }
            SessionNameError::Reserved => {
                write!(formatter, "Windows keeps this name for a device.")
            }
        }
    }
}

impl std::error::Error for SessionNameError {}

/// The file name of a session called `name`, without spaces around it.
pub fn session_file_name(name: &str) -> Result<String, SessionNameError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(SessionNameError::Empty);
    }
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(SessionNameError::TooLong);
    }
    if name.starts_with('.') {
        return Err(SessionNameError::Character('.'));
    }
    if let Some(char) = name
        .chars()
        .find(|char| FORBIDDEN.contains(char) || char.is_control())
    {
        return Err(SessionNameError::Character(char));
    }
    let stem = name.split('.').next().unwrap_or(name);
    if RESERVED
        .iter()
        .any(|reserved| stem.eq_ignore_ascii_case(reserved))
    {
        return Err(SessionNameError::Reserved);
    }
    Ok(format!("{name}{EXTENSION}"))
}

/// The name of the session in the file `file_name`, if it is a session
/// file.
pub fn session_name(file_name: &str) -> Option<String> {
    let name = file_name.strip_suffix(EXTENSION)?;
    session_file_name(name).ok().map(|_| name.to_string())
}

/// The windows of a named session.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NamedSession {
    pub windows: Vec<WindowState>,
}

impl NamedSession {
    /// What of `windows` a named session keeps: the tabs with a file,
    /// without recovery copies, and the windows that still have a tab or
    /// a folder.
    pub fn of(windows: &[WindowState]) -> Self {
        let windows = windows
            .iter()
            .filter_map(|window| {
                let with_file: Vec<(usize, &TabState)> = window
                    .tabs
                    .iter()
                    .enumerate()
                    .filter(|(_, tab)| tab.path.is_some())
                    .collect();
                // The active tab if it has a file, else the first file.
                let active = with_file
                    .iter()
                    .position(|(index, _)| *index == window.active)
                    .unwrap_or(0);
                let tabs: Vec<TabState> = with_file
                    .into_iter()
                    .map(|(_, tab)| TabState {
                        backup: None,
                        ..tab.clone()
                    })
                    .collect();
                (!tabs.is_empty() || window.folder.is_some()).then(|| WindowState {
                    active,
                    tabs,
                    folder: window.folder.clone(),
                    file_tree_open: window.file_tree_open,
                })
            })
            .collect();
        Self { windows }
    }

    /// How many files the session opens.
    pub fn files(&self) -> usize {
        self.windows.iter().map(|window| window.tabs.len()).sum()
    }

    /// Reads a session file; unreadable values are skipped and reported.
    pub fn parse(text: &str) -> (Self, Vec<Problem>) {
        let (session, problems) = Session::parse(text);
        (Self::of(&session.windows), problems)
    }

    /// The session file's text, in the format of `session.toml`.
    pub fn to_toml(&self) -> String {
        let session = Session {
            windows: self.windows.clone(),
            ..Session::new()
        };
        session.to_toml()
    }
}
