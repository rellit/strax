//! Reading `settings.toml`: a missing file means all defaults, problems in it
//! become one line for the user, and the template is written when the user
//! opens the settings for the first time.

use std::fs;
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use strax_core::{Problem, SETTINGS_TEMPLATE, Settings, Severity, write_file_atomically};

use crate::key_bindings::KeyBindings;

/// The settings and how reading them went.
#[derive(Debug, Clone)]
pub struct SettingsRead {
    pub settings: Settings,
    /// The own shortcuts of the `[keys]` table, to put into effect with
    /// [`crate::key_bindings::install`].
    pub keys: KeyBindings,
    /// What is wrong with the file, for the user; `None` when nothing is.
    pub notice: Option<String>,
    /// Reading and parsing (start-up measurement).
    pub took: Duration,
}

/// Reads the settings file. Whatever cannot be read keeps its default; a
/// missing file is no problem.
pub fn read(path: &Path) -> SettingsRead {
    let start = Instant::now();
    let name = file_name(path);
    let (settings, keys, notice) = match fs::read_to_string(path) {
        Ok(text) => {
            let (settings, mut problems) = Settings::parse(&text);
            let (keys, key_problems) = KeyBindings::new(&settings.keys);
            problems.extend(key_problems);
            problems.sort_by_key(|problem| problem.line);
            (settings, keys, notice(&name, &problems))
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            (Settings::default(), KeyBindings::default(), None)
        }
        Err(error) => (
            Settings::default(),
            KeyBindings::default(),
            Some(format!(
                "{name} cannot be read ({error}); all settings use their defaults"
            )),
        ),
    };
    SettingsRead {
        settings,
        keys,
        notice,
        took: start.elapsed(),
    }
}

/// One line about the problems of a settings file: the first with its line,
/// and how many more there are.
pub fn notice(file_name: &str, problems: &[Problem]) -> Option<String> {
    let first = problems.first()?;
    let consequence = match first.severity {
        Severity::Error => "all settings use their defaults",
        Severity::Warning => "the default applies",
    };
    let more = match problems.len() - 1 {
        0 => String::new(),
        1 => " (and 1 more problem)".to_string(),
        count => format!(" (and {count} more problems)"),
    };
    Some(format!(
        "{file_name}, line {}: {}; {consequence}{more}",
        first.line, first.message
    ))
}

/// Writes the template with every setting and its default, unless the file
/// exists. Returns whether it was written.
pub fn create_if_missing(path: &Path) -> io::Result<bool> {
    if path.exists() {
        return Ok(false);
    }
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    write_file_atomically(path, SETTINGS_TEMPLATE.as_bytes())?;
    Ok(true)
}

fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}
