//! Start-up from the session: which windows and tabs open, and how a tab's
//! document comes back with its cursor and unsaved text (GOAL.md, M2 and M9).

use std::fs;
use std::path::PathBuf;

use strax_app::loader::{LoadRequest, load, new_document};
use strax_app::recovery;
use strax_app::restore::{diff_loads, diff_sides, plan, session_plans, worth_keeping};
use strax_core::{
    DefaultEol, Indentation, LineEnding, NamedSession, Session, Settings, TabState, WindowState,
};

fn tab(path: &str) -> TabState {
    TabState {
        path: Some(PathBuf::from(path)),
        ..TabState::default()
    }
}

fn session(windows: Vec<(Vec<TabState>, usize)>) -> Session {
    Session {
        windows: windows
            .into_iter()
            .map(|(tabs, active)| WindowState {
                tabs,
                active,
                ..WindowState::default()
            })
            .collect(),
        ..Session::new()
    }
}

fn paths(tabs: &[TabState]) -> Vec<Option<PathBuf>> {
    tabs.iter().map(|tab| tab.path.clone()).collect()
}

#[test]
fn no_session_and_no_files_give_one_window_with_an_empty_tab() {
    let windows = plan(None, &[]);
    assert_eq!(windows.len(), 1);
    assert_eq!(paths(&windows[0].tabs), [None]);
}

#[test]
fn files_from_the_command_line_join_the_restored_window() {
    let restored = session(vec![(vec![tab("/a"), tab("/b")], 0)]);
    let windows = plan(Some(&restored), &[PathBuf::from("/c"), PathBuf::from("/d")]);
    assert_eq!(
        paths(&windows[0].tabs),
        [
            Some("/a".into()),
            Some("/b".into()),
            Some("/c".into()),
            Some("/d".into())
        ]
    );
    assert_eq!(windows[0].active, 3, "the last file is shown");
}

#[test]
fn a_file_that_is_already_open_is_not_opened_twice() {
    let restored = session(vec![(vec![tab("/a")], 0), (vec![tab("/x"), tab("/y")], 0)]);
    let windows = plan(Some(&restored), &[PathBuf::from("/y")]);
    assert_eq!(windows[0].tabs.len(), 1);
    assert_eq!(windows[1].tabs.len(), 2);
    assert_eq!(windows[1].active, 1, "its tab becomes active where it is");
}

#[test]
fn every_window_gets_at_least_one_tab_and_a_valid_active_index() {
    let restored = session(vec![(vec![], 4), (vec![tab("/a")], 9)]);
    let windows = plan(Some(&restored), &[]);
    assert_eq!(windows.len(), 2);
    assert_eq!(windows[0].tabs.len(), 1);
    assert_eq!((windows[0].active, windows[1].active), (0, 0));
}

#[test]
fn only_tabs_with_a_file_or_unsaved_text_are_kept() {
    assert!(worth_keeping(&tab("/a")));
    assert!(worth_keeping(&TabState {
        backup: Some("0123456789abcdef.txt".into()),
        ..TabState::default()
    }));
    assert!(!worth_keeping(&TabState::default()));
}

#[test]
fn a_tab_comes_back_with_its_cursor() {
    let folder = tempfile::tempdir().expect("temp dir");
    let file = folder.path().join("notes.txt");
    fs::write(&file, "one\ntwo\nthree\n").expect("write");
    let request = LoadRequest {
        path: Some(file),
        cursor: (2, 3),
        ..LoadRequest::default()
    };
    let document = load(&request, &Settings::default())
        .document
        .expect("loaded");
    assert_eq!(document.cursor_line_col(), (2, 3));
    assert!(!document.is_dirty());
}

#[test]
fn a_cursor_beyond_the_text_is_clamped() {
    let folder = tempfile::tempdir().expect("temp dir");
    let file = folder.path().join("short.txt");
    fs::write(&file, "ab").expect("write");
    let request = LoadRequest {
        path: Some(file),
        cursor: (40, 7),
        ..LoadRequest::default()
    };
    let document = load(&request, &Settings::default())
        .document
        .expect("loaded");
    assert_eq!(document.cursor_line_col(), (0, 2));
}

#[test]
fn unsaved_changes_come_back_as_unsaved_changes() {
    let folder = tempfile::tempdir().expect("temp dir");
    let file = folder.path().join("notes.txt");
    fs::write(&file, "saved\n").expect("write");
    let name = recovery::new_name();
    let mut edited = strax_app::loader::new_document(&Settings::default());
    edited.restore_unsaved_text("saved\nand typed after\n");
    recovery::write(folder.path(), &name, &edited.text_snapshot()).expect("copy");

    let request = LoadRequest {
        path: Some(file.clone()),
        backup: recovery::path_of(folder.path(), &name),
        cursor: (1, 4),
        ..LoadRequest::default()
    };
    let result = load(&request, &Settings::default());
    let document = result.document.expect("loaded");
    assert_eq!(document.contents(), "saved\nand typed after\n");
    assert!(document.is_dirty());
    assert_eq!(document.path(), Some(file.as_path()));
    assert_eq!(document.cursor_line_col(), (1, 4));
    assert_eq!(result.notice, None);
}

#[test]
fn a_new_tab_with_unsaved_text_comes_back() {
    let folder = tempfile::tempdir().expect("temp dir");
    let name = recovery::new_name();
    let mut typed = new_document(&Settings::default());
    typed.restore_unsaved_text("never saved");
    recovery::write(folder.path(), &name, &typed.text_snapshot()).expect("copy");
    let request = LoadRequest {
        backup: recovery::path_of(folder.path(), &name),
        ..LoadRequest::default()
    };
    let document = load(&request, &Settings::default())
        .document
        .expect("loaded");
    assert_eq!(document.contents(), "never saved");
    assert!(document.is_dirty());
    assert_eq!(document.path(), None);
}

#[test]
fn a_missing_recovery_copy_shows_the_saved_file_with_a_notice() {
    let folder = tempfile::tempdir().expect("temp dir");
    let file = folder.path().join("notes.txt");
    fs::write(&file, "saved").expect("write");
    let request = LoadRequest {
        path: Some(file),
        backup: Some(folder.path().join("0123456789abcdef.txt")),
        ..LoadRequest::default()
    };
    let result = load(&request, &Settings::default());
    assert_eq!(result.document.expect("loaded").contents(), "saved");
    assert!(result.notice.is_some());
}

#[test]
fn a_binary_file_is_not_shown_as_text_but_marked_for_hex() {
    let folder = tempfile::tempdir().expect("temp dir");
    let file = folder.path().join("image.bin");
    fs::write(
        &file,
        b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01\x08\x06\0\0\0",
    )
    .expect("write");
    let request = LoadRequest {
        path: Some(file),
        ..LoadRequest::default()
    };
    let error = load(&request, &Settings::default())
        .document
        .expect_err("binary");
    assert!(error.binary, "can be shown as hex");
    assert!(error.reason.contains("binary"), "{}", error.reason);
}

#[test]
fn a_file_that_cannot_be_read_is_not_marked_for_hex() {
    let folder = tempfile::tempdir().expect("temp dir");
    // A folder cannot be read as a file.
    let request = LoadRequest {
        path: Some(folder.path().to_path_buf()),
        ..LoadRequest::default()
    };
    let error = load(&request, &Settings::default())
        .document
        .expect_err("a folder");
    assert!(!error.binary);
}

#[test]
fn a_file_that_does_not_exist_becomes_a_new_document_for_it() {
    let folder = tempfile::tempdir().expect("temp dir");
    let file = folder.path().join("later.txt");
    let request = LoadRequest {
        path: Some(file.clone()),
        ..LoadRequest::default()
    };
    let document = load(&request, &Settings::default()).document.expect("new");
    assert_eq!(document.path(), Some(file.as_path()));
    assert_eq!(document.contents(), "");
}

#[test]
fn an_encoding_chosen_by_hand_is_used_again() {
    let folder = tempfile::tempdir().expect("temp dir");
    let file = folder.path().join("latin1.txt");
    fs::write(&file, b"Gr\xfc\xdfe").expect("write");
    let request = LoadRequest {
        path: Some(file),
        encoding: Some("windows-1252".into()),
        ..LoadRequest::default()
    };
    let document = load(&request, &Settings::default())
        .document
        .expect("loaded");
    assert_eq!(document.contents(), "Grüße");
    assert_eq!(document.encoding().encoding.name(), "windows-1252");
}

#[test]
fn new_documents_follow_the_settings() {
    let (settings, problems) = Settings::parse(
        "default_eol = \"crlf\"\ntab_width = 2\ninsert_spaces = false\nauto_close = false\n",
    );
    assert!(problems.is_empty());
    assert_eq!(settings.default_eol, DefaultEol::CrLf);
    let mut document = new_document(&settings);
    assert_eq!(document.line_ending(), LineEnding::CrLf);
    assert_eq!(document.indentation(), Indentation::Tabs(2));
    assert!(!document.is_dirty());
    document.apply(strax_core::Command::InsertText("(".into()));
    assert_eq!(
        document.contents(),
        "(",
        "auto_close = false closes nothing"
    );
}

#[test]
fn detected_indentation_wins_over_the_settings() {
    let folder = tempfile::tempdir().expect("temp dir");
    let file = folder.path().join("two.py");
    fs::write(&file, "def f():\n  if x:\n    return 1\n  return 2\n").expect("write");
    let request = LoadRequest {
        path: Some(file),
        ..LoadRequest::default()
    };
    let detected = load(&request, &Settings::default())
        .document
        .expect("loaded");
    assert_eq!(detected.indentation(), Indentation::Spaces(2));

    let (fixed, _) = Settings::parse("detect_indentation = false\ntab_width = 8\n");
    let configured = load(&request, &fixed).document.expect("loaded");
    assert_eq!(configured.indentation(), Indentation::Spaces(8));
}

#[test]
fn both_files_of_a_comparison_load_before_the_first_frame() {
    let restored = session(vec![(vec![tab("/a")], 0)]);
    let files = [PathBuf::from("/left"), PathBuf::from("/right")];
    let windows = plan(Some(&restored), &files);
    let sides = diff_sides(&windows, &files).expect("both files are planned");
    assert_eq!(sides, [(0, 1), (0, 2)]);
    assert_eq!(windows[0].active, 2, "the right side is the active tab");
    assert_eq!(diff_loads(&windows, sides), [(0, 1)]);
}

#[test]
fn a_side_that_is_active_in_another_window_loads_once() {
    let restored = session(vec![(vec![tab("/a")], 0), (vec![tab("/left")], 0)]);
    let files = [PathBuf::from("/left"), PathBuf::from("/right")];
    let windows = plan(Some(&restored), &files);
    let sides = diff_sides(&windows, &files).expect("both files are planned");
    assert_eq!(sides, [(1, 0), (0, 1)]);
    assert_eq!(diff_loads(&windows, sides), []);
}

#[test]
fn a_file_compared_with_itself_loads_once() {
    let files = [PathBuf::from("/same"), PathBuf::from("/same")];
    let windows = plan(None, &files);
    let sides = diff_sides(&windows, &files).expect("the file is planned");
    assert_eq!(sides, [(0, 0), (0, 0)]);
    assert_eq!(diff_loads(&windows, sides), []);
}

#[test]
fn a_read_only_tab_comes_back_read_only() {
    let folder = tempfile::tempdir().expect("temp dir");
    let path = folder.path().join("notes.txt");
    fs::write(&path, "text").expect("write");
    let request = LoadRequest {
        path: Some(path),
        read_only: true,
        ..LoadRequest::default()
    };
    let document = load(&request, &Settings::default())
        .document
        .expect("loaded");
    assert!(document.is_read_only());
}

#[test]
fn a_file_the_user_may_not_write_opens_read_only() {
    let folder = tempfile::tempdir().expect("temp dir");
    let path = folder.path().join("protected.txt");
    fs::write(&path, "text").expect("write");
    let mut permissions = fs::metadata(&path).expect("metadata").permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&path, permissions).expect("protect");
    if fs::OpenOptions::new().append(true).open(&path).is_ok() {
        // Running as root (or an administrator), who may write anyway.
        return;
    }
    let request = LoadRequest {
        path: Some(path),
        ..LoadRequest::default()
    };
    let document = load(&request, &Settings::default())
        .document
        .expect("loaded");
    assert!(document.is_read_only());
}

fn named(windows: Vec<(Vec<TabState>, usize, Option<&str>)>) -> NamedSession {
    NamedSession {
        windows: windows
            .into_iter()
            .map(|(tabs, active, folder)| WindowState {
                tabs,
                active,
                folder: folder.map(PathBuf::from),
                ..WindowState::default()
            })
            .collect(),
    }
}

#[test]
fn a_named_session_opens_each_of_its_windows() {
    let saved = named(vec![
        (vec![tab("/a.rs"), tab("/b.rs")], 1, None),
        (vec![tab("/c.rs")], 0, Some("/project")),
    ]);
    let plans = session_plans(&saved, &[]);
    assert_eq!(plans.len(), 2);
    assert_eq!(plans[0].tabs.len(), 2);
    assert_eq!(plans[0].active, 1);
    assert_eq!(plans[1].folder, Some(PathBuf::from("/project")));
}

#[test]
fn files_already_open_are_not_opened_again() {
    let saved = named(vec![(vec![tab("/a.rs"), tab("/b.rs")], 1, None)]);
    let plans = session_plans(&saved, &[PathBuf::from("/b.rs")]);
    assert_eq!(plans[0].tabs, vec![tab("/a.rs")]);
    assert_eq!(plans[0].active, 0);
}

#[test]
fn a_window_whose_files_are_all_open_is_left_out_unless_it_has_a_folder() {
    let saved = named(vec![
        (vec![tab("/a.rs")], 0, None),
        (vec![tab("/b.rs")], 0, Some("/project")),
    ]);
    let open = [PathBuf::from("/a.rs"), PathBuf::from("/b.rs")];
    let plans = session_plans(&saved, &open);
    assert_eq!(plans.len(), 1);
    assert_eq!(plans[0].folder, Some(PathBuf::from("/project")));
    assert!(plans[0].tabs.is_empty());
}
