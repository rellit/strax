//! Quick open (Ctrl+P, Menu › Quick open): a card at the top of the window
//! with a field and the files that match what is typed, best first. With a
//! folder these are the files below it, listed on a thread each time quick
//! open opens (the last list stays usable meanwhile); without a folder the
//! recent files. Up, Down, Page Up and Page Down move the selection; Enter
//! or a click opens the file; Esc or a click beside the card closes it.
//! The function list (`function_list.rs`) shows the definitions of the
//! active file in the same card.

use std::cell::Cell;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use iced::font::Weight;
use iced::widget::operation;
use iced::widget::{
    Column, Space, column, container, mouse_area, opaque, responsive, row, stack, text, text_input,
};
use iced::{Alignment, Element, Length, Padding, Task, window};

use strax_app::locale::{tr, trf};
use strax_app::quick_open::{
    CHOICE_LIMIT, Choice, FILE_LIMIT, QuickOpen, choices, definition_choices, indices_of,
    paths_below,
};
use strax_app::tabs::TabId;
use strax_core::{Definition, DefinitionKind, SshPath, list_files};

use super::folder_view::{self, Focus, FolderEvent, ListKey, on_thread};
use super::function_list::{DEFINITION_LIMIT, Definitions};
use super::list_card::{self, ROW_HEIGHT, RowLook};
use super::look::{self, Look};
use super::sessions::SavedSession;
use super::workspace::Window;
use super::{App, Message, WindowEvent};
use crate::search_bar;

/// The field of quick open.
pub const FIELD: &str = "strax-quick-open";
const WIDTH: f32 = 640.0;
/// The most rows shown; fewer when the window is low.
const MOST_ROWS: usize = 12;
/// Distance of the card from the top of the window: just below the header.
const TOP: f32 = look::HEADER_HEIGHT + 6.0;
/// Up to this many candidates are ranked right away, more on a thread.
const RANK_HERE: usize = 2_000;
/// How far a definition inside another is indented in the function list,
/// per level, and the deepest level shown as such.
const INDENT: f32 = 16.0;
const MOST_INDENT: usize = 6;

/// The files of the window's folder for quick open.
#[derive(Debug, Default)]
pub struct FileListing {
    /// The last complete list, and whether it stopped at the limit.
    files: Option<(Arc<Vec<String>>, bool)>,
    /// The listing that runs, to stop it.
    running: Option<Arc<AtomicBool>>,
}

impl FileListing {
    /// Stops a listing that runs.
    pub fn cancel(&self) {
        if let Some(cancel) = &self.running {
            cancel.store(true, Ordering::Relaxed);
        }
    }
}

/// Where the choices offered come from.
#[derive(Debug)]
pub(super) enum Source {
    /// Paths below this folder.
    Folder(PathBuf),
    /// The recent files; the candidates are these paths as text.
    Recent(Vec<PathBuf>),
    /// The definitions of a tab: the function list.
    Definitions(Definitions),
    /// The saved sessions, to open one or to save under a typed name
    /// (`sessions.rs`).
    Sessions {
        saving: bool,
        saved: Vec<SavedSession>,
    },
}

/// An open quick open.
#[derive(Debug)]
pub struct QuickOpenView {
    pub state: QuickOpen,
    pub(super) source: Source,
    pub(super) candidates: Arc<Vec<String>>,
    /// Offered first while nothing is typed: the recent files.
    preferred: Arc<Vec<String>>,
    /// The files of the folder are being listed, or the definitions found.
    pub(super) listing: bool,
    /// The folder has more files than are listed.
    truncated: bool,
    rows_shown: Cell<usize>,
}

impl QuickOpenView {
    /// A card for `source` whose candidates are still coming.
    pub(super) fn listing(source: Source) -> Self {
        QuickOpenView {
            state: QuickOpen::default(),
            source,
            candidates: Arc::default(),
            preferred: Arc::default(),
            listing: true,
            truncated: false,
            rows_shown: Cell::new(MOST_ROWS),
        }
    }

    /// Takes the choices ranked for query number `generation`; in the
    /// function list with nothing typed, the definition at the cursor is
    /// selected.
    fn accept(&mut self, generation: u64, choices: Vec<Choice>) -> bool {
        if !self.state.accept(generation, choices) {
            return false;
        }
        if let Source::Definitions(definitions) = &self.source
            && let Some(row) = definitions.at_cursor
            && self.state.query().trim().is_empty()
        {
            self.state.select_shown(row, self.page());
        }
        true
    }

    fn page(&self) -> usize {
        self.rows_shown.get().max(1)
    }

    /// The files of the folder are there (or there is no folder).
    pub fn has_list(&self) -> bool {
        !self.listing || !self.candidates.is_empty()
    }

    /// The number of files offered from.
    pub fn candidate_count(&self) -> usize {
        self.candidates.len()
    }
}

/// What quick open reports.
#[derive(Debug, Clone)]
pub enum QuickOpenEvent {
    Query(String),
    /// Enter in the field.
    Submit,
    /// A click on a row.
    Choose(usize),
    /// Rows to scroll; negative is up.
    Scroll(isize),
    Close,
    /// The files of `root` were listed.
    Listed {
        root: PathBuf,
        files: Arc<Vec<String>>,
        truncated: bool,
        cancelled: bool,
    },
    /// The files for query number `generation`.
    Ranked {
        generation: u64,
        choices: Vec<Choice>,
    },
    /// The definitions of `tab` for the function list.
    Defined {
        tab: TabId,
        found: Vec<Definition>,
    },
}

impl QuickOpenEvent {
    /// Whether the session may have to be written: a file was opened.
    pub fn changes_state(&self) -> bool {
        matches!(self, QuickOpenEvent::Submit | QuickOpenEvent::Choose(_))
    }
}

pub(super) fn quick_message(id: window::Id, event: QuickOpenEvent) -> Message {
    folder_view::message(id, FolderEvent::QuickOpen(event))
}

fn quick_event(event: QuickOpenEvent) -> WindowEvent {
    WindowEvent::Folder(FolderEvent::QuickOpen(event))
}

/// Lists the files below `root` on a thread.
fn list_folder(id: window::Id, root: PathBuf, cancel: Arc<AtomicBool>) -> Task<Message> {
    let folder = root.clone();
    on_thread("quick-open-list", move || {
        list_files(&folder, &cancel, FILE_LIMIT)
    })
    .map(move |list| {
        quick_message(
            id,
            QuickOpenEvent::Listed {
                root: root.clone(),
                files: Arc::new(list.files),
                truncated: list.truncated,
                cancelled: list.cancelled,
            },
        )
    })
}

impl App {
    /// Ctrl+P: opens quick open, or puts the keyboard back into its field.
    pub(super) fn open_quick_open(&mut self, id: window::Id) -> Task<Message> {
        self.open_quick_open_with(id, None)
    }

    /// "Open from server …": quick open with `ssh://` typed, the cursor
    /// after it (GOAL.md, M22).
    pub(super) fn open_from_server(&mut self, id: window::Id) -> Task<Message> {
        self.open_quick_open_with(id, Some("ssh://".into()))
    }

    /// Opens quick open, with `query` typed into the field if given.
    fn open_quick_open_with(&mut self, id: window::Id, query: Option<String>) -> Task<Message> {
        let recent = self.session.recent_files.clone();
        self.search_lost_focus(id);
        let focus_field = match &query {
            Some(_) => Task::batch([
                operation::focus(FIELD),
                operation::move_cursor_to_end(FIELD),
            ]),
            None => Task::batch([operation::focus(FIELD), operation::select_all(FIELD)]),
        };
        let copies = self.remote_folders.clone();
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        window.chrome.dismiss();
        // The function list gives way to the files.
        if window.folder_view.quick_open.as_ref().is_some_and(|view| {
            matches!(
                view.source,
                Source::Definitions(_) | Source::Sessions { .. }
            )
        }) {
            window.folder_view.quick_open = None;
        }
        if let Some(view) = window.folder_view.quick_open.as_mut() {
            if let Some(query) = query {
                view.state.set_query(query);
                return Task::batch([focus_field, self.rank_quick_open(id)]);
            }
            return focus_field;
        }
        let folder = window.folder.clone();
        let files = &mut window.folder_view.files;
        let (source, candidates, preferred, truncated, list) = match folder {
            Some(root) => {
                let list = if files.running.is_none() {
                    let cancel = Arc::new(AtomicBool::new(false));
                    files.running = Some(cancel.clone());
                    list_folder(id, root.clone(), cancel)
                } else {
                    Task::none()
                };
                let (known, truncated) = files.files.clone().unwrap_or_default();
                let preferred = paths_below(&root, &recent);
                (Source::Folder(root), known, preferred, truncated, list)
            }
            None => {
                // A copy of a server file shows as the file's name.
                let candidates = recent
                    .iter()
                    .map(|path| {
                        copies
                            .as_ref()
                            .and_then(|copies| copies.file_of(path))
                            .map_or_else(
                                || path.to_string_lossy().into_owned(),
                                |file| file.to_string(),
                            )
                    })
                    .collect();
                (
                    Source::Recent(recent),
                    Arc::new(candidates),
                    Vec::new(),
                    false,
                    Task::none(),
                )
            }
        };
        let mut state = QuickOpen::default();
        if let Some(query) = query {
            state.set_query(query);
        }
        window.folder_view.quick_open = Some(QuickOpenView {
            state,
            listing: files.running.is_some(),
            source,
            candidates,
            preferred: Arc::new(preferred),
            truncated,
            rows_shown: Cell::new(MOST_ROWS),
        });
        let rank = self.rank_quick_open(id);
        Task::batch([focus_field, list, rank])
    }

    /// Ranks the candidates for the current query: right here when there
    /// are few, else on a thread.
    pub(super) fn rank_quick_open(&mut self, id: window::Id) -> Task<Message> {
        let Some(view) = self.quick_open_mut(id) else {
            return Task::none();
        };
        let generation = view.state.generation();
        let query = view.state.query().to_string();
        let candidates = view.candidates.clone();
        let preferred = view.preferred.clone();
        let whole_names = matches!(
            view.source,
            Source::Definitions(_) | Source::Sessions { .. }
        );
        let rank = move || {
            if whole_names {
                return definition_choices(&candidates, &query, DEFINITION_LIMIT);
            }
            let preferred = indices_of(&candidates, &preferred);
            choices(&candidates, &query, &preferred, CHOICE_LIMIT)
        };
        if view.candidates.len() <= RANK_HERE {
            view.accept(generation, rank());
            return self.quick_open_ready(id);
        }
        on_thread("quick-open-rank", rank).map(move |choices| {
            quick_message(
                id,
                QuickOpenEvent::Ranked {
                    generation,
                    choices,
                },
            )
        })
    }

    fn quick_open_mut(&mut self, id: window::Id) -> Option<&mut QuickOpenView> {
        self.window_mut(id)?.folder_view.quick_open.as_mut()
    }

    pub(super) fn on_quick_open_event(
        &mut self,
        id: window::Id,
        event: QuickOpenEvent,
    ) -> Task<Message> {
        match event {
            QuickOpenEvent::Listed {
                root,
                files,
                truncated,
                cancelled,
            } => self.on_listed(id, root, files, truncated, cancelled),
            QuickOpenEvent::Defined { tab, found } => self.on_defined(id, tab, found),
            QuickOpenEvent::Close => {
                if let Some(window) = self.window_mut(id) {
                    window.folder_view.quick_open = None;
                }
                Task::none()
            }
            QuickOpenEvent::Submit => self.open_choice(id, false),
            QuickOpenEvent::Choose(row) => {
                if let Some(view) = self.quick_open_mut(id) {
                    view.state.select(row);
                }
                self.open_choice(id, true)
            }
            QuickOpenEvent::Query(query) => {
                let Some(view) = self.quick_open_mut(id) else {
                    return Task::none();
                };
                view.state.set_query(query);
                self.rank_quick_open(id)
            }
            QuickOpenEvent::Scroll(rows) => {
                if let Some(view) = self.quick_open_mut(id) {
                    let total = view.state.choices().len();
                    let page = view.page();
                    view.state.scroll.scroll(rows, page, total);
                }
                Task::none()
            }
            QuickOpenEvent::Ranked {
                generation,
                choices,
            } => {
                let accepted = self
                    .quick_open_mut(id)
                    .is_some_and(|view| view.accept(generation, choices));
                if accepted {
                    self.quick_open_ready(id)
                } else {
                    Task::none()
                }
            }
        }
    }

    /// The files of the folder arrived: kept for the next time, and ranked
    /// again if quick open is open and they changed.
    fn on_listed(
        &mut self,
        id: window::Id,
        root: PathBuf,
        files: Arc<Vec<String>>,
        truncated: bool,
        cancelled: bool,
    ) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        if window.folder.as_deref() != Some(root.as_path()) {
            return Task::none();
        }
        let view = &mut window.folder_view;
        view.files.running = None;
        let quick_open = view
            .quick_open
            .as_mut()
            .filter(|open| matches!(open.source, Source::Folder(_)));
        if cancelled {
            if let Some(open) = quick_open {
                open.listing = false;
            }
            return Task::none();
        }
        let changed = view
            .files
            .files
            .as_ref()
            .is_none_or(|(known, _)| **known != *files);
        view.files.files = Some((files.clone(), truncated));
        let Some(open) = quick_open else {
            return Task::none();
        };
        open.listing = false;
        open.truncated = truncated;
        if !changed {
            return self.quick_open_ready(id);
        }
        open.candidates = files;
        // Results for the old list are stale now.
        let query = open.state.query().to_string();
        open.state.set_query(query);
        self.rank_quick_open(id)
    }

    /// Opens the selected file and closes quick open. Saving a session,
    /// Enter takes the typed name and a click the clicked one.
    fn open_choice(&mut self, id: window::Id, clicked: bool) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        if let Some(view) = window.folder_view.quick_open.as_ref()
            && let Source::Sessions { saving, .. } = view.source
        {
            let typed = view.state.query().trim().to_string();
            let selected = view
                .state
                .selected_choice()
                .map(|choice| view.candidates[choice.index].clone());
            let name = match (saving && !clicked && !typed.is_empty(), selected) {
                (true, _) => typed,
                (false, Some(selected)) => selected,
                (false, None) => return Task::none(),
            };
            return self.session_chosen(id, &name, saving);
        }
        let Some(view) = window.folder_view.quick_open.take() else {
            return Task::none();
        };
        window.folder_view.focus = Focus::Text;
        if let Ok(file) = SshPath::parse(view.state.query()) {
            return self.open_remote(id, &file);
        }
        let Some(choice) = view.state.selected_choice() else {
            return Task::none();
        };
        let path = match &view.source {
            Source::Folder(root) => root.join(&view.candidates[choice.index]),
            Source::Recent(paths) => paths[choice.index].clone(),
            Source::Definitions(definitions) => {
                if let Some(definition) = definitions.found.get(choice.index) {
                    self.go_to_definition(id, definition);
                }
                return Task::none();
            }
            Source::Sessions { .. } => return Task::none(),
        };
        self.open_files(id, vec![path])
    }

    /// Up, Down, Page Up, Page Down (the field keeps Home, End and Enter).
    pub(super) fn quick_open_key(&mut self, id: window::Id, key: ListKey) -> Task<Message> {
        let Some(view) = self.quick_open_mut(id) else {
            return Task::none();
        };
        let page = view.page() as isize;
        let step = match key {
            ListKey::Up => -1,
            ListKey::Down => 1,
            ListKey::PageUp => -page,
            ListKey::PageDown => page,
            ListKey::Home => isize::MIN / 2,
            ListKey::End => isize::MAX / 2,
            ListKey::Left | ListKey::Right => return Task::none(),
            ListKey::Enter => return self.open_choice(id, false),
        };
        view.state.step(step, view.page());
        Task::none()
    }

    /// The layer over the window while quick open is open.
    pub(super) fn quick_open_layer<'a>(
        &'a self,
        window: &'a Window,
        look: Look,
    ) -> Option<Element<'a, WindowEvent>> {
        let view = window.folder_view.quick_open.as_ref()?;
        let field_look = list_card::field_look(look, self.theme.source.ui);
        let placeholder = match view.source {
            Source::Folder(_) => tr("Go to a file of the folder, or ssh://server/path"),
            Source::Recent(_) => tr("Go to a recent file, or ssh://server/path"),
            Source::Definitions(_) => tr("Go to a definition of this file"),
            Source::Sessions { saving: false, .. } => tr("Open a saved session"),
            Source::Sessions { saving: true, .. } => tr("Name of the session to save"),
        };
        let card = responsive(move |size| {
            // Room for the field, the note and the margins below the card.
            let room = (size.height - TOP - 140.0) / ROW_HEIGHT;
            let fit = (room.floor().max(3.0) as usize).min(MOST_ROWS);
            view.rows_shown.set(fit);
            let input = text_input(placeholder, view.state.query())
                .id(FIELD)
                .on_input(|query| quick_event(QuickOpenEvent::Query(query)))
                .on_submit(quick_event(QuickOpenEvent::Submit));
            let counter = view.listing.then(|| match view.source {
                Source::Definitions(_) => tr("Finding …").to_string(),
                _ => tr("Listing …").to_string(),
            });
            let field = search_bar::field(input, counter, field_look).width(Length::Fill);
            let mut content = column![field].spacing(6);
            if let Some(list) = choice_list(view, fit, look) {
                content = content.push(list);
            }
            if let Some(note) = quick_open_note(view) {
                content = content.push(list_card::note(note, look));
            }
            let card = container(content)
                .padding(list_card::CARD_PADDING)
                .max_width(WIDTH)
                .style(move |_| list_card::card_style(look));
            container(opaque(card))
                .width(Length::Fill)
                .align_x(Alignment::Center)
                .padding(Padding {
                    top: TOP,
                    right: 16.0,
                    bottom: 16.0,
                    left: 16.0,
                })
                .into()
        });
        let dismiss = mouse_area(Space::new().width(Length::Fill).height(Length::Fill))
            .on_press(quick_event(QuickOpenEvent::Close));
        Some(stack![opaque(dismiss), card].into())
    }
}

/// The rows of the choices that fit, with the position marker.
fn choice_list(view: &QuickOpenView, fit: usize, look: Look) -> Option<Element<'_, WindowEvent>> {
    let choices = view.state.choices();
    if choices.is_empty() {
        return None;
    }
    let range = view.state.scroll.range(fit, choices.len());
    let selected = view.state.selected();
    let rows = Column::with_children(range.clone().map(|index| {
        let choice = &choices[index];
        let (indent, detail) = match &view.source {
            Source::Definitions(definitions) => definition_detail(&definitions.found, choice.index),
            Source::Sessions { saved, .. } => (
                0.0,
                saved
                    .get(choice.index)
                    .map(|session| session.detail.clone())
                    .unwrap_or_default(),
            ),
            _ => (0.0, String::new()),
        };
        let content = row![
            Space::new().width(indent),
            list_card::marked(
                &choice.name,
                &choice.name_marks,
                look.weight(Weight::Medium),
                look::TEXT_UI,
                look.text,
                look,
            ),
            list_card::marked(
                &choice.folder,
                &choice.folder_marks,
                look.font,
                look::TEXT_STATUS,
                look.text_muted,
                look,
            ),
            text(detail)
                .size(look::TEXT_STATUS)
                .color(look.text_muted)
                .font(look.font),
        ]
        .spacing(10)
        .align_y(Alignment::Center);
        let row_look = if selected == Some(index) {
            RowLook::Selected
        } else {
            RowLook::Plain
        };
        list_card::row(
            content,
            row_look,
            quick_event(QuickOpenEvent::Choose(index)),
            look,
        )
    }))
    .width(Length::Fill);
    let list = row![
        rows,
        list_card::position_marker(range.clone(), choices.len(), look)
    ]
    .spacing(2)
    .height(range.len() as f32 * ROW_HEIGHT);
    Some(list_card::wheel(list, |rows| {
        quick_event(QuickOpenEvent::Scroll(rows))
    }))
}

/// How far the definition at `index` is indented, and what it is and where:
/// "method in Window · 42". The indent shows the nesting while the list is
/// in file order; the parent's name tells it also when a query sorted it.
fn definition_detail(found: &[Definition], index: usize) -> (f32, String) {
    let Some(definition) = found.get(index) else {
        return (0.0, String::new());
    };
    let indent = definition.depth.min(MOST_INDENT) as f32 * INDENT;
    let kind = kind_label(definition.kind);
    let line = definition.line + 1;
    let parent = definition.parent.and_then(|parent| found.get(parent));
    let detail = match parent {
        Some(parent) => trf("{} in {} · {}", &[&kind, &parent.name, &line]),
        None => format!("{kind} · {line}"),
    };
    (indent, detail)
}

/// The kind of a definition as the list shows it, in lower case.
fn kind_label(kind: DefinitionKind) -> &'static str {
    match kind {
        DefinitionKind::Function => tr("function"),
        DefinitionKind::Method => tr("method"),
        DefinitionKind::Class => tr("class"),
        DefinitionKind::Interface => tr("interface"),
        DefinitionKind::Type => tr("type"),
        DefinitionKind::Module => tr("module"),
        DefinitionKind::Macro => tr("macro"),
        DefinitionKind::Constant => tr("constant"),
        DefinitionKind::Field => tr("field"),
        DefinitionKind::Implementation => tr("impl"),
        DefinitionKind::Heading => tr("heading"),
    }
}

/// What to say below the choices, if anything.
fn quick_open_note(view: &QuickOpenView) -> Option<String> {
    if let Source::Sessions { saving, .. } = view.source {
        return sessions_note(view, saving);
    }
    let query = view.state.query().trim();
    let lower = query.to_ascii_lowercase();
    if lower.starts_with("ssh://") || lower.starts_with("sftp://") {
        return Some(match SshPath::parse(query) {
            Ok(file) => trf(
                "Enter fetches {} from {} with sftp, using your SSH keys or agent.",
                &[&file.file_name(), &file.host()],
            ),
            Err(error) => trf("Type ssh://[user@]server/path/to/file: {}.", &[&error]),
        });
    }
    let empty = view.state.choices().is_empty();
    let typed = !view.state.query().trim().is_empty();
    match (&view.source, empty) {
        (Source::Definitions(_), true) if view.listing => {
            Some(tr("Finding the definitions of the file …").into())
        }
        (Source::Definitions(_), true) if typed => Some(tr("No definition matches.").into()),
        (Source::Definitions(definitions), true) if definitions.plain => Some(
            tr("This file has no syntax tree: its language has no grammar, or it is larger than 1 MiB.")
                .into(),
        ),
        (Source::Definitions(_), true) => Some(
            tr("No functions, classes or headings found in this file.").into(),
        ),
        (Source::Folder(_), true) if view.listing => {
            Some(tr("Listing the files of the folder …").into())
        }
        (Source::Folder(_), true) if typed => Some(tr("No file matches.").into()),
        (Source::Folder(_), true) => Some(tr("The folder has no files.").into()),
        (Source::Recent(_), true) if typed => Some(tr("No recent file matches.").into()),
        (Source::Recent(_), true) => {
            Some(tr("No recent files yet. Open a folder to find its files here.").into())
        }
        (Source::Folder(_), false) if view.truncated => Some(trf(
            "Only the first {} files of the folder are searched.",
            &[&FILE_LIMIT],
        )),
        _ => None,
    }
}

/// What the card of the sessions says: how to save, what Enter does.
fn sessions_note(view: &QuickOpenView, saving: bool) -> Option<String> {
    let query = view.state.query().trim();
    if !saving {
        return match (view.candidates.is_empty(), view.state.choices().is_empty()) {
            (true, _) => Some(
                tr("No saved sessions yet. Menu › Save session … keeps the open windows with their folders and files.")
                    .into(),
            ),
            (false, true) => Some(tr("No session matches.").into()),
            (false, false) => None,
        };
    }
    if query.is_empty() {
        return Some(tr("Type a name, or click a session to replace it.").into());
    }
    if let Err(error) = strax_core::session_file_name(query) {
        return Some(error.to_string());
    }
    let replaces = view
        .candidates
        .iter()
        .any(|name| name.to_lowercase() == query.to_lowercase());
    Some(if replaces {
        trf(
            "Enter replaces the session “{}” with the open windows and their files.",
            &[&query],
        )
    } else {
        trf(
            "Enter saves the open windows and their files as “{}”. Tabs without a file are left out.",
            &[&query],
        )
    })
}
