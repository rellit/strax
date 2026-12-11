//! Word completion in the editor (GOAL.md, M26): after three letters of a
//! word, or with Ctrl+Space, a list of words of the text opens below the
//! cursor. Up and Down choose, Enter or Tab take the word, Esc closes;
//! everything else closes it as soon as the text or the cursors change.

use iced::{Task, window};

use strax_core::{Command, Motion};

use super::workspace::Tab;
use super::{App, Message};

/// The list as it is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletionList {
    pub words: Vec<String>,
    /// How many characters before the cursor the words complete.
    pub prefix_len: usize,
    pub selected: usize,
    /// `Document::revision` the list was made for; another one means the
    /// text or the cursors changed and the list is gone.
    pub revision: u64,
}

/// How many letters open the list without Ctrl+Space.
const LETTERS: usize = 3;

/// What an edit means for the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    /// A letter of a word: the list opens or narrows.
    Letter,
    /// Backspace: an open list widens.
    Backspace,
    Other,
}

impl Trigger {
    pub fn of(command: &Command) -> Self {
        match command {
            Command::InsertText(text)
                if text.chars().all(|ch| ch.is_alphanumeric() || ch == '_') =>
            {
                Trigger::Letter
            }
            Command::Backspace => Trigger::Backspace,
            _ => Trigger::Other,
        }
    }
}

impl App {
    /// The open list of window `id`, if it still fits the text. Only the
    /// editor of a tab has one, not a side of a comparison.
    pub(super) fn completion(&self, id: window::Id) -> Option<&CompletionList> {
        let tab = self.window(id)?.active()?;
        let document = tab.document()?;
        tab.completion
            .as_ref()
            .filter(|list| list.revision == document.revision())
    }

    /// Keys for an open list: Up and Down choose, Enter and Tab take the
    /// word, Esc closes. `None` lets the key edit as usual.
    pub(super) fn completion_key(
        &mut self,
        id: window::Id,
        command: &Command,
    ) -> Option<Task<Message>> {
        let list = self.completion(id)?.clone();
        let tab = self.editor_tab_mut(id)?;
        match command {
            Command::Move {
                motion: motion @ (Motion::Up | Motion::Down),
                extend: false,
            } => {
                let last = list.words.len() - 1;
                let selected = match motion {
                    Motion::Up if list.selected == 0 => last,
                    Motion::Up => list.selected - 1,
                    _ if list.selected == last => 0,
                    _ => list.selected + 1,
                };
                tab.completion = Some(CompletionList { selected, ..list });
            }
            Command::Newline | Command::Tab => {
                tab.completion = None;
                let word = list.words[list.selected].clone();
                self.edit(id, Command::CompleteWord(word));
            }
            Command::SingleCursor => tab.completion = None,
            _ => return None,
        }
        Some(Task::none())
    }

    /// After an edit: letters open or narrow the list, Backspace widens
    /// an open one, anything else leaves it to close.
    pub(super) fn follow_completion(&mut self, id: window::Id, trigger: Trigger) {
        let open = self.completion(id).is_some();
        let letters = match trigger {
            Trigger::Letter if open => 1,
            Trigger::Letter if self.settings.word_completion => LETTERS,
            Trigger::Backspace if open => 1,
            _ => return,
        };
        self.show_completion(id, letters);
    }

    /// Ctrl+Space: the list for the word at the cursor, from one letter on.
    pub(super) fn open_completion(&mut self, id: window::Id) {
        self.show_completion(id, 1);
    }

    /// The active tab of window `id`, which keys edit unless it compares.
    fn editor_tab_mut(&mut self, id: window::Id) -> Option<&mut Tab> {
        let window = self.window_mut(id)?;
        let active = window.tabs.active_id()?;
        window.tabs.get_mut(active)
    }

    fn show_completion(&mut self, id: window::Id, letters: usize) {
        let Some(tab) = self.editor_tab_mut(id) else {
            return;
        };
        let Some(document) = tab.document().filter(|document| !document.is_read_only()) else {
            return;
        };
        let revision = document.revision();
        tab.completion = document
            .word_completion(letters)
            .map(|completion| CompletionList {
                prefix_len: completion.prefix.chars().count(),
                words: completion.words,
                selected: 0,
                revision,
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_and_underscores_open_the_list_and_other_keys_do_not() {
        assert_eq!(
            Trigger::of(&Command::InsertText("ä".into())),
            Trigger::Letter
        );
        assert_eq!(
            Trigger::of(&Command::InsertText("_".into())),
            Trigger::Letter
        );
        assert_eq!(
            Trigger::of(&Command::InsertText(" ".into())),
            Trigger::Other
        );
        assert_eq!(Trigger::of(&Command::Backspace), Trigger::Backspace);
    }
}
