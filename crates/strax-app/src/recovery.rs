//! Recovery copies of unsaved tabs (hot exit, crash recovery). Each unsaved
//! tab has one copy in the recovery folder of the data folder; the session
//! names it in `TabState::backup`. Copies hold the text as UTF-8.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use strax_core::{TextSnapshot, write_file_atomically};

use crate::random::random_hex;

/// Name of the recovery folder inside the data folder.
pub const FOLDER: &str = "recovery";

const EXTENSION: &str = ".txt";
const NAME_DIGITS: usize = 16;

/// A fresh name for a recovery copy: 16 random hexadecimal digits and `.txt`.
pub fn new_name() -> String {
    format!("{}{EXTENSION}", random_hex(NAME_DIGITS / 2))
}

/// Whether `name` is a name [`new_name`] gives. Names from the session file
/// are checked with this before use, so a damaged session can never point
/// outside the recovery folder.
pub fn is_name(name: &str) -> bool {
    name.strip_suffix(EXTENSION).is_some_and(|stem| {
        stem.len() == NAME_DIGITS
            && stem
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    })
}

/// The path of a recovery copy; `None` for a name that is not valid.
pub fn path_of(folder: &Path, name: &str) -> Option<PathBuf> {
    is_name(name).then(|| folder.join(name))
}

/// Writes a recovery copy, creating the folder if needed. Readers see the
/// old or the new copy, never a partial one.
pub fn write(folder: &Path, name: &str, text: &TextSnapshot) -> io::Result<()> {
    let path = path_of(folder, name).ok_or_else(|| invalid(name))?;
    fs::create_dir_all(folder)?;
    let mut bytes = Vec::with_capacity(text.len_bytes());
    for chunk in text.chunks() {
        bytes.extend_from_slice(chunk.as_bytes());
    }
    write_file_atomically(&path, &bytes)
}

/// Reads a recovery copy.
pub fn read(folder: &Path, name: &str) -> io::Result<String> {
    fs::read_to_string(path_of(folder, name).ok_or_else(|| invalid(name))?)
}

/// Deletes a recovery copy; one that is already gone is fine.
pub fn remove(folder: &Path, name: &str) -> io::Result<()> {
    let path = path_of(folder, name).ok_or_else(|| invalid(name))?;
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Deletes every recovery copy whose name is not in `keep`. Other files in
/// the folder are left alone. Returns how many copies were deleted.
pub fn sweep(folder: &Path, keep: &HashSet<String>) -> io::Result<usize> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(0),
        Err(error) => return Err(error),
    };
    let mut removed = 0;
    for entry in entries {
        let name = entry?.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if is_name(name) && !keep.contains(name) {
            remove(folder, name)?;
            removed += 1;
        }
    }
    Ok(removed)
}

fn invalid(name: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("'{name}' is not the name of a recovery copy"),
    )
}
