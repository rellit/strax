//! Files on a server in the window (GOAL.md, M22): opening `ssh://` names,
//! sending a saved copy back to the server, and forgetting the copy when
//! its tab closes. Fetching happens in the loader (`strax_app::loader`).
//!
//! A save marks the copy as unsent and queues the tab; [`App::sync_sends`]
//! starts the sending after the message, one at a time per tab. A tab whose
//! copy did not arrive counts as unsaved, so closing it asks first.

use std::path::PathBuf;

use iced::futures::channel::oneshot;
use iced::{Task, window};

use strax_app::locale::{tr, trf};
use strax_app::sftp::{RemoteFolders, Sftp};
use strax_app::tabs::TabId;
use strax_core::SshPath;

use super::workspace::{Content, Tab};
use super::{App, Message};

/// Where a tab's copy of a server file stands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Sending {
    /// Nothing to send.
    #[default]
    Idle,
    /// Saved; sending starts after this message.
    Queued,
    /// On its way; `again` when it was saved once more meanwhile.
    Underway { again: bool },
    /// The last sending failed; the copy is kept until a save gets through.
    Failed,
}

/// The answer of a sending thread.
#[derive(Debug, Clone)]
pub struct Sent {
    window: window::Id,
    tab: TabId,
    file: SshPath,
    result: Result<(), String>,
}

impl App {
    /// The folders of the copies, if Strax has a data folder.
    fn remote_folders(&self) -> Option<RemoteFolders> {
        self.remote_folders.clone()
    }

    /// The folder a tab's file is in, as the header and the status bar name
    /// it: the folder's name, or server and folder for a server file, in
    /// the header (`short`) with only the last folder.
    pub(super) fn folder_label(&self, tab: &Tab, short: bool) -> Option<String> {
        let path = tab.path.as_deref()?;
        if let Some(file) = self
            .remote_folders
            .as_ref()
            .and_then(|folders| folders.file_of(path))
        {
            return Some(if short {
                file.short_folder_label()
            } else {
                file.folder_label()
            });
        }
        let name = path.parent()?.file_name()?;
        Some(name.to_string_lossy().into_owned())
    }

    /// A tab of a server file from the start: it waits for the first frame
    /// and says meanwhile what it waits for.
    pub(super) fn wait_for_server(&mut self, id: window::Id, tab_id: TabId) {
        let folders = self.remote_folders.clone();
        let Some(tab) = self.tab_mut(id, tab_id) else {
            return;
        };
        tab.content = Content::Waiting;
        if let Some(file) = folders.and_then(|folders| folders.file_of(tab.path.as_ref()?)) {
            tab.notice = Some(fetching_notice(&file));
        }
        self.remote_waiting.push((id, tab_id));
    }

    /// After the first frame: fetches the server files of the start.
    pub(super) fn fetch_waiting_remote(&mut self) -> Task<Message> {
        let waiting = std::mem::take(&mut self.remote_waiting);
        Task::batch(
            waiting
                .into_iter()
                .map(|(id, tab_id)| self.load_tab(id, tab_id)),
        )
    }

    /// Opens a file on a server by its name, as a tab of its copy.
    pub(super) fn open_remote(&mut self, id: window::Id, file: &SshPath) -> Task<Message> {
        let Some(folders) = self.remote_folders() else {
            self.notice =
                Some(tr("Files on a server need a data folder, and Strax has none.").into());
            return Task::none();
        };
        self.open_files(id, vec![folders.copy_of(file)])
    }

    /// After a save to `path`: the copy of a server file goes back. Marks
    /// it unsent first, so it is not fetched over until it arrived.
    pub(super) fn queue_send(&mut self, id: window::Id, tab_id: TabId, path: Option<&PathBuf>) {
        let Some(folders) = self.remote_folders() else {
            return;
        };
        let Some(file) = path.and_then(|path| folders.file_of(path)) else {
            return;
        };
        let marked = folders.mark_unsent(&file);
        let Some(tab) = self.tab_mut(id, tab_id) else {
            return;
        };
        if let Err(error) = marked {
            tab.notice = Some(trf(
                "Saved here; the note that it still has to go to {} was not written: {}",
                &[&file.host(), &error],
            ));
        }
        tab.sending = match tab.sending {
            Sending::Underway { .. } => Sending::Underway { again: true },
            _ => Sending::Queued,
        };
    }

    /// Starts sending the copies of tabs that were saved.
    pub(super) fn sync_sends(&mut self) -> Task<Message> {
        let Some(folders) = self.remote_folders() else {
            return Task::none();
        };
        let mut tasks = Vec::new();
        for (id, window) in &mut self.windows {
            for (tab_id, tab) in window.tabs.iter_mut() {
                if tab.sending == Sending::Queued
                    && let Some(task) = start_sending(*id, tab_id, tab, &folders)
                {
                    tasks.push(task);
                }
            }
        }
        Task::batch(tasks)
    }

    /// A tab closes: its copy is sent if a save waits for it, and forgotten
    /// once nothing of it is left to send.
    pub(super) fn closing_remote_tab(
        &mut self,
        id: window::Id,
        tab_id: TabId,
        tab: &mut Tab,
    ) -> Task<Message> {
        let Some(folders) = self.remote_folders() else {
            return Task::none();
        };
        let Some(file) = tab.path.as_ref().and_then(|path| folders.file_of(path)) else {
            return Task::none();
        };
        match tab.sending {
            Sending::Queued => start_sending(id, tab_id, tab, &folders).unwrap_or_else(Task::none),
            Sending::Underway { .. } => Task::none(),
            Sending::Idle | Sending::Failed => {
                if !tab.is_dirty() {
                    folders.forget(&file);
                }
                Task::none()
            }
        }
    }

    pub(super) fn on_sent(&mut self, sent: Sent) -> Task<Message> {
        let Some(folders) = self.remote_folders() else {
            return Task::none();
        };
        let Some(tab) = self.tab_mut(sent.window, sent.tab) else {
            // The tab closed meanwhile; the copy goes once it arrived.
            if sent.result.is_ok() {
                folders.mark_sent(&sent.file);
                if self.find_open(&folders.copy_of(&sent.file)).is_none() {
                    folders.forget(&sent.file);
                }
            }
            return Task::none();
        };
        let again = matches!(tab.sending, Sending::Underway { again: true });
        match (sent.result, again) {
            (_, true) => {
                tab.sending = Sending::Queued;
            }
            (Ok(()), false) => {
                folders.mark_sent(&sent.file);
                tab.sending = Sending::Idle;
                tab.notice = None;
            }
            (Err(reason), false) => {
                tab.sending = Sending::Failed;
                tab.notice = Some(trf(
                    "Saved here, but not on {}: {} Save again to send it.",
                    &[&sent.file.host(), &reason],
                ));
            }
        }
        Task::none()
    }
}

/// What a tab shows while its file comes from the server.
pub(super) fn fetching_notice(file: &SshPath) -> String {
    trf("Fetching {} from {} …", &[&file.file_name(), &file.host()])
}

/// Sends a tab's copy on a thread of its own.
fn start_sending(
    id: window::Id,
    tab_id: TabId,
    tab: &mut Tab,
    folders: &RemoteFolders,
) -> Option<Task<Message>> {
    let copy = tab.path.clone()?;
    let file = folders.file_of(&copy)?;
    tab.sending = Sending::Underway { again: false };
    tab.notice = Some(trf("Sending to {} …", &[&file.host()]));
    let (sender, receiver) = oneshot::channel();
    let spawned = std::thread::Builder::new()
        .name("strax-sftp-send".into())
        .spawn(move || {
            let result = Sftp::find().and_then(|sftp| sftp.send(&copy, &file));
            // The app may have quit meanwhile; the mark keeps the copy.
            let _ = sender.send(Sent {
                window: id,
                tab: tab_id,
                file,
                result,
            });
        });
    if let Err(error) = spawned {
        tab.sending = Sending::Failed;
        tab.notice = Some(trf("Not sent: {}", &[&error]));
        return None;
    }
    Some(Task::perform(receiver, Result::ok).and_then(|sent| Task::done(Message::Sent(sent))))
}
