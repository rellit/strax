//! An opened folder: its entries for the file tree, one level at a time,
//! and the list of all files for quick open.

use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use strax_core::{folder_entries, list_files};
use tempfile::TempDir;

fn folder(files: &[&str]) -> TempDir {
    let dir = tempfile::tempdir().expect("temporary directory");
    for file in files {
        write(dir.path(), file, "");
    }
    dir
}

fn write(root: &Path, relative: &str, contents: &str) {
    let path = root.join(relative);
    if relative.ends_with('/') {
        fs::create_dir_all(&path).expect("create folder");
        return;
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create folder");
    }
    fs::write(path, contents).expect("write file");
}

fn names(dir: &Path) -> Vec<String> {
    folder_entries(dir)
        .expect("folder can be read")
        .into_iter()
        .map(|entry| {
            if entry.is_dir {
                format!("{}/", entry.name)
            } else {
                entry.name
            }
        })
        .collect()
}

fn repository(files: &[&str], gitignore: &str) -> TempDir {
    let dir = folder(files);
    write(dir.path(), ".git/HEAD", "ref: refs/heads/main\n");
    write(dir.path(), ".gitignore", gitignore);
    dir
}

#[test]
fn folders_come_first_then_files_each_sorted_by_name() {
    let dir = folder(&["c.txt", "A.md", "b/", "B2/", "a/"]);
    assert_eq!(names(dir.path()), ["a/", "b/", "B2/", "A.md", "c.txt"]);
}

#[test]
fn entries_load_one_level_at_a_time() {
    let dir = folder(&["a/b/c.txt"]);
    assert_eq!(names(dir.path()), ["a/"]);
    assert_eq!(names(&dir.path().join("a")), ["b/"]);
}

#[test]
fn ignored_entries_and_the_git_folder_are_left_out() {
    let dir = repository(
        &["target/x", "debug.log", "src/main.rs"],
        "target/\n*.log\n",
    );
    assert_eq!(names(dir.path()), ["src/", ".gitignore"]);
}

#[test]
fn hidden_files_are_shown() {
    let dir = folder(&[".editorconfig", ".github/ci.yml", "a.txt"]);
    assert_eq!(names(dir.path()), [".github/", ".editorconfig", "a.txt"]);
}

#[test]
fn the_gitignore_of_the_repository_applies_in_subfolders() {
    let dir = repository(&["sub/x.log", "sub/y.txt"], "*.log\n");
    assert_eq!(names(&dir.path().join("sub")), ["y.txt"]);
}

#[test]
fn a_missing_folder_is_an_error() {
    let dir = folder(&[]);
    assert!(folder_entries(&dir.path().join("missing")).is_err());
}

#[test]
fn quick_open_lists_every_file_relative_with_slashes() {
    let dir = repository(&["a/b.txt", "c.txt", "a/skip.log"], "*.log\n");
    let list = list_files(dir.path(), &AtomicBool::new(false), 100);
    assert_eq!(list.files, [".gitignore", "a/b.txt", "c.txt"]);
    assert!(!list.truncated && !list.cancelled);
}

#[test]
fn the_file_list_stops_at_the_limit() {
    let dir = folder(&["1", "2", "3", "4", "5"]);
    let list = list_files(dir.path(), &AtomicBool::new(false), 3);
    assert_eq!(list.files.len(), 3);
    assert!(list.truncated);
}

#[test]
fn a_cancelled_file_list_stops() {
    let dir = folder(&["1", "2"]);
    let list = list_files(dir.path(), &AtomicBool::new(true), 100);
    assert!(list.cancelled);
    assert!(list.files.is_empty());
}

/// Quick open lists a folder in the background after opening it.
/// `cargo test --release -p strax-core --test folder -- --ignored --nocapture`
#[test]
#[ignore = "measurement"]
fn listing_50_000_files_is_fast() {
    let dir = tempfile::tempdir().expect("temporary directory");
    for n in 0..50_000 {
        write(dir.path(), &format!("d{}/e{}/f{n}.txt", n % 50, n % 7), "");
    }
    let mut times = Vec::new();
    for _ in 0..5 {
        let start = std::time::Instant::now();
        let list = list_files(dir.path(), &AtomicBool::new(false), usize::MAX);
        times.push(start.elapsed());
        assert_eq!(list.files.len(), 50_000);
    }
    times.sort();
    println!("50 000 files: median {:?}", times[2]);
}
