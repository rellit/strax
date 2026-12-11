//! Opening and saving: the system dialogs (asynchronous, so the window
//! keeps drawing), tabs for files without duplicates, and the settings file
//! as a tab.

use std::path::{Path, PathBuf};

use iced::{Task, window};
use rfd::AsyncFileDialog;

use strax_app::loader::{LoadRequest, load, new_document};
use strax_app::locale::{tr, trf};
use strax_app::tabs::TabId;
use strax_app::{paths, recovery, settings_file};
use strax_core::{Document, SaveError};

use super::file_watch::DiskStamp;
use super::workspace::{Content, Prompt, Question, Tab};
use super::{App, Message, hex};

impl App {
    /// Saves a tab to its file, or to `path` (Save As). Asks for a file
    /// name when it has none and before replacing invalid bytes. With
    /// `then_close` the tab closes after saving. Bytes changed in the hex
    /// editor are saved as they are ([`App::save_hex`]).
    pub(super) fn save(
        &mut self,
        id: window::Id,
        tab: TabId,
        path: Option<PathBuf>,
        then_close: bool,
    ) -> Task<Message> {
        let save_as = path.is_some();
        if self
            .tab_mut(id, tab)
            .is_some_and(|tab| hex::saves_bytes(tab, save_as))
        {
            return self.save_hex(id, tab, path, then_close);
        }
        self.load_now(id, tab);
        if path.is_none() && self.changed_on_disk(id, tab) {
            if let Some(window) = self.window_mut(id) {
                window.prompt = Some(Prompt {
                    tab,
                    question: Question::OverwriteChanged { then_close },
                    text: tr(
                        "The file changed on disk since it was opened. Save over those changes?",
                    )
                    .into(),
                });
            }
            return Task::none();
        }
        let Some(document) = self.tab_mut(id, tab).and_then(Tab::document_mut) else {
            return Task::none();
        };
        let saved = match &path {
            Some(path) => document.save_as(path),
            None => document.save(),
        };
        match saved {
            Ok(()) => {
                self.after_save(id, tab);
                if then_close {
                    let close = self.close_tab(id, tab);
                    Task::batch([close, self.continue_closing(id)])
                } else {
                    Task::none()
                }
            }
            Err(SaveError::NoPath) => self.save_as_dialog(id, tab, then_close),
            Err(error @ SaveError::LossyDecode { .. }) => {
                if let Some(window) = self.window_mut(id) {
                    window.prompt = Some(Prompt {
                        tab,
                        question: Question::SaveLossy { path, then_close },
                        text: trf("Not saved yet: {}. Save anyway?", &[&error]),
                    });
                }
                Task::none()
            }
            Err(error) => {
                if let Some(window) = self.window_mut(id) {
                    window.closing = false;
                    if let Some(tab) = window.tabs.get_mut(tab) {
                        tab.notice = Some(trf("Not saved: {}", &[&error]));
                    }
                }
                Task::none()
            }
        }
    }

    /// Whether someone else changed the tab's file since the tab read or
    /// wrote it: a change the watcher missed (a network drive) or one the
    /// user chose to keep their text over. A file that is gone is no
    /// change; saving writes it again.
    fn changed_on_disk(&mut self, id: window::Id, tab: TabId) -> bool {
        let Some(tab) = self.tab_mut(id, tab) else {
            return false;
        };
        let Some(path) = tab.document().and_then(Document::path) else {
            return false;
        };
        match (tab.disk, DiskStamp::of(path)) {
            (Some(known), Some(now)) => known != now,
            _ => false,
        }
    }

    /// The file name may have changed; the file is now a recent one, and
    /// the settings apply at once when it was settings.toml.
    fn after_save(&mut self, id: window::Id, tab: TabId) {
        let path = self
            .tab_mut(id, tab)
            .and_then(|tab| tab.document())
            .and_then(|document| document.path())
            .map(paths::identity);
        self.saved_to(id, tab, path);
    }

    /// A tab was saved to the file `path` (an identity).
    pub(super) fn saved_to(&mut self, id: window::Id, tab: TabId, path: Option<PathBuf>) {
        self.queue_send(id, tab, path.as_ref());
        let settings_file = self.folders.as_ref().map(|folders| folders.settings_file());
        let Some(tab) = self.tab_mut(id, tab) else {
            return;
        };
        tab.notice = None;
        tab.path = path;
        let Some(path) = tab.path.clone() else {
            return;
        };
        tab.disk = DiskStamp::of(&path);
        let is_settings = settings_file.is_some_and(|file| paths::identity(&file) == path);
        self.session.remember_file(path);
        if is_settings {
            self.reload_settings();
        }
    }

    /// Asks where to save a tab.
    pub(super) fn save_as_dialog(
        &mut self,
        id: window::Id,
        tab: TabId,
        then_close: bool,
    ) -> Task<Message> {
        let folder = self.window(id).and_then(|window| window.folder.clone());
        let Some(current) = self.tab_mut(id, tab) else {
            return Task::none();
        };
        let path = current.path.clone();
        let name = path
            .as_deref()
            .map_or_else(|| format!("{}.txt", tr("Untitled")), paths::label);
        let mut dialog = AsyncFileDialog::new()
            .set_title(tr("Save As"))
            .set_file_name(name);
        if let Some(directory) = path.as_deref().and_then(Path::parent).or(folder.as_deref()) {
            dialog = dialog.set_directory(directory);
        }
        window::run(id, move |handle| dialog.set_parent(handle).save_file()).then(move |chosen| {
            Task::perform(chosen, move |file| Message::SavePathPicked {
                window: id,
                tab,
                path: file.map(|file| file.path().to_path_buf()),
                then_close,
            })
        })
    }

    pub(super) fn on_save_path(
        &mut self,
        id: window::Id,
        tab: TabId,
        path: Option<PathBuf>,
        then_close: bool,
    ) -> Task<Message> {
        match path {
            Some(path) => self.save(id, tab, Some(path), then_close),
            None => {
                // Cancelled: a closing window stays open.
                if let Some(window) = self.window_mut(id) {
                    window.closing = false;
                }
                Task::none()
            }
        }
    }

    /// Ctrl+O: files to open in this window.
    pub(super) fn open_dialog(&mut self, id: window::Id) -> Task<Message> {
        let mut dialog = AsyncFileDialog::new().set_title(tr("Open"));
        if let Some(directory) = self.dialog_folder(id) {
            dialog = dialog.set_directory(directory);
        }
        window::run(id, move |handle| dialog.set_parent(handle).pick_files()).then(move |chosen| {
            Task::perform(chosen, move |files| Message::FilesPicked {
                window: id,
                files: files
                    .unwrap_or_default()
                    .iter()
                    .map(|file| file.path().to_path_buf())
                    .collect(),
            })
        })
    }

    /// Open Folder: the folder of this window, shown in the file tree.
    pub(super) fn folder_dialog(&mut self, id: window::Id) -> Task<Message> {
        let mut dialog = AsyncFileDialog::new().set_title(tr("Open Folder"));
        if let Some(directory) = self.dialog_folder(id) {
            dialog = dialog.set_directory(directory);
        }
        window::run(id, move |handle| dialog.set_parent(handle).pick_folder()).then(move |chosen| {
            Task::perform(chosen, move |folder| Message::FolderPicked {
                window: id,
                folder: folder.map(|folder| folder.path().to_path_buf()),
            })
        })
    }

    pub(super) fn on_folder_picked(
        &mut self,
        id: window::Id,
        folder: Option<PathBuf>,
    ) -> Task<Message> {
        let Some(folder) = folder else {
            return Task::none();
        };
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        window.folder = Some(paths::identity(&folder));
        self.folder_changed(id)
    }

    /// Opens files as tabs of a window. A file that is open anywhere is
    /// shown where it is; the last file ends up active. An empty new tab
    /// that was active gives way.
    pub(super) fn open_files(&mut self, id: window::Id, files: Vec<PathBuf>) -> Task<Message> {
        let mut shown = None;
        let mut added = None;
        for file in files {
            let identity = paths::identity(&file);
            self.session.remember_file(identity.clone());
            if let Some(found) = self.find_open(&identity) {
                shown = Some(found);
                continue;
            }
            let Some(window) = self.window_mut(id) else {
                return Task::none();
            };
            let tab = window.tabs.push(Tab::for_file(identity));
            added = Some(tab);
            shown = Some((id, tab));
        }
        if let Some(tab) = added {
            self.replace_pristine(id, tab);
        }
        shown.map_or_else(Task::none, |(window, tab)| self.show(window, tab))
    }

    /// The window and tab where a file (an identity) is open.
    pub(super) fn find_open(&self, path: &Path) -> Option<(window::Id, TabId)> {
        self.windows.iter().find_map(|(id, window)| {
            window
                .tabs
                .find(|tab| tab.path.as_deref() == Some(path))
                .map(|tab| (*id, tab))
        })
    }

    /// Removes the active tab of a window if it is empty and unchanged, for
    /// `replacement` that was just added there.
    pub(super) fn replace_pristine(&mut self, id: window::Id, replacement: TabId) {
        let Some(window) = self.window_mut(id) else {
            return;
        };
        let Some(active) = window.tabs.active_id() else {
            return;
        };
        if active != replacement && window.active().is_some_and(Tab::is_pristine) {
            window.tabs.remove(active);
        }
    }

    /// Ctrl+N: an empty tab.
    pub(super) fn new_tab(&mut self, id: window::Id) -> Task<Message> {
        let document = new_document(&self.settings);
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        let tab = window.tabs.push(Tab::with_document(document));
        self.show(id, tab)
    }

    /// "Edit settings.toml" in the settings dialog: the file as a tab,
    /// written from the template first if it does not exist. Saving it
    /// applies it.
    pub(super) fn open_settings(&mut self, id: window::Id) -> Task<Message> {
        let Some(file) = self.folders.as_ref().map(|folders| folders.settings_file()) else {
            self.notice = Some(tr("No configuration folder found for settings.toml").into());
            return Task::none();
        };
        if let Err(error) = settings_file::create_if_missing(&file) {
            self.notice = Some(format!("{} cannot be created: {error}", file.display()));
            return Task::none();
        }
        let open = self.open_files(id, vec![file]);
        let watch = if self.started {
            self.watch_settings()
        } else {
            Task::none()
        };
        Task::batch([open, watch])
    }

    /// Loads a tab right here when it is still waiting or loading, so it can
    /// be saved at once.
    pub(super) fn load_now(&mut self, id: window::Id, tab: TabId) {
        let recovery_dir = self.folders.as_ref().map(|folders| folders.recovery_dir());
        let settings = self.settings.clone();
        let Some(tab) = self.tab_mut(id, tab) else {
            return;
        };
        if !matches!(tab.content, Content::Waiting | Content::Loading) {
            return;
        }
        let request = LoadRequest {
            path: tab.path.clone(),
            encoding: tab.restored.encoding.clone(),
            backup: tab.backup.as_ref().and_then(|name| {
                recovery_dir
                    .as_ref()
                    .and_then(|folder| recovery::path_of(folder, name))
            }),
            cursor: tab.restored.cursor,
            read_only: tab.restored.read_only,
            // Right here, on the thread of the window: no network.
            remote: None,
        };
        tab.content = Content::Loading;
        tab.accept(load(&request, &settings));
    }

    /// Where the dialogs start: the folder of the active file, else the
    /// window's folder.
    pub(super) fn dialog_folder(&self, id: window::Id) -> Option<PathBuf> {
        let window = self.window(id)?;
        window
            .active()
            .and_then(|tab| tab.path.as_deref())
            .and_then(Path::parent)
            .map(Path::to_path_buf)
            .or_else(|| window.folder.clone())
    }
}
