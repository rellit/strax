//! Named sessions (GOAL.md, M31): the open windows and their files saved
//! under a name, to open them again later.

use std::path::PathBuf;

use strax_core::{
    NamedSession, SessionNameError, TabState, WindowState, session_file_name, session_name,
};

fn tab(path: Option<&str>) -> TabState {
    TabState {
        path: path.map(PathBuf::from),
        ..TabState::default()
    }
}

#[test]
fn a_name_becomes_a_toml_file_name() {
    assert_eq!(
        session_file_name("  Work on Strax "),
        Ok("Work on Strax.toml".into())
    );
}

#[test]
fn names_that_no_system_can_store_are_refused() {
    assert_eq!(session_file_name("   "), Err(SessionNameError::Empty));
    assert_eq!(
        session_file_name("a/b"),
        Err(SessionNameError::Character('/'))
    );
    assert_eq!(
        session_file_name("a:b"),
        Err(SessionNameError::Character(':'))
    );
    assert_eq!(
        session_file_name(".hidden"),
        Err(SessionNameError::Character('.'))
    );
    assert_eq!(session_file_name("con"), Err(SessionNameError::Reserved));
    assert_eq!(session_file_name("LPT1"), Err(SessionNameError::Reserved));
    assert_eq!(
        session_file_name(&"x".repeat(101)),
        Err(SessionNameError::TooLong)
    );
}

#[test]
fn a_session_file_name_gives_back_the_name() {
    assert_eq!(
        session_name("Work on Strax.toml").as_deref(),
        Some("Work on Strax")
    );
    assert_eq!(session_name("notes.txt"), None);
    assert_eq!(session_name(".toml"), None);
}

#[test]
fn a_named_session_keeps_only_tabs_with_a_file() {
    let window = WindowState {
        tabs: vec![tab(None), tab(Some("/a.rs")), tab(Some("/b.rs"))],
        active: 2,
        ..WindowState::default()
    };
    let saved = NamedSession::of(&[window]);
    let tabs: Vec<_> = saved.windows[0]
        .tabs
        .iter()
        .map(|tab| tab.path.clone())
        .collect();
    assert_eq!(tabs, [Some("/a.rs".into()), Some("/b.rs".into())]);
    assert_eq!(saved.windows[0].active, 1);
}

#[test]
fn a_named_session_has_no_recovery_copies() {
    let mut changed = tab(Some("/a.rs"));
    changed.backup = Some("a-1.txt".into());
    let window = WindowState {
        tabs: vec![changed],
        ..WindowState::default()
    };
    assert_eq!(NamedSession::of(&[window]).windows[0].tabs[0].backup, None);
}

#[test]
fn a_window_with_neither_files_nor_folder_is_left_out() {
    let empty = WindowState {
        tabs: vec![tab(None)],
        ..WindowState::default()
    };
    let folder = WindowState {
        tabs: vec![tab(None)],
        folder: Some("/project".into()),
        file_tree_open: true,
        ..WindowState::default()
    };
    let saved = NamedSession::of(&[empty, folder]);
    assert_eq!(saved.windows.len(), 1);
    assert_eq!(saved.windows[0].folder, Some("/project".into()));
    assert!(saved.windows[0].tabs.is_empty());
}

#[test]
fn an_active_untitled_tab_leaves_the_first_file_active() {
    let window = WindowState {
        tabs: vec![tab(Some("/a.rs")), tab(None)],
        active: 1,
        ..WindowState::default()
    };
    assert_eq!(NamedSession::of(&[window]).windows[0].active, 0);
}

#[test]
fn a_named_session_survives_writing_and_reading() {
    let mut file = tab(Some("/a.rs"));
    file.cursor = (12, 4);
    file.bookmarks = vec![3];
    let window = WindowState {
        tabs: vec![file],
        folder: Some("/project".into()),
        file_tree_open: true,
        ..WindowState::default()
    };
    let saved = NamedSession::of(&[window]);
    let (read, problems) = NamedSession::parse(&saved.to_toml());
    assert!(problems.is_empty());
    assert_eq!(read, saved);
}

#[test]
fn counting_tells_windows_and_files() {
    let window = WindowState {
        tabs: vec![tab(Some("/a.rs")), tab(Some("/b.rs"))],
        ..WindowState::default()
    };
    let saved = NamedSession::of(&[window.clone(), window]);
    assert_eq!((saved.windows.len(), saved.files()), (2, 4));
}
