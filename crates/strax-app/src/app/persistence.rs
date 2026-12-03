//! Hot exit: unsaved text goes into recovery copies a moment after it
//! changed, and the session file follows whenever something changed. Both
//! are written on the background writer; quitting writes what is still
//! outstanding and waits briefly for it.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use iced::Task;

use strax_app::folders::Folders;
use strax_app::persist::{Job, Persister};
use strax_app::recovery;
use strax_core::Settings;

use super::background::after;
use super::workspace::{Content, Tab};
use super::{App, Message};

/// How long after activity the session and recovery copies are written.
const TICK: Duration = Duration::from_secs(2);
/// Large documents are copied less often: one more second per this many
/// characters, up to [`LONGEST_DELAY`].
const CHARS_PER_SECOND_OF_DELAY: usize = 4 << 20;
const LONGEST_DELAY: Duration = Duration::from_secs(60);
/// How long quitting waits for the writer.
const EXIT_WAIT: Duration = Duration::from_secs(5);

/// The writer and what it last wrote.
#[derive(Debug)]
pub struct Persistence {
    /// `None` while measuring start-up or without a data folder.
    persister: Option<Persister>,
    tick_pending: bool,
    /// The session text last handed to the writer.
    written: Option<String>,
    /// Whether recovery copies nobody refers to may be deleted: only when
    /// this is the one instance (two instances share the data folder).
    sweep: bool,
}

impl Persistence {
    pub fn new(
        folders: Option<&Folders>,
        settings: &Settings,
        session_damaged: bool,
        bench: bool,
    ) -> Self {
        let persister = folders
            .filter(|_| !bench)
            .map(|folders| Persister::new(folders.session_file(), folders.recovery_dir()));
        Self {
            persister,
            tick_pending: false,
            written: None,
            sweep: settings.single_instance && !session_damaged,
        }
    }
}

/// How long a changed document may wait for its recovery copy.
fn backup_delay(chars: usize) -> Duration {
    let extra = Duration::from_secs((chars / CHARS_PER_SECOND_OF_DELAY) as u64);
    (TICK + extra).min(LONGEST_DELAY)
}

impl App {
    /// Makes sure a tick follows activity.
    pub(super) fn schedule_persist(&mut self) -> Task<Message> {
        let persistence = &mut self.persistence;
        if persistence.persister.is_none() || persistence.tick_pending || self.quitting {
            return Task::none();
        }
        persistence.tick_pending = true;
        after(TICK).map(|()| Message::PersistTick)
    }

    pub(super) fn on_persist_tick(&mut self) -> Task<Message> {
        self.persistence.tick_pending = false;
        if self.quitting {
            return Task::none();
        }
        let next = self.write_backups(false);
        self.write_session();
        self.take_persist_error();
        match next {
            Some(wait) => {
                self.persistence.tick_pending = true;
                after(wait).map(|()| Message::PersistTick)
            }
            None => Task::none(),
        }
    }

    /// Before quitting: every outstanding recovery copy and the session.
    pub(super) fn persist_before_exit(&mut self) {
        self.write_backups(true);
        self.write_session();
        if let Some(persister) = &mut self.persistence.persister
            && !persister.flush(EXIT_WAIT)
        {
            eprintln!("{}: the session was not written in time", crate::BIN_NAME);
        }
    }

    /// Deletes the recovery copy of a tab that was closed or saved.
    pub(super) fn remove_backup(&mut self, name: String) {
        if let Some(persister) = &mut self.persistence.persister {
            persister.send(Job::RemoveBackup { name });
        }
    }

    /// Writes the recovery copies that are due (all outdated ones with
    /// `all`) and deletes those of documents that are saved again. Returns
    /// how long until the next one is due.
    fn write_backups(&mut self, all: bool) -> Option<Duration> {
        let persister = self.persistence.persister.as_mut()?;
        let now = Instant::now();
        let mut next: Option<Duration> = None;
        for (_, window) in &mut self.windows {
            for (_, tab) in window.tabs.iter_mut() {
                if let Some(wait) = back_up(persister, tab, now, all) {
                    next = Some(next.map_or(wait, |next| next.min(wait)));
                }
            }
        }
        next
    }

    fn write_session(&mut self) {
        let mut session = self.session.clone();
        session.windows = self
            .windows
            .iter()
            .map(|(_, window)| window.state())
            .collect();
        let text = session.to_toml();
        let persistence = &mut self.persistence;
        let Some(persister) = &mut persistence.persister else {
            return;
        };
        if persistence.written.as_ref() == Some(&text) {
            return;
        }
        let keep: HashSet<String> = session
            .windows
            .iter()
            .flat_map(|window| &window.tabs)
            .filter_map(|tab| tab.backup.clone())
            .collect();
        persister.send(Job::Session {
            text: text.clone(),
            keep,
            sweep: persistence.sweep,
        });
        persistence.written = Some(text);
    }

    fn take_persist_error(&mut self) {
        if let Some(error) = self
            .persistence
            .persister
            .as_ref()
            .and_then(Persister::take_error)
        {
            self.notice = Some(error);
        }
    }
}

/// Keeps one tab's recovery copy up to date. Returns how long until its
/// copy is due when it is not yet.
fn back_up(persister: &mut Persister, tab: &mut Tab, now: Instant, all: bool) -> Option<Duration> {
    let Content::Ready(document) = &tab.content else {
        return None;
    };
    if !document.is_dirty() {
        if let Some(name) = tab.backup.take() {
            persister.send(Job::RemoveBackup { name });
        }
        tab.backup_revision = None;
        tab.changed_since = None;
        return None;
    }
    let revision = document.text_revision();
    if tab.backup_revision == Some(revision) {
        return None;
    }
    let delay = backup_delay(document.len_chars());
    let waited = tab
        .changed_since
        .map_or(delay, |since| now.saturating_duration_since(since));
    if !all && waited < delay {
        return Some(delay - waited);
    }
    let name = tab.backup.get_or_insert_with(recovery::new_name).clone();
    persister.send(Job::Backup {
        name,
        text: document.text_snapshot(),
    });
    tab.backup_revision = Some(revision);
    tab.changed_since = None;
    None
}
