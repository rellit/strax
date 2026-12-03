//! Recovery copies and the session file, written in the background
//! (GOAL.md, M2 and M9 "Wiederherstellung").

use std::collections::HashSet;
use std::fs;
use std::time::Duration;

use strax_app::persist::{Job, Persister};
use strax_app::recovery::{self, is_name, new_name, path_of, sweep};
use strax_core::{Command, Document, Loaded};

const WAIT: Duration = Duration::from_secs(10);

fn doc(text: &str) -> Document {
    match Document::from_bytes(text.as_bytes()) {
        Loaded::Text(document) => document,
        Loaded::Binary { .. } => panic!("binary"),
    }
}

#[test]
fn recovery_names_are_new_each_time_and_recognised() {
    let first = new_name();
    assert!(is_name(&first), "{first}");
    assert_ne!(first, new_name());
}

#[test]
fn names_from_a_damaged_session_never_leave_the_recovery_folder() {
    let folder = std::path::Path::new("/data/recovery");
    for name in [
        "../session.toml",
        "/etc/passwd",
        "0123456789abcdef.txt/..",
        "x.txt",
        "",
    ] {
        assert!(!is_name(name), "{name}");
        assert_eq!(path_of(folder, name), None, "{name}");
    }
    assert!(path_of(folder, "0123456789abcdef.txt").is_some());
}

#[test]
fn a_recovery_copy_holds_the_text_of_its_moment() {
    let folder = tempfile::tempdir().expect("temp dir");
    let mut document = doc("first\r\nsecond\n");
    let snapshot = document.text_snapshot();
    document.apply(Command::InsertText("changed later ".into()));
    let name = new_name();
    recovery::write(folder.path(), &name, &snapshot).expect("write");
    assert_eq!(
        recovery::read(folder.path(), &name).expect("read"),
        "first\r\nsecond\n"
    );
}

#[test]
fn sweeping_deletes_only_unreferenced_copies() {
    let folder = tempfile::tempdir().expect("temp dir");
    let snapshot = doc("x").text_snapshot();
    let (kept, orphan) = (new_name(), new_name());
    recovery::write(folder.path(), &kept, &snapshot).expect("write");
    recovery::write(folder.path(), &orphan, &snapshot).expect("write");
    fs::write(folder.path().join("notes.md"), "not a copy").expect("write");
    let keep: HashSet<String> = [kept.clone()].into();
    assert_eq!(sweep(folder.path(), &keep).expect("sweep"), 1);
    assert!(folder.path().join(&kept).exists());
    assert!(!folder.path().join(&orphan).exists());
    assert!(folder.path().join("notes.md").exists(), "other files stay");
}

#[test]
fn the_persister_writes_copies_and_session_in_order() {
    let folder = tempfile::tempdir().expect("temp dir");
    let session_file = folder.path().join("data").join("session.toml");
    let recovery_dir = folder.path().join("data").join("recovery");
    let mut persister = Persister::new(session_file.clone(), recovery_dir.clone());

    let (dirty, closed) = (new_name(), new_name());
    persister.send(Job::Backup {
        name: dirty.clone(),
        text: doc("unsaved").text_snapshot(),
    });
    persister.send(Job::Backup {
        name: closed.clone(),
        text: doc("closed").text_snapshot(),
    });
    persister.send(Job::RemoveBackup {
        name: closed.clone(),
    });
    persister.send(Job::Session {
        text: "version = 1\n".into(),
        keep: [dirty.clone()].into(),
        sweep: true,
    });
    assert!(persister.flush(WAIT), "everything written in time");

    assert_eq!(
        fs::read_to_string(&session_file).expect("session"),
        "version = 1\n"
    );
    assert_eq!(
        recovery::read(&recovery_dir, &dirty).expect("copy"),
        "unsaved"
    );
    assert!(!recovery_dir.join(&closed).exists());
    assert_eq!(persister.take_error(), None);
}

#[test]
fn a_session_without_sweep_leaves_other_copies_alone() {
    let folder = tempfile::tempdir().expect("temp dir");
    let recovery_dir = folder.path().join("recovery");
    let mut persister = Persister::new(folder.path().join("session.toml"), recovery_dir.clone());
    let other = new_name();
    recovery::write(
        &recovery_dir,
        &other,
        &doc("other instance").text_snapshot(),
    )
    .expect("write");
    persister.send(Job::Session {
        text: String::new(),
        keep: HashSet::new(),
        sweep: false,
    });
    assert!(persister.flush(WAIT));
    assert!(recovery_dir.join(&other).exists());
}

#[test]
fn a_failed_write_is_reported() {
    let folder = tempfile::tempdir().expect("temp dir");
    // A file where the recovery folder should be.
    let blocked = folder.path().join("recovery");
    fs::write(&blocked, "in the way").expect("write");
    let mut persister = Persister::new(folder.path().join("session.toml"), blocked);
    persister.send(Job::Backup {
        name: new_name(),
        text: doc("x").text_snapshot(),
    });
    assert!(persister.flush(WAIT));
    let error = persister.take_error().expect("an error");
    assert!(error.starts_with("Recovery copy not written"), "{error}");
    assert_eq!(persister.take_error(), None, "reported once");
}
