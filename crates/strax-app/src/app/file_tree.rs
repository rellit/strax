//! The file tree column (docs/DESIGN.md, "Dateibaum"): the folder of the
//! window beside the text, on the side opposite the tabs (left when they
//! are at the top). A folder is read on a thread when it is expanded; the
//! folders shown are watched for changes, each without its subfolders,
//! from the moment the tree is shown until it is hidden.
//!
//! A click on a folder or Enter on it expands or collapses it; a click on
//! a file or Enter on it opens it and gives the keyboard to the text.
//! Ctrl+B shows the tree with the keyboard in it, or hides it; Esc gives
//! the keyboard back to the text.

use std::cell::Cell;
use std::collections::BTreeSet;
use std::io;
use std::path::PathBuf;
use std::time::Duration;

use iced::font::Weight;
use iced::futures::channel::mpsc;
use iced::widget::{Column, Space, button, column, container, responsive, row, text};
use iced::{Alignment, Element, Length, Task, window};
use notify::event::ModifyKind;
use notify::{EventKind, RecursiveMode, Watcher};

use strax_app::file_tree::{FileTree, ReadState, Row, RowKind, TreeAction, TreeKey};
use strax_app::icons::Icon;
use strax_app::locale::{tr, trf};
use strax_app::paths;
use strax_core::{FileState, FolderEntry, GitStatus, TabPosition, folder_entries};

use super::background::after;
use super::folder_view::{self, Focus, FolderEvent, ListKey, on_thread};
use super::git::TreeGit;
use super::list_card::{self, ROW_HEIGHT, RowLook};
use super::look::{self, Look};
use super::tab_bar::COLUMN_WIDTH;
use super::workspace::Window;
use super::{App, Message, WindowEvent};
use crate::focus_area::FocusArea;
use crate::icon::icon;

/// Changes on disk are read after this much quiet: a checkout or a build
/// changes many files at once.
const SETTLE: Duration = Duration::from_millis(150);
/// Indentation per level.
const INDENT: f32 = 14.0;
const CHEVRON: f32 = 16.0;

/// The tree of a window's folder and what watches it.
pub struct TreeView {
    pub tree: FileTree,
    watcher: Option<FolderWatcher>,
    /// Shown folders that changed on disk, read again once it is quiet.
    changed: BTreeSet<PathBuf>,
    settling: bool,
    /// Something changed since the status was read; at the next quiet
    /// moment it is read again.
    touched: bool,
    /// Git's own folder changed: the last commit may be another one.
    git_touched: bool,
    /// How many rows fit, noted while drawing.
    rows_shown: Cell<usize>,
    /// What Git says about the files.
    pub git: TreeGit,
}

impl std::fmt::Debug for TreeView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TreeView")
            .field("root", &self.tree.root())
            .field("rows", &self.tree.rows().len())
            .field("watching", &self.watcher.as_ref().map(|w| w.watched.len()))
            .finish()
    }
}

impl TreeView {
    fn new(root: PathBuf) -> Self {
        Self {
            tree: FileTree::new(root),
            watcher: None,
            changed: BTreeSet::new(),
            settling: false,
            touched: false,
            git_touched: false,
            rows_shown: Cell::new(1),
            git: TreeGit::unread(),
        }
    }

    fn page(&self) -> usize {
        self.rows_shown.get().max(1)
    }

    /// Watches the folders shown now and Git's own folder, and no others.
    pub(super) fn follow_shown(&mut self) {
        if let Some(watcher) = &mut self.watcher {
            let mut folders = self.tree.shown_folders();
            folders.extend(self.git.git_folder.clone());
            watcher.follow(folders);
        }
    }
}

/// A watcher on the shown folders, each without its subfolders.
struct FolderWatcher {
    watcher: notify::RecommendedWatcher,
    watched: Vec<PathBuf>,
}

impl FolderWatcher {
    /// A watcher that reports changed paths to window `id`.
    fn start(id: window::Id) -> Option<(Self, Task<Message>)> {
        let (sender, receiver) = mpsc::unbounded();
        let watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
            let Ok(event) = event else {
                return;
            };
            if matches!(event.kind, EventKind::Access(_)) {
                return;
            }
            let entries = changes_entries(event.kind);
            for path in event.paths {
                let _ = sender.unbounded_send((path, entries));
            }
        })
        .ok()?;
        // The stream ends when the watcher is dropped with its sender.
        let task = Task::run(receiver, move |(path, entries)| {
            tree_message(id, TreeEvent::Changed { path, entries })
        });
        Some((
            Self {
                watcher,
                watched: Vec::new(),
            },
            task,
        ))
    }

    fn follow(&mut self, folders: Vec<PathBuf>) {
        for gone in self
            .watched
            .iter()
            .filter(|folder| !folders.contains(folder))
        {
            // A folder that was deleted is no longer watched anyway.
            let _ = self.watcher.unwatch(gone);
        }
        for added in folders
            .iter()
            .filter(|folder| !self.watched.contains(folder))
        {
            // A folder that cannot be watched is read when it is expanded
            // again; nothing else to do.
            let _ = self.watcher.watch(added, RecursiveMode::NonRecursive);
        }
        self.watched = folders;
    }
}

/// Whether an event can change the entries of a folder: files written or
/// read change nothing the tree shows.
fn changes_entries(kind: EventKind) -> bool {
    !matches!(
        kind,
        EventKind::Access(_) | EventKind::Modify(ModifyKind::Data(_) | ModifyKind::Metadata(_))
    )
}

/// The colour of a file Git knows as changed, new or deleted.
fn state_color(state: FileState, look: Look) -> iced::Color {
    match state {
        FileState::Modified | FileState::Renamed => look.changed_mark,
        FileState::Added | FileState::Untracked => look.added_mark,
        FileState::Deleted | FileState::Conflicted => look.removed_mark,
    }
}

/// What the tree column reports.
#[derive(Debug, Clone)]
pub enum TreeEvent {
    Click(usize),
    /// Rows to scroll; negative is up.
    Scroll(isize),
    Close,
    /// A folder was read.
    Read {
        root: PathBuf,
        folder: PathBuf,
        entries: Result<Vec<FolderEntry>, String>,
    },
    /// Something changed on disk at this path; `entries` when files or
    /// folders came or went, not only their content.
    Changed {
        path: PathBuf,
        entries: bool,
    },
    /// It is quiet on disk: the changed folders are read.
    Settled,
}

impl TreeEvent {
    /// Whether the session may have to be written: tabs opened, the tree
    /// hidden.
    pub fn changes_state(&self) -> bool {
        matches!(self, TreeEvent::Click(_) | TreeEvent::Close)
    }
}

fn tree_message(id: window::Id, event: TreeEvent) -> Message {
    folder_view::message(id, FolderEvent::Tree(event))
}

fn tree_event(event: TreeEvent) -> WindowEvent {
    WindowEvent::Folder(FolderEvent::Tree(event))
}

/// Reads `folder` of the tree of `root` on a thread.
fn read_folder(id: window::Id, root: PathBuf, folder: PathBuf) -> Task<Message> {
    let target = folder.clone();
    on_thread("folder", move || {
        folder_entries(&target).map_err(|error| error.to_string())
    })
    .map(move |entries| {
        tree_message(
            id,
            TreeEvent::Read {
                root: root.clone(),
                folder: folder.clone(),
                entries,
            },
        )
    })
}

impl App {
    /// Shows the tree of the window's folder: the first time its root is
    /// read, later the folders shown are read again. The shown folders are
    /// watched from now on.
    pub(super) fn show_tree(&mut self, id: window::Id) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        let Some(root) = window.folder.clone() else {
            return Task::none();
        };
        window.file_tree_open = true;
        let view = &mut window.folder_view;
        if view
            .tree
            .as_ref()
            .is_none_or(|tree| tree.tree.root() != root)
        {
            view.tree = Some(TreeView::new(root.clone()));
        }
        let Some(tree) = view.tree.as_mut() else {
            return Task::none();
        };
        let reads: Vec<PathBuf> = match tree.tree.read_root() {
            Some(read) => vec![read],
            None => tree
                .tree
                .shown_folders()
                .iter()
                .filter_map(|folder| tree.tree.reread(folder))
                .collect(),
        };
        let mut tasks: Vec<Task<Message>> = reads
            .into_iter()
            .map(|folder| read_folder(id, root.clone(), folder))
            .collect();
        if tree.watcher.is_none()
            && let Some((watcher, task)) = FolderWatcher::start(id)
        {
            tree.watcher = Some(watcher);
            tasks.push(task);
        }
        tree.follow_shown();
        Task::batch(tasks)
    }

    /// Hides the tree; it keeps its open folders but is not watched.
    fn hide_tree(&mut self, id: window::Id) {
        let Some(window) = self.window_mut(id) else {
            return;
        };
        window.file_tree_open = false;
        let view = &mut window.folder_view;
        if let Some(tree) = &mut view.tree {
            tree.watcher = None;
            tree.changed.clear();
        }
        if view.focus == Focus::Tree {
            view.focus = Focus::Text;
        }
    }

    /// Ctrl+B and View › File tree: shows the tree with the keyboard in
    /// it, or hides it. Without a folder it asks for one.
    pub(super) fn toggle_tree(&mut self, id: window::Id) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        if window.folder.is_none() {
            return self.folder_dialog(id);
        }
        let task = if window.file_tree_open {
            self.hide_tree(id);
            Task::none()
        } else {
            window.folder_view.focus = Focus::Tree;
            self.search_lost_focus(id);
            self.show_tree(id)
        };
        Task::batch([task, self.schedule_persist()])
    }

    pub(super) fn on_tree_event(&mut self, id: window::Id, event: TreeEvent) -> Task<Message> {
        if let TreeEvent::Close = event {
            self.hide_tree(id);
            return Task::none();
        }
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        let view = &mut window.folder_view;
        let Some(tree) = view.tree.as_mut() else {
            return Task::none();
        };
        match event {
            TreeEvent::Click(row) => {
                view.focus = Focus::Tree;
                let action = tree.tree.click(row);
                tree.follow_shown();
                self.tree_action(id, action)
            }
            TreeEvent::Scroll(rows) => {
                let total = tree.tree.rows().len();
                let page = tree.page();
                tree.tree.scroll.scroll(rows, page, total);
                Task::none()
            }
            TreeEvent::Read {
                root,
                folder,
                entries,
            } => {
                if tree.tree.root() == root {
                    tree.tree
                        .apply_listing(&folder, entries.map_err(io::Error::other));
                    tree.follow_shown();
                }
                Task::none()
            }
            TreeEvent::Changed { path, entries } => {
                if tree.watcher.is_none() {
                    return Task::none();
                }
                let in_git = tree
                    .git
                    .git_folder
                    .as_ref()
                    .is_some_and(|folder| path.starts_with(folder));
                if in_git {
                    tree.git_touched = true;
                } else if entries && let Some(folder) = tree.tree.reread_for_change(&path) {
                    tree.changed.insert(folder);
                }
                tree.touched = true;
                if std::mem::replace(&mut tree.settling, true) {
                    return Task::none();
                }
                after(SETTLE).map(move |()| tree_message(id, TreeEvent::Settled))
            }
            TreeEvent::Settled => {
                tree.settling = false;
                if std::mem::take(&mut tree.touched) {
                    tree.git.mark_stale();
                }
                let commit_may_have_changed = std::mem::take(&mut tree.git_touched);
                let root = tree.tree.root().to_path_buf();
                let changed = std::mem::take(&mut tree.changed);
                if commit_may_have_changed {
                    self.git_may_have_changed(id);
                }
                Task::batch(
                    changed
                        .into_iter()
                        .map(|folder| read_folder(id, root.clone(), folder)),
                )
            }
            TreeEvent::Close => Task::none(),
        }
    }

    /// Up, Down, Page Up, Page Down, Home, End, Left, Right and Enter while
    /// the tree has the focus.
    pub(super) fn tree_key(&mut self, id: window::Id, key: ListKey) -> Task<Message> {
        let Some(tree) = self
            .window_mut(id)
            .and_then(|window| window.folder_view.tree.as_mut())
        else {
            return Task::none();
        };
        let key = match key {
            ListKey::Up => TreeKey::Up,
            ListKey::Down => TreeKey::Down,
            ListKey::PageUp => TreeKey::PageUp,
            ListKey::PageDown => TreeKey::PageDown,
            ListKey::Home => TreeKey::Home,
            ListKey::End => TreeKey::End,
            ListKey::Left => TreeKey::Left,
            ListKey::Right => TreeKey::Right,
            ListKey::Enter => TreeKey::Enter,
        };
        let page = tree.page();
        let action = tree.tree.key(key, page);
        tree.follow_shown();
        self.tree_action(id, action)
    }

    /// Reads an expanded folder, or opens a file and gives the keyboard to
    /// the text.
    fn tree_action(&mut self, id: window::Id, action: TreeAction) -> Task<Message> {
        match action {
            TreeAction::Nothing => Task::none(),
            TreeAction::Read(folder) => {
                let root = self
                    .window(id)
                    .and_then(|window| window.folder_view.tree.as_ref())
                    .map(|tree| tree.tree.root().to_path_buf());
                root.map_or_else(Task::none, |root| read_folder(id, root, folder))
            }
            TreeAction::Open(file) => {
                if let Some(window) = self.window_mut(id) {
                    window.folder_view.focus = Focus::Text;
                }
                self.open_files(id, vec![file])
            }
        }
    }

    /// The tree column on `side`, if it is shown there: the side opposite
    /// the tabs, left when they are at the top.
    pub(super) fn file_tree_column<'a>(
        &'a self,
        window: &'a Window,
        side: TabPosition,
        look: Look,
    ) -> Element<'a, WindowEvent> {
        let tree_side = if self.settings.tab_position == TabPosition::Left {
            TabPosition::Right
        } else {
            TabPosition::Left
        };
        let Some(folder) = window.folder.as_deref() else {
            return Space::new().into();
        };
        if side != tree_side || !window.file_tree_open || !self.fonts_ready {
            return Space::new().into();
        }
        let view = &window.folder_view;
        let focused = view.focus == Focus::Tree;
        let body = match &view.tree {
            None => list_card::note(tr("Reading …"), look),
            Some(tree) => tree_body(tree, focused, look),
        };
        let content = column![header(&paths::label(folder), look), body]
            .spacing(4)
            .height(Length::Fill);
        let column = container(content)
            .width(COLUMN_WIDTH)
            .height(Length::Fill)
            .padding([10, 8])
            .style(move |_| look.fill(look.chrome));
        let column = FocusArea::new(column)
            .on_press((!focused).then_some(WindowEvent::Folder(FolderEvent::Focus(Focus::Tree))));
        let line = container(Space::new())
            .width(1)
            .height(Length::Fill)
            .style(move |_| look.fill(look.border));
        if side == TabPosition::Left {
            row![column, line].into()
        } else {
            row![line, column].into()
        }
    }
}

/// The name of the folder and the button that hides the tree.
fn header<'a>(name: &str, look: Look) -> Element<'a, WindowEvent> {
    let close = button(container(icon(Icon::Close, 16.0, look.text_muted)).center(Length::Fill))
        .width(28)
        .height(28)
        .padding(0)
        .on_press(tree_event(TreeEvent::Close))
        .style(move |_, status| look.flat_button(status, 8.0, false, false));
    row![
        text(name.to_string())
            .font(look.weight(Weight::Semibold))
            .size(look::TEXT_UI)
            .color(look.text)
            .wrapping(text::Wrapping::None)
            .width(Length::Fill),
        close,
    ]
    .height(ROW_HEIGHT)
    .padding([0, 0])
    .spacing(4)
    .align_y(Alignment::Center)
    .into()
}

/// The rows of the tree, or why there are none.
fn tree_body(tree: &TreeView, focused: bool, look: Look) -> Element<'_, WindowEvent> {
    let rows = tree.tree.rows();
    if rows.is_empty() {
        return list_card::note(
            match tree.tree.root_state() {
                ReadState::Failed(reason) => trf("Cannot read the folder: {}", &[reason]),
                ReadState::Read => tr("The folder is empty.").into(),
                ReadState::Unread | ReadState::Reading => tr("Reading …").into(),
            },
            look,
        );
    }
    let selected = tree.tree.selected();
    let scroll = tree.tree.scroll;
    let shown = &tree.rows_shown;
    let git = tree.git.status.as_ref();
    let list = responsive(move |size| {
        let visible = ((size.height / ROW_HEIGHT).floor() as usize).max(1);
        shown.set(visible);
        let range = scroll.range(visible, rows.len());
        let list = Column::with_children(range.clone().map(|index| {
            let row_look = match (selected == Some(index), focused) {
                (false, _) => RowLook::Plain,
                (true, true) => RowLook::Selected,
                (true, false) => RowLook::SelectedQuiet,
            };
            tree_row(&rows[index], index, row_look, git, look)
        }))
        .width(Length::Fill);
        row![list, list_card::position_marker(range, rows.len(), look)]
            .spacing(2)
            .into()
    });
    list_card::wheel(list, |rows| tree_event(TreeEvent::Scroll(rows)))
}

fn tree_row<'a>(
    row: &'a Row,
    index: usize,
    row_look: RowLook,
    git: Option<&GitStatus>,
    look: Look,
) -> Element<'a, WindowEvent> {
    let indent = Space::new().width(row.depth as f32 * INDENT);
    let (marker, font, color): (Element<'a, WindowEvent>, _, _) = match row.kind {
        RowKind::Folder {
            expanded,
            unreadable,
        } => (
            icon(
                if expanded {
                    Icon::ChevronDown
                } else {
                    Icon::ChevronRight
                },
                CHEVRON,
                look.text_muted,
            ),
            look.weight(Weight::Medium),
            if unreadable {
                look.text_muted
            } else {
                look.text
            },
        ),
        RowKind::File => (Space::new().width(CHEVRON).into(), look.font, look.text),
    };
    // The name keeps its colour; the letter carries the state, so it does
    // not hang on the colour alone.
    let mark = match (row.kind, git) {
        (_, None) => None,
        (RowKind::File, Some(git)) => git
            .file(&row.path)
            .map(|state| (state.letter(), state_color(state, look))),
        (RowKind::Folder { .. }, Some(git)) => git
            .folder_changed(&row.path)
            .then_some(('•', look.changed_mark)),
    };
    let name = text(&row.name)
        .font(font)
        .size(look::TEXT_UI)
        .color(color)
        .wrapping(text::Wrapping::None);
    let mut content = row![indent, marker, name]
        .spacing(6)
        .align_y(Alignment::Center);
    if let Some((letter, mark_color)) = mark {
        content = content.push(Space::new().width(Length::Fill)).push(
            text(letter.to_string())
                .font(look.weight(Weight::Semibold))
                .size(look::TEXT_UI)
                .color(mark_color),
        );
    }
    list_card::row(content, row_look, tree_event(TreeEvent::Click(index)), look)
}
