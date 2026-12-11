//! Which windows and tabs Strax shows at start-up: the restored session plus
//! the files from the command line, without opening a file twice.

use std::path::{Path, PathBuf};

use strax_core::{NamedSession, Session, TabState, WindowState};

/// One window as it opens at start-up.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WindowPlan {
    /// At least one tab.
    pub tabs: Vec<TabState>,
    /// Index of the tab to show (and the only one loaded right away).
    pub active: usize,
    pub folder: Option<PathBuf>,
    pub file_tree_open: bool,
}

/// The windows to open. `files` are identities (see
/// [`crate::paths::identity`]); a file that is already among the restored
/// tabs becomes active there, the others join the first window as new tabs.
/// The last file given is the active tab of the first window. Without a
/// session and without files there is one window with one empty tab.
pub fn plan(session: Option<&Session>, files: &[PathBuf]) -> Vec<WindowPlan> {
    let mut windows: Vec<WindowPlan> = session
        .map(|session| session.windows.iter().map(window_plan).collect())
        .unwrap_or_default();
    if windows.is_empty() {
        windows.push(WindowPlan::default());
    }
    for file in files {
        let found = windows
            .iter()
            .enumerate()
            .find_map(|(window, plan)| find_tab(&plan.tabs, file).map(|tab| (window, tab)));
        let (window, tab) = found.unwrap_or_else(|| {
            let first = &mut windows[0];
            first.tabs.push(TabState {
                path: Some(file.clone()),
                ..TabState::default()
            });
            (0, first.tabs.len() - 1)
        });
        windows[window].active = tab;
    }
    for window in &mut windows {
        if window.tabs.is_empty() {
            window.tabs.push(TabState::default());
            window.active = 0;
        }
        window.active = window.active.min(window.tabs.len() - 1);
    }
    windows
}

/// Where the two files of `--diff` are in the plans, as (window, tab); both
/// are there after [`plan`] was given them.
pub fn diff_sides(plans: &[WindowPlan], files: &[PathBuf; 2]) -> Option<[(usize, usize); 2]> {
    let locate = |file: &PathBuf| {
        plans
            .iter()
            .enumerate()
            .find_map(|(window, plan)| find_tab(&plan.tabs, file).map(|tab| (window, tab)))
    };
    Some([locate(&files[0])?, locate(&files[1])?])
}

/// The sides of a comparison to load before the first frame besides the
/// active tabs, which load anyway; each tab once.
pub fn diff_loads(plans: &[WindowPlan], sides: [(usize, usize); 2]) -> Vec<(usize, usize)> {
    let mut loads: Vec<(usize, usize)> = Vec::new();
    for (window, tab) in sides {
        let active = plans.get(window).is_some_and(|plan| plan.active == tab);
        if !active && !loads.contains(&(window, tab)) {
            loads.push((window, tab));
        }
    }
    loads
}

/// The windows to open for a named session (GOAL.md, M31). Files that are
/// open already (`open`, as identities) are left out, so no file is open
/// twice; a window left without files opens only if it has a folder.
/// A plan may have no tabs; its window then shows an empty one.
pub fn session_plans(session: &NamedSession, open: &[PathBuf]) -> Vec<WindowPlan> {
    session
        .windows
        .iter()
        .filter_map(|window| {
            let active = window.tabs.get(window.active);
            let tabs: Vec<TabState> = window
                .tabs
                .iter()
                .filter(|tab| tab.path.as_ref().is_none_or(|path| !open.contains(path)))
                .cloned()
                .collect();
            if tabs.is_empty() && window.folder.is_none() {
                return None;
            }
            let active = active
                .and_then(|active| tabs.iter().position(|tab| tab == active))
                .unwrap_or(0);
            Some(WindowPlan {
                tabs,
                active,
                folder: window.folder.clone(),
                file_tree_open: window.file_tree_open,
            })
        })
        .collect()
}

/// Whether a tab belongs into the session: tabs with a file, and new tabs
/// with unsaved text (they have a recovery copy). An empty new tab does not.
pub fn worth_keeping(tab: &TabState) -> bool {
    tab.path.is_some() || tab.backup.is_some()
}

fn window_plan(window: &WindowState) -> WindowPlan {
    WindowPlan {
        tabs: window.tabs.clone(),
        active: window.active,
        folder: window.folder.clone(),
        file_tree_open: window.file_tree_open,
    }
}

fn find_tab(tabs: &[TabState], file: &Path) -> Option<usize> {
    tabs.iter()
        .position(|tab| tab.path.as_deref() == Some(file))
}
