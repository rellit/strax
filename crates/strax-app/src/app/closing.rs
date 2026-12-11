//! Closing tabs and windows, and quitting.
//!
//! Closing a tab with unsaved changes asks first. Closing the last window
//! quits without asking: unsaved tabs stay in recovery copies and come back
//! at the next start (hot exit). Closing another window asks about each of
//! its unsaved tabs, because they would leave the session with it; so does
//! the last window when `restore_session` is off.

use iced::{Task, window};

use strax_app::loader::new_document;
use strax_app::locale::{tr, trf};
use strax_app::restore::worth_keeping;
use strax_app::tabs::{ClosedTab, TabId};

use super::file_watch::DiskStamp;
use super::workspace::{Answer, Content, Prompt, Question, Tab};
use super::{App, Message};

impl App {
    pub(super) fn on_close_requested(&mut self, id: window::Id) -> Task<Message> {
        if self.quitting {
            return Task::none();
        }
        if self.windows.len() <= 1 && self.settings.restore_session {
            return self.request_quit();
        }
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        if window.prompt.is_some() {
            return window::gain_focus(id);
        }
        window.closing = true;
        self.continue_closing(id)
    }

    /// Asks about the next unsaved tab of a closing window, or closes it.
    pub(super) fn continue_closing(&mut self, id: window::Id) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        if !window.closing || window.prompt.is_some() {
            return Task::none();
        }
        let unsaved = window
            .tabs
            .iter()
            .find(|(_, tab)| needs_answer(tab))
            .map(|(tab, _)| tab);
        match unsaved {
            Some(tab) => {
                window.tabs.activate(tab);
                window.prompt = save_before_close(window.tabs.get(tab), tab);
                self.load_tab(id, tab)
            }
            None => window::close(id),
        }
    }

    pub(super) fn on_window_closed(&mut self, id: window::Id) -> Task<Message> {
        self.windows.retain(|(window, _)| *window != id);
        self.forget_acks(id);
        if self.focused == Some(id) {
            self.focused = None;
        }
        if self.windows.is_empty() && !self.quitting {
            // Closed by the system, not through a close request.
            return self.quit();
        }
        Task::none()
    }

    /// Hot exit: keeps every unsaved tab in a recovery copy, writes the
    /// session and quits. Bytes changed in a hex editor are kept as the
    /// tab's text where they can be; [`App::request_quit`] asks about the
    /// others first.
    pub(super) fn quit(&mut self) -> Task<Message> {
        // Quitting without asking (the system closed the last window):
        // what cannot become text is lost.
        let _lost = self.hex_left_for_exit();
        self.quitting = true;
        self.persist_before_exit();
        self.stop_background();
        self.stop_theme_watch();
        self.run_after_quit();
        iced::exit()
    }

    /// Closes a tab; with unsaved changes only after asking.
    pub(super) fn request_close_tab(&mut self, id: window::Id, tab: TabId) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        if window.prompt.is_some() {
            return Task::none();
        }
        if !window.tabs.get(tab).is_some_and(needs_answer) {
            return self.close_tab(id, tab);
        }
        window.tabs.activate(tab);
        window.prompt = save_before_close(window.tabs.get(tab), tab);
        self.load_tab(id, tab)
    }

    /// Closes a tab without asking; its unsaved changes are dropped. The
    /// tab can be reopened with Ctrl+Shift+T.
    pub(super) fn close_tab(&mut self, id: window::Id, tab: TabId) -> Task<Message> {
        let settings = self.settings.clone();
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        let Some((index, mut closed)) = window.tabs.remove(tab) else {
            return Task::none();
        };
        let mut state = closed.state();
        state.backup = None;
        if worth_keeping(&state) {
            window.tabs.push_closed(ClosedTab { index, state });
        }
        if window.tabs.is_empty() && !window.closing {
            let new = window
                .tabs
                .push(Tab::with_document(new_document(&settings)));
            window.tabs.activate(new);
        }
        let active = window.tabs.active_id();
        let send = self.closing_remote_tab(id, tab, &mut closed);
        if let Some(name) = closed.backup {
            self.remove_backup(name);
        }
        let load = active.map_or_else(Task::none, |active| self.load_tab(id, active));
        Task::batch([send, load])
    }

    /// Ctrl+Shift+T: the most recently closed tab, where it was, with its
    /// cursor and scroll position.
    pub(super) fn reopen_closed(&mut self, id: window::Id) -> Task<Message> {
        let Some(closed) = self
            .window_mut(id)
            .and_then(|window| window.tabs.pop_closed())
        else {
            return Task::none();
        };
        if let Some((window, tab)) = closed
            .state
            .path
            .as_deref()
            .and_then(|path| self.find_open(path))
        {
            return self.show(window, tab);
        }
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        let tab = window
            .tabs
            .insert(closed.index, Tab::restored(closed.state));
        self.replace_pristine(id, tab);
        self.show(id, tab)
    }

    /// The answer to the question of a window.
    pub(super) fn answer(&mut self, id: window::Id, answer: Answer) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        let Some(prompt) = window.prompt.take() else {
            return Task::none();
        };
        match (prompt.question, answer) {
            (_, Answer::Cancel) => {
                window.closing = false;
                Task::none()
            }
            (Question::SaveBeforeClose, Answer::Save) => self.save(id, prompt.tab, None, true),
            (Question::SaveHex { then }, Answer::Save | Answer::Discard) => {
                self.answer_save_hex(id, prompt.tab, then, answer == Answer::Save)
            }
            (Question::SaveBeforeClose, Answer::Discard) => {
                let close = self.close_tab(id, prompt.tab);
                Task::batch([close, self.continue_closing(id)])
            }
            (Question::ChangedOnDisk, Answer::Reload) => {
                self.reload_from_disk(id, prompt.tab);
                Task::none()
            }
            // The stamp was taken when asking; the tab keeps its text.
            (Question::ChangedOnDisk, Answer::Keep) => Task::none(),
            (Question::OverwriteChanged { then_close }, Answer::SaveAnyway) => {
                if let Some(tab) = self.tab_mut(id, prompt.tab) {
                    tab.disk = tab.path.as_deref().and_then(DiskStamp::of);
                }
                self.save(id, prompt.tab, None, then_close)
            }
            (Question::SaveLossy { path, then_close }, Answer::SaveAnyway) => {
                if let Some(document) = self.tab_mut(id, prompt.tab).and_then(Tab::document_mut) {
                    document.allow_lossy_save();
                }
                self.save(id, prompt.tab, path, then_close)
            }
            (question, _) => {
                // An answer the question does not offer; ask again.
                if let Some(window) = self.window_mut(id) {
                    window.prompt = Some(Prompt { question, ..prompt });
                }
                Task::none()
            }
        }
    }
}

/// Whether closing the tab loses something: unsaved changes, loaded or
/// waiting in a recovery copy, or bytes changed in the hex editor. A tab
/// that cannot be shown as text has no other changes.
fn needs_answer(tab: &Tab) -> bool {
    tab.hex_dirty() || (tab.is_dirty() && !matches!(tab.content, Content::Unavailable(_)))
}

fn save_before_close(tab: Option<&Tab>, id: TabId) -> Option<Prompt> {
    let label = tab.map_or_else(|| tr("Untitled").to_string(), Tab::label);
    Some(Prompt {
        tab: id,
        question: Question::SaveBeforeClose,
        text: trf("Save the changes to {}?", &[&label]),
    })
}
