//! The function list (Ctrl+R, Language › Overview › Function list; GOAL.md,
//! M30): quick open's card with the definitions of the active file instead
//! of files. The definitions come from the syntax tree of the current text,
//! found on a thread of their own because that walks the whole tree; while
//! the text is not parsed yet the card waits for the next tree. Typing
//! narrows the list, Enter or a click puts the cursor on the name.

use std::sync::Arc;

use iced::widget::operation;
use iced::{Task, window};

use strax_app::tabs::TabId;
use strax_core::{Command, Definition, Document};

use super::folder_view::{Focus, on_thread};
use super::quick_open::{FIELD, QuickOpenEvent, QuickOpenView, Source, quick_message};
use super::{App, Message};

/// A definition jumped to that was off screen shows this many lines below
/// the top, so its body is in view and a comment above it too.
const LINES_ABOVE: usize = 3;

/// At most this many definitions are offered at once, also without a
/// query: a file of 1 MiB has up to some 14 000 (Ruby, measured with
/// `syntax_bench --definitions`); the rows outside the card are not built.
pub const DEFINITION_LIMIT: usize = 20_000;

/// The definitions shown by quick open's card.
#[derive(Debug)]
pub struct Definitions {
    /// The tab they belong to.
    pub tab: TabId,
    pub found: Arc<Vec<Definition>>,
    /// The text revision they were asked for, so a tree is not walked twice.
    asked: Option<u64>,
    /// The last definition at or above the cursor: selected while nothing
    /// is typed.
    pub at_cursor: Option<usize>,
    /// The file has no syntax tree and will get none.
    pub plain: bool,
}

impl Definitions {
    fn new(tab: TabId) -> Self {
        Definitions {
            tab,
            found: Arc::default(),
            asked: None,
            at_cursor: None,
            plain: false,
        }
    }
}

impl App {
    /// Ctrl+R: opens the function list for the active tab, or puts the
    /// keyboard back into its field.
    pub(super) fn open_function_list(&mut self, id: window::Id) -> Task<Message> {
        self.search_lost_focus(id);
        let focus_field = Task::batch([operation::focus(FIELD), operation::select_all(FIELD)]);
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        let Some(tab) = window.tabs.active_id() else {
            return Task::none();
        };
        let text_shown = window
            .tabs
            .get(tab)
            .is_some_and(|shown| shown.document().is_some() && !shown.hex_shown());
        if !text_shown {
            return Task::none();
        }
        window.chrome.dismiss();
        let open = window.folder_view.quick_open.as_ref();
        if open.is_some_and(
            |view| matches!(&view.source, Source::Definitions(shown) if shown.tab == tab),
        ) {
            return focus_field;
        }
        window.folder_view.quick_open = Some(QuickOpenView::listing(Source::Definitions(
            Definitions::new(tab),
        )));
        Task::batch([focus_field, self.find_definitions(id)])
    }

    /// A new syntax tree arrived: every function list still waiting for
    /// its definitions tries again.
    pub(super) fn definitions_due(&mut self) -> Task<Message> {
        let waiting: Vec<window::Id> = self
            .windows
            .iter()
            .filter(|(_, window)| {
                window.folder_view.quick_open.as_ref().is_some_and(|view| {
                    view.listing && matches!(view.source, Source::Definitions(_))
                })
            })
            .map(|(id, _)| *id)
            .collect();
        Task::batch(waiting.into_iter().map(|id| self.find_definitions(id)))
    }

    /// Finds the definitions of the tab on a thread if its tree belongs to
    /// the current text; otherwise waits for the tree, or gives up if the
    /// file gets none.
    fn find_definitions(&mut self, id: window::Id) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        let Some(view) = window.folder_view.quick_open.as_mut() else {
            return Task::none();
        };
        let Source::Definitions(wanted) = &mut view.source else {
            return Task::none();
        };
        let Some(tab) = window.tabs.get(wanted.tab) else {
            return Task::none();
        };
        let Some(document) = tab.document() else {
            return Task::none();
        };
        let revision = document.text_revision();
        if wanted.asked == Some(revision) {
            return Task::none();
        }
        let Some((tree, text)) = document.current_syntax() else {
            if tab.syntax.is_plain() {
                wanted.plain = true;
                view.listing = false;
            }
            return Task::none();
        };
        wanted.asked = Some(revision);
        let tab = wanted.tab;
        on_thread("definitions", move || tree.definitions(&text))
            .map(move |found| quick_message(id, QuickOpenEvent::Defined { tab, found }))
    }

    /// The definitions of `tab` were found: offered in the card if it still
    /// shows that tab's.
    pub(super) fn on_defined(
        &mut self,
        id: window::Id,
        tab: TabId,
        found: Vec<Definition>,
    ) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        let cursor_line = window
            .tabs
            .get(tab)
            .and_then(|shown| shown.document())
            .map(cursor_line);
        let Some(view) = window.folder_view.quick_open.as_mut() else {
            return Task::none();
        };
        let Source::Definitions(wanted) = &mut view.source else {
            return Task::none();
        };
        if wanted.tab != tab {
            return Task::none();
        }
        wanted.at_cursor = cursor_line
            .and_then(|line| found.iter().rposition(|definition| definition.line <= line));
        view.candidates = Arc::new(
            found
                .iter()
                .map(|definition| definition.name.clone())
                .collect(),
        );
        wanted.found = Arc::new(found);
        view.listing = false;
        // Results ranked before the definitions came are stale now.
        let query = view.state.query().to_string();
        view.state.set_query(query);
        self.rank_quick_open(id)
    }

    /// Puts the cursor on the name of the chosen definition. Off screen,
    /// the definition comes near the top rather than at the bottom edge.
    pub(super) fn go_to_definition(&mut self, id: window::Id, definition: &Definition) {
        if let Some(window) = self.window_mut(id) {
            window.folder_view.focus = Focus::Text;
            if let Some(tab) = window.tabs.active() {
                let visible = tab.view.visible_lines();
                let shown =
                    visible.start <= definition.line && definition.line + LINES_ABOVE < visible.end;
                if !shown {
                    let top = definition.line.saturating_sub(LINES_ABOVE);
                    tab.view.scroll_to_row(top as f64);
                }
            }
        }
        self.edit(
            id,
            Command::PlaceCursor {
                line: definition.line,
                column: definition.column,
                extend: false,
            },
        );
    }
}

/// The line of the main cursor.
fn cursor_line(document: &Document) -> usize {
    let head = document.selections().primary().head;
    document.char_to_line_col(head).0
}
