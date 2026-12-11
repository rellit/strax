//! The folder of a window (Menu › Open folder) and the three ways to work
//! with it: the file tree beside the text, quick open (Ctrl+P) and find in
//! files (Ctrl+Shift+F). This module keeps their state per window and
//! decides where keys go while one of them has the focus; the parts live
//! in `file_tree`, `quick_open` and `find_in_files`.
//!
//! Nothing of this runs before the first frame: a tree restored with the
//! session is read, and its folders watched, only after it.

use std::path::PathBuf;
use std::thread;

use iced::futures::channel::oneshot;
use iced::keyboard::{Key, key::Named};
use iced::{Task, window};

use strax_app::keymap::{self, Action, KeyPress, NamedKey};
use strax_app::tabs::TabId;
use strax_core::{Document, SearchQuery, Selection};

use super::file_tree::{TreeEvent, TreeView};
use super::find_in_files::{FindEvent, FindView};
use super::keys::KeyInput;
use super::quick_open::{FileListing, QuickOpenEvent, QuickOpenView};
use super::{App, Message, WindowEvent};
use crate::key_event;

/// What has the keyboard besides the chrome and the fields.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Focus {
    #[default]
    Text,
    Tree,
    /// The card of find in files: its field or its result list.
    Find,
    /// The terminal of the active tab.
    Terminal,
}

/// The folder parts of one window.
#[derive(Debug, Default)]
pub struct FolderView {
    pub focus: Focus,
    /// The file tree, from the first time it is shown for the folder.
    pub tree: Option<TreeView>,
    pub quick_open: Option<QuickOpenView>,
    /// The files of the folder for quick open.
    pub files: FileListing,
    pub find: Option<FindView>,
    /// What find in files searched for last; it is offered again.
    pub find_query: SearchQuery,
    /// The folder chosen in the card of find in files; without one it
    /// searches the window's folder (see `App::find_root`).
    pub find_root: Option<PathBuf>,
    /// A place to select once its tab has loaded.
    pub pending_spot: Option<(TabId, Spot)>,
}

impl FolderView {
    /// Whether the editor gets the keys: nothing else has the focus.
    pub fn editor_takes_keys(&self) -> bool {
        self.quick_open.is_none() && self.focus == Focus::Text
    }
}

/// A range of text to select: a match of find in files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spot {
    /// 0-based.
    pub line: usize,
    /// Char column, 0-based.
    pub column: usize,
    /// Length in chars.
    pub len: usize,
}

impl Spot {
    /// Selects the spot in `document`; the view follows the cursor there.
    pub fn select_in(self, document: &mut Document) {
        let start = document.line_to_char(self.line) + self.column;
        document.set_selections(vec![Selection {
            anchor: start,
            head: start + self.len,
            goal_column: None,
        }]);
    }
}

/// What the folder parts of a window report.
#[derive(Debug, Clone)]
pub enum FolderEvent {
    /// A press in the text, the tree or the card of find in files.
    Focus(Focus),
    Tree(TreeEvent),
    QuickOpen(QuickOpenEvent),
    Find(FindEvent),
}

impl FolderEvent {
    /// Whether the session may have to be written; results arriving from
    /// threads and scrolling change nothing it keeps.
    pub fn changes_state(&self) -> bool {
        match self {
            FolderEvent::Focus(_) => false,
            FolderEvent::Tree(event) => event.changes_state(),
            FolderEvent::QuickOpen(event) => event.changes_state(),
            FolderEvent::Find(event) => event.changes_state(),
        }
    }
}

/// A key for the list that has the focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListKey {
    Up,
    Down,
    PageUp,
    PageDown,
    Home,
    End,
    Left,
    Right,
    Enter,
}

/// The message for a folder event of window `id`.
pub fn message(id: window::Id, event: FolderEvent) -> Message {
    Message::Window(id, WindowEvent::Folder(event))
}

/// Runs `work` on a thread of its own and ends with its result; without a
/// thread nothing happens.
pub fn on_thread<T: Send + 'static>(
    name: &str,
    work: impl FnOnce() -> T + Send + 'static,
) -> Task<T> {
    let (sender, receiver) = oneshot::channel();
    let spawned = thread::Builder::new().name(name.into()).spawn(move || {
        let _ = sender.send(work());
    });
    match spawned {
        Ok(_) => Task::perform(receiver, Result::ok).and_then(Task::done),
        Err(_) => Task::none(),
    }
}

impl App {
    pub(super) fn on_folder_event(&mut self, id: window::Id, event: FolderEvent) -> Task<Message> {
        match event {
            FolderEvent::Focus(focus) => {
                if focus != Focus::Text {
                    self.search_lost_focus(id);
                }
                if let Some(window) = self.window_mut(id) {
                    window.folder_view.focus = focus;
                }
                Task::none()
            }
            FolderEvent::Tree(event) => self.on_tree_event(id, event),
            FolderEvent::QuickOpen(event) => self.on_quick_open_event(id, event),
            FolderEvent::Find(event) => self.on_find_event(id, event),
        }
    }

    /// After the first frame: the trees the session left open are read.
    pub(super) fn start_folders(&mut self) -> Task<Message> {
        let open: Vec<window::Id> = self
            .windows
            .iter()
            .filter(|(_, window)| window.folder.is_some() && window.file_tree_open)
            .map(|(id, _)| *id)
            .collect();
        Task::batch(open.into_iter().map(|id| self.show_tree(id)))
    }

    /// The window has a new folder: tree, file list and search start over;
    /// the tree is shown.
    pub(super) fn folder_changed(&mut self, id: window::Id) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        let view = &mut window.folder_view;
        view.files.cancel();
        if let Some(find) = &view.find {
            find.cancel();
        }
        let find_query = std::mem::take(&mut view.find_query);
        *view = FolderView {
            find_query,
            ..FolderView::default()
        };
        window.file_tree_open = true;
        if self.started {
            self.show_tree(id)
        } else {
            Task::none()
        }
    }

    /// Esc: closes quick open, gives the keyboard back to the text, or
    /// closes find in files. Returns whether it did something.
    pub(super) fn folder_escape(&mut self, id: window::Id) -> bool {
        let Some(window) = self.window_mut(id) else {
            return false;
        };
        let view = &mut window.folder_view;
        if view.quick_open.take().is_some() {
            return true;
        }
        match view.focus {
            Focus::Tree => {
                view.focus = Focus::Text;
                true
            }
            Focus::Find | Focus::Text | Focus::Terminal => self.close_find_in_files(id),
        }
    }

    /// A key that neither the editor nor a field took, while a folder part
    /// has the focus: list keys move in its list, shortcuts work as in the
    /// text. `None` when the key is not for the folder parts.
    pub(super) fn folder_key(&mut self, id: window::Id, input: &KeyInput) -> Option<Task<Message>> {
        let view = &self.window(id)?.folder_view;
        if view.editor_takes_keys() {
            return None;
        }
        let modifiers = input.modifiers;
        let plain = !modifiers.control() && !modifiers.alt() && !modifiers.logo();
        if plain && let Some(key) = list_key(&input.key) {
            return Some(if view.quick_open.is_some() {
                self.quick_open_key(id, key)
            } else {
                match view.focus {
                    Focus::Tree => self.tree_key(id, key),
                    Focus::Find => self.find_key(id, key),
                    Focus::Text | Focus::Terminal => Task::none(),
                }
            });
        }
        // The editor does not see the keys now, so its shortcuts are
        // taken here; editing keys are not for the text while it has no
        // focus.
        match keymap::action(&key_press(input), 1)? {
            Action::Edit(_) => None,
            action => Some(self.on_action(id, action)),
        }
    }
}

fn list_key(key: &Key) -> Option<ListKey> {
    let Key::Named(named) = key else {
        return None;
    };
    Some(match named {
        Named::ArrowUp => ListKey::Up,
        Named::ArrowDown => ListKey::Down,
        Named::PageUp => ListKey::PageUp,
        Named::PageDown => ListKey::PageDown,
        Named::Home => ListKey::Home,
        Named::End => ListKey::End,
        Named::ArrowLeft => ListKey::Left,
        Named::ArrowRight => ListKey::Right,
        Named::Enter => ListKey::Enter,
        _ => return None,
    })
}

/// The key as the keymap reads it, for shortcuts: no text.
fn key_press(input: &KeyInput) -> KeyPress<'static> {
    let named = match &input.key {
        Key::Named(Named::Tab) => Some(NamedKey::Tab),
        Key::Named(Named::PageUp) => Some(NamedKey::PageUp),
        Key::Named(Named::PageDown) => Some(NamedKey::PageDown),
        Key::Named(Named::F3) => Some(NamedKey::F3),
        // Free for own shortcuts (`key_bindings`).
        Key::Named(
            named @ (Named::F1
            | Named::F4
            | Named::F5
            | Named::F6
            | Named::F8
            | Named::F9
            | Named::F10
            | Named::F11
            | Named::F12
            | Named::Insert),
        ) => key_event::named_key(*named),
        _ => None,
    };
    KeyPress {
        named,
        latin: input.latin,
        modifiers: keymap::Modifiers {
            shift: input.modifiers.shift(),
            control: input.modifiers.control(),
            alt: input.modifiers.alt(),
            logo: input.modifiers.logo(),
        },
        text: None,
    }
}
