//! Named sessions (GOAL.md, M31; docs/DESIGN.md, "Benannte Sitzungen"):
//! Menu › Save session … and Open session … in the card of quick open.
//! Saving keeps the open windows with their folders and files under a
//! name typed into the field; opening brings them back as windows, the
//! first one into this window if it is empty. Files that are open already
//! stay where they are.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use iced::widget::operation;
use iced::{Task, window};

use strax_app::locale::{tr, trf};
use strax_app::restore::session_plans;
use strax_core::{
    NamedSession, WindowState, session_file_name, session_name, write_file_atomically,
};

use super::folder_view::Focus;
use super::quick_open::{FIELD, QuickOpenView, Source};
use super::workspace::Window;
use super::{App, Message};

/// A saved session as the card lists it.
#[derive(Debug, Clone)]
pub struct SavedSession {
    pub name: String,
    /// "2 windows · 7 files"
    pub detail: String,
}

impl App {
    /// Menu › Open session … (`saving` false) or Save session … (true):
    /// the card with the saved sessions, newest first.
    pub(super) fn open_sessions_card(&mut self, id: window::Id, saving: bool) -> Task<Message> {
        self.search_lost_focus(id);
        let saved = self
            .sessions_dir()
            .map(|dir| saved_sessions(&dir))
            .unwrap_or_default();
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        window.chrome.dismiss();
        let mut view = QuickOpenView::listing(Source::Sessions {
            saving,
            saved: saved.clone(),
        });
        view.listing = false;
        view.candidates = Arc::new(saved.into_iter().map(|session| session.name).collect());
        window.folder_view.quick_open = Some(view);
        let focus = Task::batch([operation::focus(FIELD), operation::select_all(FIELD)]);
        Task::batch([focus, self.rank_quick_open(id)])
    }

    /// The card asks for session `name` to be saved or opened.
    pub(super) fn session_chosen(
        &mut self,
        id: window::Id,
        name: &str,
        saving: bool,
    ) -> Task<Message> {
        if let Some(window) = self.window_mut(id) {
            window.folder_view.quick_open = None;
            window.folder_view.focus = Focus::Text;
        }
        let said = if saving {
            self.save_session(name)
        } else {
            return self.open_session(id, name);
        };
        self.tell_tab(id, said);
        Task::none()
    }

    /// Saves the open windows as session `name`; what to tell the user.
    fn save_session(&mut self, name: &str) -> String {
        let name = name.trim();
        let file_name = match session_file_name(name) {
            Ok(file_name) => file_name,
            Err(error) => return trf("Not saved: {}", &[&error]),
        };
        let Some(dir) = self.sessions_dir() else {
            return tr("Not saved: no data folder was found.").into();
        };
        let windows: Vec<WindowState> = self
            .windows
            .iter()
            .map(|(_, window)| window.state())
            .collect();
        let session = NamedSession::of(&windows);
        if session.windows.is_empty() {
            return tr("Not saved: no tab has a file and no window a folder.").into();
        }
        let file = dir.join(file_name);
        let written = std::fs::create_dir_all(&dir)
            .and_then(|()| write_file_atomically(&file, session.to_toml().as_bytes()));
        match written {
            Ok(()) => trf("Saved the session “{}”: {}.", &[&name, &counted(&session)]),
            Err(error) => trf("Not saved: {}: {}", &[&file.display(), &error]),
        }
    }

    /// Opens session `name`: its windows, without the files open already.
    fn open_session(&mut self, id: window::Id, name: &str) -> Task<Message> {
        let session = self
            .sessions_dir()
            .and_then(|dir| session_file_name(name).ok().map(|file| dir.join(file)))
            .ok_or_else(|| tr("no data folder was found").to_string())
            .and_then(|file| {
                std::fs::read_to_string(&file)
                    .map_err(|error| format!("{}: {error}", file.display()))
            })
            .map(|text| NamedSession::parse(&text).0);
        let session = match session {
            Ok(session) => session,
            Err(error) => {
                self.tell_tab(
                    id,
                    trf("The session “{}” cannot be read: {}", &[&name, &error]),
                );
                return Task::none();
            }
        };
        let open: Vec<PathBuf> = self
            .windows
            .iter()
            .flat_map(|(_, window)| window.tabs.iter())
            .filter_map(|(_, tab)| tab.path.clone())
            .collect();
        let mut plans = session_plans(&session, &open).into_iter();
        let mut tasks = Vec::new();
        let empty = self.window(id).is_some_and(is_empty);
        if empty && let Some(first) = plans.next() {
            let tree = first.folder.is_some() && first.file_tree_open;
            let (planned, active) = Window::planned(first);
            if let Some(window) = self.window_mut(id) {
                window.tabs = planned.tabs;
                window.folder = planned.folder;
                window.file_tree_open = planned.file_tree_open;
                window.split = None;
            }
            tasks.push(self.load_tab(id, active));
            if tree {
                tasks.push(self.folder_changed(id));
            }
        }
        let mut opened = usize::from(empty);
        for plan in plans {
            let tree = plan.folder.is_some() && plan.file_tree_open;
            let (new, task) = self.open_window(plan);
            tasks.push(task);
            if tree {
                tasks.push(self.folder_changed(new));
            }
            opened += 1;
        }
        if opened == 0 {
            self.tell_tab(
                id,
                trf("Everything of the session “{}” is open already.", &[&name]),
            );
        }
        Task::batch(tasks)
    }

    /// The folder of the saved sessions.
    fn sessions_dir(&self) -> Option<PathBuf> {
        self.folders.as_ref().map(|folders| folders.sessions_dir())
    }

    /// Tells the user something about the active tab of window `id`.
    fn tell_tab(&mut self, id: window::Id, message: String) {
        if let Some(tab) = self
            .window_mut(id)
            .and_then(|window| window.tabs.active_mut())
        {
            tab.notice = Some(message);
        }
    }
}

/// Whether a window holds nothing worth keeping: no folder and only empty
/// new tabs.
fn is_empty(window: &Window) -> bool {
    window.folder.is_none() && window.state().tabs.is_empty()
}

/// The sessions saved in `dir`, newest first, with what each holds.
fn saved_sessions(dir: &Path) -> Vec<SavedSession> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<(std::time::SystemTime, SavedSession)> = entries
        .flatten()
        .filter_map(|entry| {
            let name = session_name(entry.file_name().to_str()?)?;
            let modified = entry.metadata().and_then(|meta| meta.modified()).ok()?;
            let text = std::fs::read_to_string(entry.path()).ok()?;
            let detail = counted(&NamedSession::parse(&text).0);
            Some((modified, SavedSession { name, detail }))
        })
        .collect();
    found.sort_by_key(|(modified, _)| std::cmp::Reverse(*modified));
    found.into_iter().map(|(_, session)| session).collect()
}

/// "1 window · 3 files"
fn counted(session: &NamedSession) -> String {
    let windows = session.windows.len();
    let files = session.files();
    let windows = if windows == 1 {
        tr("1 window").to_string()
    } else {
        trf("{} windows", &[&windows])
    };
    let files = if files == 1 {
        tr("1 file").to_string()
    } else {
        trf("{} files", &[&files])
    };
    format!("{windows} · {files}")
}
