//! Find in files (Ctrl+Shift+F, Home › Find in files): a card at the top
//! right of the text, where the search bar sits (only one of them is open).
//! It has the search field with the options of the search bar, a line
//! that counts the matches while the search runs next to the folder it
//! searches, and the matches grouped by file. The folder is the window's
//! folder or one chosen in the card; a window without a folder searches
//! the folder of its file, so no folder has to be opened first. The search runs on a thread a moment after typing stops and is
//! stopped by the next change or by closing the card.
//!
//! Up, Down, Page Up and Page Down move over the matches; Enter or a click
//! opens the file and selects the match, and the card keeps the keyboard
//! so the next match is one key away. A click into the text takes the
//! keyboard there; Esc closes the card.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use iced::font::Weight;
use iced::futures::channel::mpsc;
use iced::widget::operation;
use iced::widget::text::Span;
use iced::widget::{
    Column, Space, button, column, container, opaque, rich_text, row, span, text, text_input,
};
use iced::{Alignment, Border, Element, Font, Length, Padding, Task, alignment, window};
use rfd::AsyncFileDialog;

use strax_app::find_in_files::{MATCH_LIMIT, ResultRow, Results, excerpt};
use strax_app::icons::Icon;
use strax_app::locale::{tr, trf};
use strax_app::paths;
use strax_core::{FileMatch, FolderSearchSummary, SearchError, SearchQuery, search_folder};

use super::background::after;
use super::folder_view::{self, Focus, FolderEvent, ListKey, Spot};
use super::list_card::{self, CARD_PADDING, MARGIN, ROW_HEIGHT, RowLook};
use super::look::{self, Look};
use super::workspace::{Tab, Window};
use super::{App, Message, WindowEvent};
use crate::focus_area::FocusArea;
use crate::icon::icon;
use crate::search_bar::{self, SearchOption};

/// The search field of the card.
pub const FIELD: &str = "strax-find-in-files";
/// Typing pauses this long before a search starts.
const DEBOUNCE: Duration = Duration::from_millis(120);
/// Matches go to the window in batches, at most this far apart; the first
/// match goes at once.
const BATCH_TIME: Duration = Duration::from_millis(40);
const BATCH_SIZE: usize = 500;
/// Rows of the result list.
const LIST_ROWS: usize = 8;
const WIDTH: f32 = 600.0;
/// Characters of a line shown before the match.
const CONTEXT: usize = 24;
const FIELD_HEIGHT: f32 = 42.0;
const SUMMARY_HEIGHT: f32 = 28.0;
const SPACING: f32 = 6.0;
/// The column of the line numbers.
const LINE_NUMBER_WIDTH: f32 = 44.0;

/// The open card of a window.
#[derive(Debug)]
pub struct FindView {
    pub query: SearchQuery,
    /// The folder searched.
    pub root: PathBuf,
    /// Changes with every change of the query; a search carries the number
    /// it ran for.
    generation: u64,
    results: Results,
    searching: bool,
    /// Why the query cannot be searched.
    problem: Option<String>,
    cancel: Arc<AtomicBool>,
    /// When the current search started, and when it ended (measuring).
    pub started: Option<Instant>,
    pub finished: Option<Instant>,
    /// When the first matches of the current search arrived (measuring).
    pub first_matches: Option<Instant>,
    /// What the last finished search did.
    pub summary: Option<FolderSearchSummary>,
}

impl FindView {
    fn new(query: SearchQuery, root: PathBuf) -> Self {
        Self {
            query,
            root,
            generation: 0,
            results: Results::new(PathBuf::new()),
            searching: false,
            problem: None,
            cancel: Arc::new(AtomicBool::new(false)),
            started: None,
            finished: None,
            first_matches: None,
            summary: None,
        }
    }

    /// Stops the search that runs.
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    /// The number of matches found, whether the search still runs.
    pub fn progress(&self) -> (usize, bool) {
        (self.results.matches(), self.searching)
    }

    /// Pixels from the top of the editor to the bottom of the card at its
    /// tallest, so the text keeps the cursor line below it.
    pub fn bottom() -> f32 {
        MARGIN
            + 2.0 * (CARD_PADDING + 1.0)
            + FIELD_HEIGHT
            + SUMMARY_HEIGHT
            + LIST_ROWS as f32 * ROW_HEIGHT
            + 2.0 * SPACING
    }
}

/// What the card reports.
#[derive(Debug, Clone)]
pub enum FindEvent {
    Pattern(String),
    Toggle(SearchOption),
    /// Typing paused: search for query number `generation`.
    Search(u64),
    Found {
        generation: u64,
        matches: Vec<FileMatch>,
    },
    Done {
        generation: u64,
        result: Result<FolderSearchSummary, SearchError>,
        capped: bool,
    },
    /// A click on a row.
    Choose(usize),
    /// Rows to scroll; negative is up.
    Scroll(isize),
    /// Enter in the field.
    Submit,
    /// The folder button: asks for another folder to search.
    ChooseFolder,
    /// The answer of the folder dialog; `None` when it was cancelled.
    FolderChosen(Option<PathBuf>),
    Close,
}

impl FindEvent {
    /// Whether the session may have to be written: a file was opened.
    pub fn changes_state(&self) -> bool {
        matches!(self, FindEvent::Choose(_) | FindEvent::Submit)
    }
}

/// What the search thread sends.
enum Progress {
    Found(Vec<FileMatch>),
    Done(Result<FolderSearchSummary, SearchError>, bool),
}

fn find_message(id: window::Id, event: FindEvent) -> Message {
    folder_view::message(id, FolderEvent::Find(event))
}

fn find_event(event: FindEvent) -> WindowEvent {
    WindowEvent::Folder(FolderEvent::Find(event))
}

/// Searches below `root` and sends the matches in batches, at most
/// [`MATCH_LIMIT`] of them.
fn search_thread(
    root: PathBuf,
    query: SearchQuery,
    cancel: Arc<AtomicBool>,
    sender: mpsc::UnboundedSender<Progress>,
) {
    let mut batch = Vec::new();
    // None until the first match, which is sent alone so the list fills
    // while a large file is still being read.
    let mut sent: Option<Instant> = None;
    let mut count = 0;
    let mut capped = false;
    let result = search_folder(&root, &query, &cancel, |found| {
        if count == MATCH_LIMIT {
            capped = true;
            cancel.store(true, Ordering::Relaxed);
            return;
        }
        count += 1;
        batch.push(found);
        if batch.len() >= BATCH_SIZE || sent.is_none_or(|sent| sent.elapsed() >= BATCH_TIME) {
            let _ = sender.unbounded_send(Progress::Found(std::mem::take(&mut batch)));
            sent = Some(Instant::now());
        }
    });
    if !batch.is_empty() {
        let _ = sender.unbounded_send(Progress::Found(batch));
    }
    let _ = sender.unbounded_send(Progress::Done(result, capped));
}

/// Asks for the folder to search, starting at the one searched now. The
/// window's folder and its file tree stay as they are.
fn find_folder_dialog(id: window::Id, current: PathBuf) -> Task<Message> {
    let dialog = AsyncFileDialog::new()
        .set_title(tr("Find in Folder"))
        .set_directory(current);
    window::run(id, move |handle| dialog.set_parent(handle).pick_folder()).then(move |chosen| {
        Task::perform(chosen, move |folder| {
            let folder = folder.map(|folder| folder.path().to_path_buf());
            find_message(id, FindEvent::FolderChosen(folder))
        })
    })
}

/// The sentence for a query that cannot be searched.
fn problem_text(error: &SearchError) -> String {
    match error {
        SearchError::EmptyPattern => String::new(),
        other => other.to_string(),
    }
}

impl App {
    /// The folder find in files searches: the one chosen in the card, else
    /// the window's folder, else the folder of the active file, else the
    /// home folder.
    pub(super) fn find_root(&self, id: window::Id) -> Option<PathBuf> {
        let window = self.window(id)?;
        window
            .folder_view
            .find_root
            .clone()
            .or_else(|| window.folder.clone())
            .or_else(|| {
                let file = window.active()?.path.as_deref()?;
                file.parent().map(Path::to_path_buf)
            })
            .or_else(std::env::home_dir)
    }

    /// Ctrl+Shift+F: opens the card (closing the search bar), or puts the
    /// keyboard back into its field. A selection within one line becomes
    /// the search text.
    pub(super) fn open_find_in_files(&mut self, id: window::Id) -> Task<Message> {
        let selected = self
            .window(id)
            .and_then(|window| window.active())
            .and_then(Tab::document)
            .and_then(super::search::selected_text);
        let Some(root) = self.find_root(id) else {
            self.notice = Some(tr("There is no folder to search in.").into());
            return Task::none();
        };
        self.close_search(id);
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        window.chrome.dismiss();
        let view = &mut window.folder_view;
        view.focus = Focus::Find;
        let find = view
            .find
            .get_or_insert_with(|| FindView::new(view.find_query.clone(), root));
        let fresh = find.started.is_none();
        let changed = match selected {
            Some(pattern) if pattern != find.query.pattern => {
                find.query.pattern = pattern;
                true
            }
            _ => false,
        };
        let focus = Task::batch([operation::focus(FIELD), operation::select_all(FIELD)]);
        if fresh || changed {
            find.generation += 1;
            Task::batch([focus, self.start_find(id)])
        } else {
            focus
        }
    }

    /// Closes the card; returns whether it was open. The query is kept for
    /// the next time.
    pub(super) fn close_find_in_files(&mut self, id: window::Id) -> bool {
        let Some(window) = self.window_mut(id) else {
            return false;
        };
        let view = &mut window.folder_view;
        let Some(find) = view.find.take() else {
            return false;
        };
        find.cancel();
        view.find_query = find.query;
        if view.focus == Focus::Find {
            view.focus = Focus::Text;
        }
        true
    }

    /// Starts the search for the current query, stopping the one before.
    fn start_find(&mut self, id: window::Id) -> Task<Message> {
        let Some(find) = self
            .window_mut(id)
            .and_then(|window| window.folder_view.find.as_mut())
        else {
            return Task::none();
        };
        find.cancel();
        let root = find.root.clone();
        find.results = Results::new(root.clone());
        find.searching = false;
        find.problem = None;
        find.started = Some(Instant::now());
        find.finished = None;
        find.first_matches = None;
        if let Err(error) = find.query.compile() {
            find.problem = Some(problem_text(&error));
            find.finished = find.started;
            return Task::none();
        }
        let cancel = Arc::new(AtomicBool::new(false));
        find.cancel = cancel.clone();
        find.searching = true;
        let generation = find.generation;
        let query = find.query.clone();
        let (sender, receiver) = mpsc::unbounded();
        let spawned = thread::Builder::new()
            .name("find-in-files".into())
            .spawn(move || search_thread(root, query, cancel, sender));
        if spawned.is_err() {
            find.searching = false;
            find.problem = Some(tr("The search could not be started.").into());
            return Task::none();
        }
        Task::run(receiver, move |progress| {
            find_message(
                id,
                match progress {
                    Progress::Found(matches) => FindEvent::Found {
                        generation,
                        matches,
                    },
                    Progress::Done(result, capped) => FindEvent::Done {
                        generation,
                        result,
                        capped,
                    },
                },
            )
        })
    }

    pub(super) fn on_find_event(&mut self, id: window::Id, event: FindEvent) -> Task<Message> {
        if let FindEvent::Close = event {
            self.close_find_in_files(id);
            return Task::none();
        }
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        let view = &mut window.folder_view;
        let Some(find) = view.find.as_mut() else {
            return Task::none();
        };
        match event {
            FindEvent::Pattern(pattern) => {
                view.focus = Focus::Find;
                find.query.pattern = pattern;
                find.generation += 1;
                // Matches of the old text stop coming at once.
                find.cancel();
                let generation = find.generation;
                after(DEBOUNCE).map(move |()| find_message(id, FindEvent::Search(generation)))
            }
            FindEvent::Toggle(option) => {
                view.focus = Focus::Find;
                let flag = match option {
                    SearchOption::MatchCase => &mut find.query.match_case,
                    SearchOption::WholeWord => &mut find.query.whole_word,
                    SearchOption::Regex => &mut find.query.regex,
                };
                *flag = !*flag;
                find.generation += 1;
                self.start_find(id)
            }
            FindEvent::Search(generation) => {
                if generation == find.generation {
                    self.start_find(id)
                } else {
                    Task::none()
                }
            }
            FindEvent::Found {
                generation,
                matches,
            } => {
                if generation == find.generation && find.searching {
                    find.first_matches.get_or_insert_with(Instant::now);
                    for found in matches {
                        find.results.push(found);
                    }
                    if find.results.selected().is_none() && !find.results.is_empty() {
                        find.results.select(0);
                    }
                }
                Task::none()
            }
            FindEvent::Done {
                generation,
                result,
                capped,
            } => {
                if generation != find.generation || !find.searching {
                    return Task::none();
                }
                find.searching = false;
                find.finished = Some(Instant::now());
                find.results.finish(capped);
                match result {
                    Ok(summary) => find.summary = Some(summary),
                    Err(error) => find.problem = Some(problem_text(&error)),
                }
                self.find_finished(id)
            }
            FindEvent::Choose(row) => {
                view.focus = Focus::Find;
                find.results.select(row);
                self.open_selected_match(id)
            }
            FindEvent::Scroll(rows) => {
                let total = find.results.len();
                find.results.scroll.scroll(rows, LIST_ROWS, total);
                Task::none()
            }
            FindEvent::Submit => self.open_selected_match(id),
            FindEvent::ChooseFolder => find_folder_dialog(id, find.root.clone()),
            FindEvent::FolderChosen(None) | FindEvent::Close => Task::none(),
            FindEvent::FolderChosen(Some(folder)) => {
                let folder = paths::identity(&folder);
                view.find_root = Some(folder.clone());
                view.focus = Focus::Find;
                find.root = folder;
                find.generation += 1;
                Task::batch([operation::focus(FIELD), self.start_find(id)])
            }
        }
    }

    /// Up, Down, Page Up, Page Down, Home, End and Enter while the card has
    /// the focus.
    pub(super) fn find_key(&mut self, id: window::Id, key: ListKey) -> Task<Message> {
        let Some(find) = self
            .window_mut(id)
            .and_then(|window| window.folder_view.find.as_mut())
        else {
            return Task::none();
        };
        let page = LIST_ROWS as isize - 1;
        let step = match key {
            ListKey::Up => -1,
            ListKey::Down => 1,
            ListKey::PageUp => -page,
            ListKey::PageDown => page,
            ListKey::Home => isize::MIN / 2,
            ListKey::End => isize::MAX / 2,
            ListKey::Left | ListKey::Right => return Task::none(),
            ListKey::Enter => return self.open_selected_match(id),
        };
        find.results.step(step, LIST_ROWS);
        Task::none()
    }

    /// Opens the file of the selected match and selects the match there.
    fn open_selected_match(&mut self, id: window::Id) -> Task<Message> {
        let Some((path, found)) = self
            .window(id)
            .and_then(|window| window.folder_view.find.as_ref())
            .and_then(|find| find.results.selected_match())
            .map(|(path, found)| (path.to_path_buf(), found.clone()))
        else {
            return Task::none();
        };
        let spot = Spot {
            line: found.line,
            column: found.column,
            len: found.len,
        };
        self.open_at(id, path, spot)
    }

    /// Opens `path` in a tab (or shows it where it is open) and selects
    /// `spot` there, now or once the tab has loaded.
    fn open_at(&mut self, id: window::Id, path: PathBuf, spot: Spot) -> Task<Message> {
        let identity = strax_app::paths::identity(&path);
        let show = self.open_files(id, vec![path]);
        let Some((window_id, tab)) = self.find_open(&identity) else {
            return show;
        };
        let selected = self
            .tab_mut(window_id, tab)
            .and_then(Tab::document_mut)
            .map(|document| spot.select_in(document))
            .is_some();
        if !selected && let Some(window) = self.window_mut(window_id) {
            window.folder_view.pending_spot = Some((tab, spot));
        }
        show
    }

    /// A tab has loaded: a match waiting for it is selected.
    pub(super) fn select_pending_spot(&mut self, id: window::Id, tab: strax_app::tabs::TabId) {
        let Some(window) = self.window_mut(id) else {
            return;
        };
        let Some((waiting, spot)) = window.folder_view.pending_spot else {
            return;
        };
        if waiting != tab {
            return;
        }
        window.folder_view.pending_spot = None;
        if let Some(document) = window.tabs.get_mut(tab).and_then(Tab::document_mut) {
            spot.select_in(document);
        }
    }

    /// The card at the top right of the editor, if it is open.
    pub(super) fn find_in_files_card<'a>(
        &'a self,
        window: &'a Window,
        look: Look,
    ) -> Option<Element<'a, WindowEvent>> {
        let view = &window.folder_view;
        let find = view.find.as_ref()?;
        let focused = view.focus == Focus::Find;
        let field_look = list_card::field_look(look, self.theme.source.ui);
        let input = text_input(tr("Find in files"), &find.query.pattern)
            .id(FIELD)
            .on_input(|pattern| find_event(FindEvent::Pattern(pattern)))
            .on_submit(find_event(FindEvent::Submit));
        let options = [
            ("Aa", SearchOption::MatchCase, find.query.match_case),
            ("ab", SearchOption::WholeWord, find.query.whole_word),
            (".*", SearchOption::Regex, find.query.regex),
        ]
        .map(|(label, option, on)| {
            search_bar::icon_button(label, find_event(FindEvent::Toggle(option)), on, field_look)
        });
        let [case, word, regex] = options;
        let top = row![
            search_bar::field(input, None, field_look).width(Length::Fill),
            case,
            word,
            regex,
            search_bar::icon_button("×", find_event(FindEvent::Close), false, field_look),
        ]
        .spacing(SPACING)
        .align_y(alignment::Vertical::Center);
        // An empty field is not an error to show (it leaves an empty
        // problem), but the place to say what will be searched.
        let summary = if find.query.pattern.is_empty() {
            trf("Type to search the files in {}.", &[&find.root.display()])
        } else {
            match &find.problem {
                Some(problem) => problem.clone(),
                None => find.results.summary(find.searching),
            }
        };
        let summary = container(
            text(summary)
                .font(look.font)
                .size(look::TEXT_STATUS)
                .color(look.text_muted)
                .wrapping(text::Wrapping::None),
        )
        .width(Length::Fill)
        .height(SUMMARY_HEIGHT)
        .padding([0, 8])
        .align_y(Alignment::Center)
        .clip(true);
        let summary = row![summary, folder_button(&find.root, look)]
            .spacing(SPACING)
            .align_y(Alignment::Center);
        let mut content = column![top, summary].spacing(SPACING);
        if !find.results.is_empty() {
            content = content.push(result_list(find, focused, look));
        }
        let card = container(content)
            .padding(CARD_PADDING)
            .max_width(WIDTH)
            .style(move |_| list_card::card_style(look));
        let card = FocusArea::new(opaque(card))
            .on_press((!focused).then_some(WindowEvent::Folder(FolderEvent::Focus(Focus::Find))));
        Some(
            container(card)
                .width(Length::Fill)
                .align_x(alignment::Horizontal::Right)
                .padding(Padding::new(MARGIN))
                .into(),
        )
    }
}

/// The folder that is searched; a click asks for another one.
fn folder_button<'a>(root: &Path, look: Look) -> Element<'a, WindowEvent> {
    let label = row![
        icon(Icon::Folder, 16.0, look.text_muted),
        text(paths::label(root))
            .font(look.weight(Weight::Medium))
            .size(look::TEXT_STATUS)
            .color(look.text)
            .wrapping(text::Wrapping::None),
    ]
    .spacing(6)
    .align_y(Alignment::Center);
    button(label)
        .padding([0, 8])
        .height(SUMMARY_HEIGHT)
        .on_press(find_event(FindEvent::ChooseFolder))
        .style(move |_, status| look.flat_button(status, 8.0, false, false))
        .into()
}

/// The rows of the results that fit, with the position marker.
fn result_list(find: &FindView, focused: bool, look: Look) -> Element<'_, WindowEvent> {
    let results = &find.results;
    let range = results.scroll.range(LIST_ROWS, results.len());
    let selected = results.selected();
    let rows = Column::with_children(range.clone().filter_map(|index| {
        let row_look = match (selected == Some(index), focused) {
            (false, _) => RowLook::Plain,
            (true, true) => RowLook::Selected,
            (true, false) => RowLook::SelectedQuiet,
        };
        let content = match results.row(index)? {
            ResultRow::File { relative, matches } => file_row(relative, matches, look),
            ResultRow::Match(found) => match_row(found, look),
        };
        Some(list_card::row(
            content,
            row_look,
            find_event(FindEvent::Choose(index)),
            look,
        ))
    }))
    .width(Length::Fill);
    let list = row![
        rows,
        list_card::position_marker(range.clone(), results.len(), look)
    ]
    .spacing(2)
    .height(range.len() as f32 * ROW_HEIGHT);
    list_card::wheel(list, |rows| find_event(FindEvent::Scroll(rows)))
}

/// A file: its name, its folder below the root, its number of matches.
fn file_row<'a>(relative: &'a str, matches: usize, look: Look) -> Element<'a, WindowEvent> {
    let (folder, name) = match relative.rfind('/') {
        Some(at) => (&relative[..at], &relative[at + 1..]),
        None => ("", relative),
    };
    row![
        text(name)
            .font(look.weight(Weight::Semibold))
            .size(look::TEXT_UI)
            .color(look.text)
            .wrapping(text::Wrapping::None),
        text(folder)
            .font(look.font)
            .size(look::TEXT_STATUS)
            .color(look.text_muted)
            .wrapping(text::Wrapping::None)
            .width(Length::Fill),
        text(matches.to_string())
            .font(look.weight(Weight::Medium))
            .size(look::TEXT_STATUS)
            .color(look.text_muted),
    ]
    .spacing(10)
    .align_y(Alignment::Center)
    .into()
}

/// A match: its line number and its line with the match marked.
fn match_row<'a>(found: &FileMatch, look: Look) -> Element<'a, WindowEvent> {
    let shown = excerpt(found, CONTEXT);
    // The match keeps the weight of the line (see list_card::marked).
    let spans: Vec<Span<'a, (), Font>> = vec![
        span(shown.before).font(look.font).color(look.text),
        span(shown.matched)
            .font(look.font)
            .color(look.accent_strong)
            .background(look.accent_soft)
            .border(Border::default().rounded(4)),
        span(shown.after).font(look.font).color(look.text),
    ];
    row![
        container(
            text((found.line + 1).to_string())
                .font(look.font)
                .size(look::TEXT_STATUS)
                .color(look.text_muted)
        )
        .width(LINE_NUMBER_WIDTH)
        .align_x(alignment::Horizontal::Right),
        Space::new().width(4),
        rich_text(spans)
            .size(look::TEXT_STATUS)
            .wrapping(text::Wrapping::None),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .into()
}
