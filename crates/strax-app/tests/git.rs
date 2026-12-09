//! Git through the system's `git` (GOAL.md, M21). The tests make a
//! repository in a temporary folder; without `git` they pass empty.

use std::fs;
use std::path::Path;
use std::process::Command;

use strax_app::git::{Git, repository_root};
use strax_core::FileState;

/// The system's git, or `None` where the test machine has none.
fn git() -> Option<&'static Git> {
    let git = Git::find();
    if git.is_none() {
        eprintln!("no git on this system; test skipped");
    }
    git
}

fn run(folder: &Path, arguments: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
        .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
        .args(arguments)
        .status()
        .expect("git runs");
    assert!(status.success(), "git {arguments:?}");
}

/// A repository with `committed.txt` ("one\ntwo\n") in its first commit.
fn repository() -> tempfile::TempDir {
    let folder = tempfile::tempdir().expect("temporary folder");
    run(folder.path(), &["init", "-q"]);
    fs::write(folder.path().join("committed.txt"), "one\ntwo\n").expect("write");
    fs::create_dir(folder.path().join("src")).expect("folder");
    fs::write(folder.path().join("src/kept.rs"), "fn main() {}\n").expect("write");
    run(folder.path(), &["add", "."]);
    run(folder.path(), &["commit", "-q", "-m", "first"]);
    folder
}

#[test]
fn the_root_is_found_from_a_folder_inside_the_repository() {
    let folder = tempfile::tempdir().expect("temporary folder");
    let root = folder.path().join("project");
    fs::create_dir_all(root.join("src/deep")).expect("folders");
    fs::create_dir(root.join(".git")).expect("git folder");
    assert_eq!(repository_root(&root.join("src/deep")), Some(root.clone()));
    assert_eq!(repository_root(&root), Some(root));
}

#[test]
fn a_worktree_with_a_git_file_is_a_repository_too() {
    let folder = tempfile::tempdir().expect("temporary folder");
    fs::write(folder.path().join(".git"), "gitdir: /elsewhere\n").expect("git file");
    assert_eq!(
        repository_root(folder.path()),
        Some(folder.path().to_path_buf())
    );
}

#[test]
fn a_folder_outside_any_repository_has_no_root() {
    let folder = tempfile::tempdir().expect("temporary folder");
    // A temporary folder could lie inside a repository only on an odd
    // machine; then this test says nothing.
    if repository_root(&std::env::temp_dir()).is_none() {
        assert_eq!(repository_root(folder.path()), None);
    }
}

#[test]
fn the_committed_version_of_a_file_is_read() {
    let Some(git) = git() else { return };
    let folder = repository();
    fs::write(folder.path().join("committed.txt"), "one\nTWO\nthree\n").expect("write");
    let committed = git
        .committed(folder.path(), &folder.path().join("committed.txt"))
        .expect("git answers")
        .expect("the file is committed");
    assert_eq!(committed.bytes, b"one\ntwo\n");
    assert_eq!(committed.id.len(), 40);
}

#[test]
fn a_file_in_a_subfolder_is_read_by_its_path_in_the_repository() {
    let Some(git) = git() else { return };
    let folder = repository();
    let committed = git
        .committed(folder.path(), &folder.path().join("src").join("kept.rs"))
        .expect("git answers")
        .expect("the file is committed");
    assert_eq!(committed.bytes, b"fn main() {}\n");
}

#[test]
fn a_new_file_has_no_committed_version() {
    let Some(git) = git() else { return };
    let folder = repository();
    fs::write(folder.path().join("new.txt"), "new\n").expect("write");
    let committed = git
        .committed(folder.path(), &folder.path().join("new.txt"))
        .expect("git answers");
    assert!(committed.is_none());
}

#[test]
fn a_repository_without_commits_has_no_committed_versions() {
    let Some(git) = git() else { return };
    let folder = tempfile::tempdir().expect("temporary folder");
    run(folder.path(), &["init", "-q"]);
    fs::write(folder.path().join("first.txt"), "first\n").expect("write");
    let committed = git
        .committed(folder.path(), &folder.path().join("first.txt"))
        .expect("git answers");
    assert!(committed.is_none());
}

#[test]
fn the_status_names_changed_and_new_files() {
    let Some(git) = git() else { return };
    let folder = repository();
    let root = folder.path();
    fs::write(root.join("committed.txt"), "changed\n").expect("write");
    fs::write(root.join("src/new.rs"), "\n").expect("write");
    let status = git.status(root).expect("git answers");
    assert_eq!(
        status.file(&root.join("committed.txt")),
        Some(FileState::Modified)
    );
    assert_eq!(
        status.file(&root.join("src").join("new.rs")),
        Some(FileState::Untracked)
    );
    assert_eq!(status.file(&root.join("src").join("kept.rs")), None);
    assert!(status.folder_changed(&root.join("src")));
}

#[test]
fn a_clean_repository_has_an_empty_status() {
    let Some(git) = git() else { return };
    let folder = repository();
    assert!(git.status(folder.path()).expect("git answers").is_empty());
}
