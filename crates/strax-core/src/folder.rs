//! An opened folder: its entries for the file tree, one level at a time,
//! and the list of all its files for quick open.
//!
//! Both follow the ignore rules of find in files (`.gitignore` inside a
//! repository, `.ignore` everywhere; see [`crate::search_folder`]) with
//! one difference: hidden files such as `.gitignore` or `.github` are shown,
//! as in other editors, and only the folders of version control systems are
//! left out.

use std::cmp::Ordering as Order;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use ignore::{DirEntry, Walk, WalkBuilder};

/// One entry of a folder in the file tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
}

/// The files below a folder for quick open.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileList {
    /// Paths relative to the folder with `/` between parts, sorted.
    pub files: Vec<String>,
    /// The limit was reached; there are more files.
    pub truncated: bool,
    pub cancelled: bool,
}

/// The entries directly inside `dir`: folders first, then files, each
/// sorted by name ignoring case. Ignored entries are left out. Reading
/// sub-folders is left to the caller, when they are opened.
pub fn folder_entries(dir: &Path) -> io::Result<Vec<FolderEntry>> {
    if !fs::metadata(dir)?.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotADirectory,
            format!("{} is not a folder", dir.display()),
        ));
    }
    let mut entries: Vec<FolderEntry> = walk(dir, Some(1))
        .filter_map(Result::ok)
        .filter(|entry| entry.depth() == 1)
        .map(|entry| FolderEntry {
            name: entry.file_name().to_string_lossy().into_owned(),
            is_dir: entry.file_type().is_some_and(|kind| kind.is_dir()),
            path: entry.into_path(),
        })
        .collect();
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| by_name(&a.name, &b.name))
    });
    Ok(entries)
}

/// All files below `root`, at most `limit`. Checks `cancel` before every
/// entry, so a new query can stop a running listing.
pub fn list_files(root: &Path, cancel: &AtomicBool, limit: usize) -> FileList {
    let mut list = FileList::default();
    for entry in walk(root, None) {
        if cancel.load(Ordering::Relaxed) {
            list.cancelled = true;
            break;
        }
        let Ok(entry) = entry else {
            continue;
        };
        if !entry.file_type().is_some_and(|kind| kind.is_file()) {
            continue;
        }
        if list.files.len() == limit {
            list.truncated = true;
            break;
        }
        if let Ok(relative) = entry.path().strip_prefix(root) {
            let parts: Vec<_> = relative
                .components()
                .map(|part| part.as_os_str().to_string_lossy())
                .collect();
            list.files.push(parts.join("/"));
        }
    }
    list.files.sort_by(|a, b| by_name(a, b));
    list
}

fn walk(root: &Path, max_depth: Option<usize>) -> Walk {
    WalkBuilder::new(root)
        .hidden(false)
        .max_depth(max_depth)
        .filter_entry(|entry| !is_version_control(entry))
        .build()
}

fn is_version_control(entry: &DirEntry) -> bool {
    entry.depth() > 0 && matches!(entry.file_name().to_str(), Some(".git" | ".hg" | ".svn"))
}

/// Case-insensitive, with the exact name breaking ties so the order is
/// stable.
fn by_name(a: &str, b: &str) -> Order {
    a.to_lowercase()
        .cmp(&b.to_lowercase())
        .then_with(|| a.cmp(b))
}
