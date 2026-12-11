//! Comparison tabs (docs/KONZEPT-LANG.md, "Zwei Dateien vergleichen";
//! GOAL.md, M13): two documents side by side in a tab of their own.
//!
//! A side is the document of an open tab, so typing, saving, undo and the
//! recovery copies work as in that tab, or a document of the comparison's
//! own without a file of its own (the clipboard, the saved version of a
//! file). After every update [`App::sync_comparisons`] hands changed texts
//! to the diff thread of each comparison; its results come back as
//! [`CompareEvent::Report`]. Keys go to the focused side; clicks focus the
//! side they land on.

use std::ops::Range;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use iced::futures::channel::mpsc;
use iced::{Task, window};
use rfd::AsyncFileDialog;

use strax_app::compare::{
    Alignment, CompareOptions, DiffReport, DiffRequest, DiffWorker, InlineMarks, Side, TextVersion,
    hunk_lines, notice,
};
use strax_app::loader::{LoadRequest, LoadResult, NotLoaded};
use strax_app::locale::{tr, trf};
use strax_app::paths;
use strax_app::tabs::TabId;
use strax_core::{Command, Direction, Document, Loaded, TabState, Whitespace, take_block};

use super::workspace::{Content, Tab, Window};
use super::{App, DiffStart, Message, WindowEvent};
use crate::editor::{EditorEvent, ViewState};
use crate::measure::FrameProbe;
use crate::startup::{self, ComparisonReport};

/// Rows shown above a difference that F7 jumps to.
const JUMP_CONTEXT_ROWS: usize = 3;

/// A comparison tab.
#[derive(Debug)]
pub struct Comparison {
    /// Left and right side.
    pub sides: [SideSource; 2],
    /// The side that takes keys.
    pub focus: Side,
    /// The views of both sides; they share one scroll position.
    pub views: [ViewState; 2],
    /// The rows of the last comparison.
    pub alignment: Alignment,
    /// The text versions `alignment` belongs to.
    aligned: Option<[TextVersion; 2]>,
    pub inline: InlineMarks,
    pub options: CompareOptions,
    worker: Option<DiffWorker>,
    /// Counts the requests to the thread.
    generation: u64,
    /// Text versions and options of the last request.
    requested: Option<([TextVersion; 2], CompareOptions)>,
    /// The names of both sides.
    pub titles: [String; 2],
    /// Line endings or character sets differ.
    pub notice: Option<String>,
    /// The difference F7 went to, and the focused document with its
    /// revision right after; while they stay, F7 goes on from there.
    jumped: Option<(usize, (u64, u64))>,
    /// Notes the first frame that shows differences (start-up measurement).
    pub probe: FrameProbe,
    pub times: CompareTimes,
}

/// When the first comparison was asked for and arrived.
#[derive(Debug, Default, Clone, Copy)]
pub struct CompareTimes {
    pub requested: Option<Instant>,
    pub compared: Option<Instant>,
    /// How long the thread took for it.
    pub took: Option<Duration>,
}

/// What a side shows.
#[derive(Debug)]
pub enum SideSource {
    /// The document of an open tab, in any window.
    Tab(TabId),
    /// A document of the comparison's own: it is not saved, and closing the
    /// comparison drops it.
    Own {
        /// Found by [`App::tab_mut`] like a tab, so loading reaches it.
        id: TabId,
        tab: Box<Tab>,
        title: String,
    },
}

/// What the comparison view and the comparison commands report.
#[derive(Debug, Clone)]
pub enum CompareEvent {
    /// An event of the editor of one side.
    Editor(Side, EditorEvent),
    /// The thread of the comparison in tab `TabId` has a result.
    Report(TabId, Box<DiffReport>),
    /// The next or previous difference.
    Next {
        backward: bool,
    },
    /// Takes a difference over to the other side.
    Take {
        hunk: usize,
        to_right: bool,
    },
    /// Scrolls both sides so that a row is the first one shown.
    ScrollTo(f64),
    Whitespace(Whitespace),
    IgnoreCase(bool),
    /// Compares the active tab with another tab.
    WithTab(TabId),
    /// The file chosen for "Compare with file".
    FilePicked(Option<PathBuf>),
    /// The clipboard for "Compare with clipboard".
    Clipboard(Option<String>),
}

impl Window {
    /// The comparison the window shows, if its active tab is one.
    pub fn comparison(&self) -> Option<&Comparison> {
        match &self.active()?.content {
            Content::Compare(comparison) => Some(comparison),
            _ => None,
        }
    }

    /// The id of the tab whose document takes keys: the active tab, or the
    /// focused side of the comparison shown.
    pub fn focused_id(&self) -> Option<TabId> {
        match self.comparison() {
            Some(comparison) => Some(comparison.sides[comparison.focus.index()].id()),
            None => self.tabs.active_id(),
        }
    }

    /// The active tab, if it is a document and not a comparison: the tab
    /// the comparison commands compare.
    pub(super) fn document_tab(&self) -> Option<TabId> {
        let active = self.tabs.active_id()?;
        self.comparison().is_none().then_some(active)
    }
}

impl SideSource {
    /// The tab shown, or the id of the comparison's own document.
    pub fn id(&self) -> TabId {
        match self {
            Self::Tab(id) | Self::Own { id, .. } => *id,
        }
    }
}

/// The sides of a comparison tab that are documents of its own; none for
/// any other tab.
pub(super) fn own_sides_mut(tab: &mut Tab) -> impl Iterator<Item = &mut Tab> {
    let sides = match &mut tab.content {
        Content::Compare(comparison) => Some(comparison.sides.iter_mut()),
        _ => None,
    };
    sides.into_iter().flatten().filter_map(|side| match side {
        SideSource::Own { tab, .. } => Some(&mut **tab),
        SideSource::Tab(_) => None,
    })
}

impl Comparison {
    /// A comparison of two sides, not compared yet.
    pub fn new(sides: [SideSource; 2]) -> Self {
        let left = ViewState::default();
        let right = left.linked();
        Self {
            sides,
            focus: Side::Left,
            views: [left, right],
            alignment: Alignment::default(),
            aligned: None,
            inline: InlineMarks::default(),
            options: CompareOptions::default(),
            worker: None,
            generation: 0,
            requested: None,
            titles: [String::new(), String::new()],
            notice: None,
            jumped: None,
            probe: FrameProbe::default(),
            times: CompareTimes::default(),
        }
    }

    /// The name on the tab: both sides.
    pub fn label(&self) -> String {
        format!("{} ↔ {}", self.titles[0], self.titles[1])
    }

    /// Whether a result of the thread is there.
    pub fn compared(&self) -> bool {
        self.alignment.generation > 0
    }

    /// Whether the rows belong to the texts as they are.
    fn current(&self, versions: [TextVersion; 2]) -> bool {
        self.aligned == Some(versions)
    }

    /// The side source showing tab `id`, if any.
    fn shows(&self, id: TabId) -> bool {
        self.sides
            .iter()
            .any(|side| matches!(side, SideSource::Tab(tab) if *tab == id))
    }
}

/// What [`App::sync_comparisons`] does with one comparison.
#[derive(Default)]
struct Sync {
    /// A side's tab was closed: the comparison closes too.
    close: bool,
    titles: [String; 2],
    notice: Option<String>,
    /// Texts and their versions to compare.
    request: Option<([ropey::Rope; 2], [TextVersion; 2])>,
    /// Side tabs to load first.
    load: Vec<(window::Id, TabId)>,
    /// Side views to report their lines again (another view of the same
    /// document asked for other lines).
    refresh: [bool; 2],
}

/// A tab in any of `windows`.
fn find_tab(windows: &[(window::Id, Window)], tab: TabId) -> Option<&Tab> {
    windows.iter().find_map(|(_, window)| window.tabs.get(tab))
}

/// The tab whose document takes keys in `window`, one of `windows`: the
/// active tab, or the focused side of the comparison shown. A function of
/// the windows alone, so it can be asked while other parts of the
/// application are borrowed.
pub(super) fn focused_tab<'a>(
    windows: &'a [(window::Id, Window)],
    window: &'a Window,
) -> Option<&'a Tab> {
    let tab = window.active()?;
    let Content::Compare(comparison) = &tab.content else {
        return Some(tab);
    };
    match &comparison.sides[comparison.focus.index()] {
        SideSource::Tab(side) => find_tab(windows, *side),
        SideSource::Own { tab, .. } => Some(tab),
    }
}

impl App {
    /// A tab in any window.
    fn any_tab(&self, tab: TabId) -> Option<&Tab> {
        find_tab(&self.windows, tab)
    }

    fn any_tab_mut(&mut self, tab: TabId) -> Option<&mut Tab> {
        self.windows
            .iter_mut()
            .find_map(|(_, window)| window.tabs.get_mut(tab))
    }

    /// The window a tab is in.
    fn window_of(&self, tab: TabId) -> Option<window::Id> {
        self.windows
            .iter()
            .find(|(_, window)| window.tabs.get(tab).is_some())
            .map(|(id, _)| *id)
    }

    /// The tab a side shows.
    pub(super) fn side_tab<'a>(
        &'a self,
        comparison: &'a Comparison,
        side: Side,
    ) -> Option<&'a Tab> {
        match &comparison.sides[side.index()] {
            SideSource::Tab(tab) => self.any_tab(*tab),
            SideSource::Own { tab, .. } => Some(tab),
        }
    }

    /// The tab whose document takes keys in a window: the active tab, or
    /// the focused side of the comparison shown.
    pub(super) fn focused_tab_in<'a>(&'a self, window: &'a Window) -> Option<&'a Tab> {
        focused_tab(&self.windows, window)
    }

    /// The document that takes keys in window `id`.
    pub(super) fn focused_document(&self, id: window::Id) -> Option<&Document> {
        self.focused_tab_in(self.window(id)?)?.document()
    }

    /// The tab whose document takes keys in window `id`.
    pub(super) fn focused_tab_mut(&mut self, id: window::Id) -> Option<&mut Tab> {
        let window = self.window(id)?;
        let active = window.tabs.active_id()?;
        let target = match &window.tabs.get(active)?.content {
            Content::Compare(comparison) => match &comparison.sides[comparison.focus.index()] {
                SideSource::Tab(tab) => Some(*tab),
                SideSource::Own { .. } => None,
            },
            _ => Some(active),
        };
        if let Some(tab) = target {
            return self.any_tab_mut(tab);
        }
        let Content::Compare(comparison) = &mut self.window_mut(id)?.tabs.get_mut(active)?.content
        else {
            return None;
        };
        match &mut comparison.sides[comparison.focus.index()] {
            SideSource::Own { tab, .. } => Some(tab),
            SideSource::Tab(_) => None,
        }
    }

    /// Where the focused tab is, for saving: `None` for a side of a
    /// comparison's own, which has no file to save.
    pub(super) fn focused_tab_id(&self, id: window::Id) -> Option<(window::Id, TabId)> {
        let window = self.window(id)?;
        let active = window.tabs.active_id()?;
        match &window.tabs.get(active)?.content {
            Content::Compare(comparison) => match &comparison.sides[comparison.focus.index()] {
                SideSource::Tab(tab) => Some((self.window_of(*tab)?, *tab)),
                SideSource::Own { .. } => None,
            },
            _ => Some((id, active)),
        }
    }

    /// A side of a comparison's own with this id, for loading it.
    pub(super) fn own_side_mut(window: &mut Window, id: TabId) -> Option<&mut Tab> {
        window.tabs.iter_mut().find_map(|(_, tab)| {
            let Content::Compare(comparison) = &mut tab.content else {
                return None;
            };
            comparison.sides.iter_mut().find_map(|side| match side {
                SideSource::Own { id: own, tab, .. } if *own == id => Some(&mut **tab),
                _ => None,
            })
        })
    }

    /// The comparison shown in window `id`, with its tab.
    pub(super) fn active_comparison(&self, id: window::Id) -> Option<(TabId, &Comparison)> {
        let window = self.window(id)?;
        let active = window.tabs.active_id()?;
        match &window.tabs.get(active)?.content {
            Content::Compare(comparison) => Some((active, comparison)),
            _ => None,
        }
    }

    fn comparison_mut(&mut self, id: window::Id, tab: TabId) -> Option<&mut Comparison> {
        match &mut self.window_mut(id)?.tabs.get_mut(tab)?.content {
            Content::Compare(comparison) => Some(comparison),
            _ => None,
        }
    }

    /// Whether both documents are there and the rows belong to them as
    /// they are.
    pub(super) fn rows_current(&self, comparison: &Comparison) -> bool {
        self.side_documents(comparison)
            .is_some_and(|documents| comparison.current(documents.map(TextVersion::of)))
    }

    /// The documents of both sides, once both are loaded.
    fn side_documents<'a>(&'a self, comparison: &'a Comparison) -> Option<[&'a Document; 2]> {
        let [Some(left), Some(right)] =
            Side::BOTH.map(|side| self.side_tab(comparison, side).and_then(Tab::document))
        else {
            return None;
        };
        Some([left, right])
    }

    /// After every update: loads the sides of the comparison shown, hands
    /// changed texts and options to the diff threads, renames tabs, and
    /// closes comparisons whose side tab was closed.
    pub(super) fn sync_comparisons(&mut self) -> Task<Message> {
        let mut plans = Vec::new();
        for (id, window) in &self.windows {
            let active = window.tabs.active_id();
            for (tab, content) in window.tabs.iter() {
                if let Content::Compare(comparison) = &content.content {
                    plans.push((*id, tab, self.plan_sync(comparison, Some(tab) == active)));
                }
            }
        }
        let tasks: Vec<Task<Message>> = plans
            .into_iter()
            .map(|(id, tab, sync)| self.apply_sync(id, tab, sync))
            .collect();
        Task::batch(tasks)
    }

    fn plan_sync(&self, comparison: &Comparison, active: bool) -> Sync {
        let tabs = Side::BOTH.map(|side| self.side_tab(comparison, side));
        let [Some(left), Some(right)] = tabs else {
            return Sync {
                close: true,
                ..Sync::default()
            };
        };
        let mut sync = Sync {
            titles: [left, right].map(Tab::label),
            ..Sync::default()
        };
        for (index, source) in comparison.sides.iter().enumerate() {
            if let SideSource::Own { title, .. } = source {
                sync.titles[index] = title.clone();
            }
        }
        if active {
            for (index, (side, tab)) in comparison.sides.iter().zip([left, right]).enumerate() {
                if let SideSource::Tab(id) = side
                    && matches!(tab.content, Content::Waiting)
                    && let Some(window) = self.window_of(*id)
                {
                    sync.load.push((window, *id));
                }
                sync.refresh[index] =
                    tab.syntax.visible() != comparison.views[index].visible_lines();
            }
        }
        let (Some(left), Some(right)) = (left.document(), right.document()) else {
            return sync;
        };
        sync.notice = notice([left, right]);
        let versions = [TextVersion::of(left), TextVersion::of(right)];
        if comparison.requested != Some((versions, comparison.options)) {
            sync.request = Some(([left.rope(), right.rope()], versions));
        }
        sync
    }

    fn apply_sync(&mut self, id: window::Id, tab: TabId, sync: Sync) -> Task<Message> {
        if sync.close {
            return self.close_tab(id, tab);
        }
        let loads: Vec<Task<Message>> = sync
            .load
            .iter()
            .map(|&(window, side)| self.load_tab(window, side))
            .collect();
        let Some(comparison) = self.comparison_mut(id, tab) else {
            return Task::batch(loads);
        };
        comparison.titles = sync.titles;
        comparison.notice = sync.notice;
        for (view, refresh) in comparison.views.iter().zip(sync.refresh) {
            if refresh {
                view.forget_visible();
            }
        }
        let mut tasks = loads;
        if let Some((texts, versions)) = sync.request {
            tasks.push(request_comparison(comparison, id, tab, texts, versions));
        }
        Task::batch(tasks)
    }

    /// The events of a comparison and its view.
    pub(super) fn on_compare_event(
        &mut self,
        id: window::Id,
        event: CompareEvent,
    ) -> Task<Message> {
        match event {
            CompareEvent::Editor(side, event) => self.on_side_event(id, side, event),
            CompareEvent::Report(tab, report) => {
                self.on_compare_report(id, tab, *report);
                Task::none()
            }
            CompareEvent::Next { backward } => self.jump_to_difference(id, backward),
            CompareEvent::Take { hunk, to_right } => {
                if let Some((tab, _)) = self.active_comparison(id) {
                    self.take_block(id, tab, hunk, to_right);
                }
                Task::none()
            }
            CompareEvent::ScrollTo(row) => {
                if let Some((_, comparison)) = self.active_comparison(id) {
                    comparison.views[0].scroll_to_row(row);
                }
                Task::none()
            }
            CompareEvent::Whitespace(whitespace) => {
                self.change_options(id, |options| options.whitespace = whitespace);
                Task::none()
            }
            CompareEvent::IgnoreCase(ignore_case) => {
                self.change_options(id, |options| options.ignore_case = ignore_case);
                Task::none()
            }
            CompareEvent::WithTab(other) => {
                self.dismiss(id);
                let window = self.window(id);
                let active = window.and_then(Window::document_tab);
                let other_is_document = window
                    .and_then(|window| window.tabs.get(other))
                    .is_some_and(|tab| !matches!(tab.content, Content::Compare(_)));
                if let Some(active) = active
                    && active != other
                    && other_is_document
                {
                    self.open_comparison(id, [SideSource::Tab(active), SideSource::Tab(other)]);
                }
                Task::none()
            }
            CompareEvent::FilePicked(path) => {
                path.map_or_else(Task::none, |path| self.compare_with_file(id, path))
            }
            CompareEvent::Clipboard(text) => self.compare_with_clipboard(id, text),
        }
    }

    fn on_side_event(&mut self, id: window::Id, side: Side, event: EditorEvent) -> Task<Message> {
        match event {
            EditorEvent::Action(action) => {
                if let Some((tab, _)) = self.active_comparison(id)
                    && let Some(comparison) = self.comparison_mut(id, tab)
                {
                    comparison.focus = side;
                }
                self.on_action(id, action)
            }
            // The left side carries the window's probe, the right side the
            // comparison's (see `compare_view`).
            EditorEvent::Presented if side == Side::Left => self.on_presented(id),
            EditorEvent::Presented => self.on_differences_presented(id),
            EditorEvent::VisibleLines(lines) => {
                if let Some((_, comparison)) = self.active_comparison(id) {
                    let tab = comparison.sides[side.index()].id();
                    self.show_tab_lines(tab, lines);
                }
                Task::none()
            }
        }
    }

    /// The first frame with the differences of the comparison shown has
    /// been presented: the end of the start-up measurement with `--diff`.
    fn on_differences_presented(&mut self, id: window::Id) -> Task<Message> {
        if !self.startup.measuring() {
            return Task::none();
        }
        let (Some(window), Some((_, comparison))) = (self.window(id), self.active_comparison(id))
        else {
            return Task::none();
        };
        let times = comparison.times;
        let report = ComparisonReport {
            right: self
                .side_tab(comparison, Side::Right)
                .and_then(Tab::document),
            requested: times.requested,
            compared: times.compared,
            took: times.took,
            presented: comparison.probe.presented.get(),
            differences: comparison.alignment.hunks.len(),
            exact: comparison.alignment.exact,
        };
        let line = self.startup.report(
            &window.probe,
            self.side_tab(comparison, Side::Left)
                .and_then(Tab::document),
            window.tabs.len(),
            self.interface_family,
            Some(&report),
        );
        if self.startup.bench {
            println!("{line}");
            return iced::exit();
        }
        eprintln!("{}: {line}", crate::BIN_NAME);
        Task::none()
    }

    fn on_compare_report(&mut self, id: window::Id, tab: TabId, report: DiffReport) {
        let Some(comparison) = self.comparison_mut(id, tab) else {
            return;
        };
        if report.alignment.generation <= comparison.alignment.generation {
            return;
        }
        if comparison.aligned != Some(report.versions) {
            comparison.jumped = None;
        }
        comparison.aligned = Some(report.versions);
        comparison.alignment = report.alignment;
        comparison.times.compared.get_or_insert_with(Instant::now);
        comparison.times.took.get_or_insert(report.elapsed);
    }

    fn change_options(&mut self, id: window::Id, change: impl FnOnce(&mut CompareOptions)) {
        if let Some((tab, _)) = self.active_comparison(id)
            && let Some(comparison) = self.comparison_mut(id, tab)
        {
            change(&mut comparison.options);
        }
    }

    /// F7 and Shift+F7: puts the cursor of the focused side on the next or
    /// previous difference and shows it with a few rows above.
    pub(super) fn jump_to_difference(&mut self, id: window::Id, backward: bool) -> Task<Message> {
        let Some((tab, comparison)) = self.active_comparison(id) else {
            return Task::none();
        };
        let side = comparison.focus;
        let Some(document) = self.side_tab(comparison, side).and_then(Tab::document) else {
            return Task::none();
        };
        let alignment = &comparison.alignment;
        let (line, _) = document.cursor_line_col();
        let row = match comparison.jumped {
            Some((hunk, revision))
                if revision == (document.identity(), document.revision())
                    && hunk < alignment.hunks.len() =>
            {
                alignment.hunk_rows(hunk).start
            }
            _ => alignment.row_of(side, line),
        };
        let found = if backward {
            alignment.previous_hunk(row)
        } else {
            alignment.next_hunk(row)
        };
        let Some(hunk) = found else {
            return Task::none();
        };
        let top = alignment
            .hunk_rows(hunk)
            .start
            .saturating_sub(JUMP_CONTEXT_ROWS);
        let line = hunk_lines(&alignment.hunks[hunk], side).start;
        let mut revision = None;
        if let Some(document) = self.focused_tab_mut(id).and_then(Tab::document_mut) {
            document.apply(Command::PlaceCursor {
                line,
                column: 0,
                extend: false,
            });
            revision = Some((document.identity(), document.revision()));
        }
        if let Some(comparison) = self.comparison_mut(id, tab) {
            comparison.jumped = revision.map(|revision| (hunk, revision));
            comparison.views[0].scroll_to_row(top as f64);
        }
        Task::none()
    }

    /// Alt+Right and Alt+Left: takes the difference at the cursor of the
    /// focused side over to the other side.
    pub(super) fn take_block_at_cursor(&mut self, id: window::Id, to_right: bool) -> Task<Message> {
        let Some((tab, comparison)) = self.active_comparison(id) else {
            return Task::none();
        };
        let side = comparison.focus;
        let hunk = self
            .side_tab(comparison, side)
            .and_then(Tab::document)
            .and_then(|document| {
                let (line, _) = document.cursor_line_col();
                comparison.alignment.hunk_near(side, line)
            });
        if let Some(hunk) = hunk {
            self.take_block(id, tab, hunk, to_right);
        }
        Task::none()
    }

    /// Replaces the lines of a difference on one side with those of the
    /// other side, as one undo step there. Only while the rows belong to
    /// the texts as they are; a newer result follows right after typing.
    fn take_block(&mut self, id: window::Id, tab: TabId, hunk: usize, to_right: bool) {
        let Some(edit) = self.block_edit(id, tab, hunk, to_right) else {
            return;
        };
        let target = if to_right { Side::Right } else { Side::Left };
        let source = self
            .window(id)
            .and_then(|window| window.tabs.get(tab))
            .and_then(|tab| match &tab.content {
                Content::Compare(comparison) => match &comparison.sides[target.index()] {
                    SideSource::Tab(side) => Some(*side),
                    SideSource::Own { .. } => None,
                },
                _ => None,
            });
        let side_tab = match source {
            Some(side) => self.any_tab_mut(side),
            None => self.comparison_mut(id, tab).and_then(|comparison| {
                match &mut comparison.sides[target.index()] {
                    SideSource::Own { tab, .. } => Some(&mut **tab),
                    SideSource::Tab(_) => None,
                }
            }),
        };
        let Some(side_tab) = side_tab else {
            return;
        };
        if let Some(document) = side_tab.document_mut()
            && document.apply_block_edit(&edit)
        {
            side_tab.notice = None;
            side_tab.changed_since.get_or_insert_with(Instant::now);
        }
    }

    /// The edit that takes hunk `hunk` over, if the rows are current.
    fn block_edit(
        &self,
        id: window::Id,
        tab: TabId,
        hunk: usize,
        to_right: bool,
    ) -> Option<strax_core::BlockEdit> {
        let Content::Compare(comparison) = &self.window(id)?.tabs.get(tab)?.content else {
            return None;
        };
        let documents = self.side_documents(comparison)?;
        if !comparison.current(documents.map(TextVersion::of)) {
            return None;
        }
        let hunk = comparison.alignment.hunks.get(hunk)?;
        let texts = [
            block_texts(documents[0], &hunk.a),
            block_texts(documents[1], &hunk.b),
        ];
        let lines = [
            sparse_lines(documents[0].len_lines(), hunk.a.start, &texts[0]),
            sparse_lines(documents[1].len_lines(), hunk.b.start, &texts[1]),
        ];
        let (direction, target) = if to_right {
            (Direction::AToB, documents[1])
        } else {
            (Direction::BToA, documents[0])
        };
        take_block(&lines[0], &lines[1], hunk, direction, target.line_ending())
    }

    /// Adds a comparison tab after the active tab and shows it; an equal
    /// comparison that is open already is shown instead. The next
    /// [`App::sync_comparisons`] loads the sides and compares them.
    pub(super) fn open_comparison(&mut self, id: window::Id, sides: [SideSource; 2]) {
        let Some(window) = self.window_mut(id) else {
            return;
        };
        let open = match &sides {
            [SideSource::Tab(left), SideSource::Tab(right)] => window.tabs.find(|tab| {
                matches!(&tab.content, Content::Compare(comparison)
                    if comparison.shows(*left) && comparison.shows(*right))
            }),
            _ => None,
        };
        let tab = open.unwrap_or_else(|| {
            let index = window
                .tabs
                .active_id()
                .and_then(|active| window.tabs.index_of(active))
                .map_or(window.tabs.len(), |index| index + 1);
            let mut tab = Tab::restored(TabState::default());
            tab.content = Content::Compare(Box::new(Comparison::new(sides)));
            window.tabs.insert(index, tab)
        });
        window.tabs.activate(tab);
    }

    /// `--diff`: marks the sides to load with the active tabs and shows the
    /// comparison in the window of the right side.
    pub(super) fn boot_comparison(&mut self, diff: &DiffStart) {
        let tab_at = |app: &Self, (window, tab): (usize, usize)| {
            let (id, window) = app.windows.get(window)?;
            let (tab, _) = window.tabs.iter().nth(tab)?;
            Some((*id, tab))
        };
        for &side in &diff.loads {
            if let Some((id, tab)) = tab_at(self, side) {
                if let Some(tab) = self.tab_mut(id, tab) {
                    tab.content = Content::Loading;
                }
                self.startup_tabs.push((id, tab));
            }
        }
        let [Some((_, left)), Some((id, right))] = diff.sides.map(|side| tab_at(self, side)) else {
            return;
        };
        self.open_comparison(id, [SideSource::Tab(left), SideSource::Tab(right)]);
    }

    /// Opens two files and shows them side by side in window `id`: `--diff`
    /// handed over by a second start.
    pub(super) fn compare_files(&mut self, id: window::Id, files: [PathBuf; 2]) -> Task<Message> {
        let open = self.open_files(id, files.to_vec());
        let sides = files.map(|file| self.find_open(&paths::identity(&file)));
        let [Some((_, left)), Some((_, right))] = sides else {
            return open;
        };
        self.open_comparison(id, [SideSource::Tab(left), SideSource::Tab(right)]);
        open
    }

    /// "Compare with file": asks for the file.
    pub(super) fn compare_file_dialog(&mut self, id: window::Id) -> Task<Message> {
        let mut dialog = AsyncFileDialog::new().set_title(tr("Compare with file"));
        if let Some(directory) = self.dialog_folder(id) {
            dialog = dialog.set_directory(directory);
        }
        window::run(id, move |handle| dialog.set_parent(handle).pick_file()).then(move |chosen| {
            Task::perform(chosen, move |file| {
                let path = file.map(|file| file.path().to_path_buf());
                Message::Window(id, WindowEvent::Compare(CompareEvent::FilePicked(path)))
            })
        })
    }

    /// "Compare with clipboard": asks for the clipboard.
    pub(super) fn read_clipboard_to_compare(&self, id: window::Id) -> Task<Message> {
        iced::clipboard::read().map(move |text| {
            Message::Window(id, WindowEvent::Compare(CompareEvent::Clipboard(text)))
        })
    }

    /// "Compare with file": the file opens as a tab of its own (or the tab
    /// that has it is used) and is compared with the active tab.
    fn compare_with_file(&mut self, id: window::Id, path: PathBuf) -> Task<Message> {
        let Some(active) = self.window(id).and_then(Window::document_tab) else {
            return Task::none();
        };
        let identity = paths::identity(&path);
        self.session.remember_file(identity.clone());
        let other = match self.find_open(&identity) {
            Some((_, tab)) => tab,
            None => {
                let Some(window) = self.window_mut(id) else {
                    return Task::none();
                };
                window.tabs.push(Tab::for_file(identity))
            }
        };
        if other != active {
            self.open_comparison(id, [SideSource::Tab(active), SideSource::Tab(other)]);
        }
        Task::none()
    }

    /// "Compare with clipboard": the active tab on the left, the clipboard
    /// on the right.
    fn compare_with_clipboard(&mut self, id: window::Id, text: Option<String>) -> Task<Message> {
        let Some(text) = text else {
            return Task::none();
        };
        let Some(active) = self.window(id).and_then(Window::document_tab) else {
            return Task::none();
        };
        let document = match Document::from_bytes(text.as_bytes()) {
            Loaded::Text(document) => document,
            Loaded::Binary { .. } => return Task::none(),
        };
        let own = SideSource::Own {
            id: TabId::unique(),
            tab: Box::new(Tab::with_document(document)),
            title: tr("Clipboard").into(),
        };
        self.open_comparison(id, [SideSource::Tab(active), own]);
        Task::none()
    }

    /// "Compare with saved version": the file as it is on disk on the
    /// left, the active tab with its unsaved changes on the right.
    pub(super) fn compare_with_saved(&mut self, id: window::Id) -> Task<Message> {
        let Some(tab) = self.window(id).and_then(Window::active) else {
            return Task::none();
        };
        let (Some(active), Some(path)) = (
            self.window(id).and_then(Window::document_tab),
            tab.path.clone(),
        ) else {
            return Task::none();
        };
        let title = format!("{} (saved)", tab.label());
        let own_id = TabId::unique();
        let mut saved = Tab::for_file(path.clone());
        saved.content = Content::Loading;
        let own = SideSource::Own {
            id: own_id,
            tab: Box::new(saved),
            title,
        };
        self.open_comparison(id, [own, SideSource::Tab(active)]);
        let encoding = self
            .window(id)
            .and_then(|window| window.tabs.get(active))
            .and_then(Tab::document)
            .map(|document| document.encoding().encoding.name().to_string());
        let request = LoadRequest {
            path: Some(path),
            encoding,
            backup: None,
            cursor: (0, 0),
            // The copy as saved here, not the server's file.
            remote: None,
            read_only: false,
        };
        let receiver = startup::load_later(request, self.settings.clone());
        Task::perform(receiver, move |result| Message::Loaded {
            window: id,
            tab: own_id,
            result: Box::new(result.unwrap_or_else(|_| LoadResult {
                document: Err(NotLoaded::failed(tr("Loading stopped unexpectedly."))),
                notice: None,
                took: Duration::ZERO,
                later: false,
            })),
        })
    }
}

/// Starts the thread of a comparison if it has none, and asks it to
/// compare the texts. Typing waits a moment (debounce); the first request
/// and new options do not.
fn request_comparison(
    comparison: &mut Comparison,
    id: window::Id,
    tab: TabId,
    texts: [ropey::Rope; 2],
    versions: [TextVersion; 2],
) -> Task<Message> {
    let mut task = Task::none();
    if comparison.worker.is_none() {
        let (sender, receiver) = mpsc::unbounded();
        match DiffWorker::start(move |report| sender.unbounded_send(report).is_ok()) {
            Ok(worker) => {
                comparison.worker = Some(worker);
                task = Task::run(receiver, move |report| {
                    Message::Window(
                        id,
                        WindowEvent::Compare(CompareEvent::Report(tab, Box::new(report))),
                    )
                });
            }
            Err(error) => {
                comparison.notice = Some(trf("The comparison cannot start: {}", &[&error]));
                comparison.requested = Some((versions, comparison.options));
                return Task::none();
            }
        }
    }
    let debounce = comparison
        .requested
        .is_some_and(|(_, options)| options == comparison.options);
    comparison.generation += 1;
    if let Some(worker) = &comparison.worker {
        worker.request(DiffRequest {
            generation: comparison.generation,
            texts,
            versions,
            options: comparison.options,
            debounce,
        });
    }
    comparison.requested = Some((versions, comparison.options));
    comparison.times.requested.get_or_insert_with(Instant::now);
    task
}

/// The texts of some lines of a document.
fn block_texts(document: &Document, lines: &Range<usize>) -> Vec<String> {
    document
        .lines(lines.start, lines.len())
        .map(|line| line.text.into_owned())
        .collect()
}

/// `len` lines that are empty except for `block` from line `start`: all
/// [`take_block`] reads besides the number of lines.
fn sparse_lines(len: usize, start: usize, block: &[String]) -> Vec<&str> {
    let mut lines = vec![""; len];
    for (offset, text) in block.iter().enumerate() {
        if let Some(line) = lines.get_mut(start + offset) {
            *line = text;
        }
    }
    lines
}
