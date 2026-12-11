//! Syntax colours in the windows: the syntax thread
//! ([`strax_app::syntax_thread`]) starts after the first frame; after each
//! update every loaded document is opened there and its text changes,
//! language and visible lines follow; its reports become the highlights the
//! editor draws and the tree the typing rules use.

use std::collections::HashSet;
use std::ops::Range;

use iced::Task;
use iced::futures::channel::mpsc;
use iced::window;

use strax_app::highlights::Highlights;
use strax_app::paths;
use strax_app::syntax_thread::{DocumentKey, Report, Request, SyntaxThread};
use strax_app::tabs::TabId;
use strax_core::{Grammars, Language};

use super::compare::own_sides_mut;
use super::workspace::{Content, Tab, Window};
use super::{App, Message};

/// The syntax state of one tab.
#[derive(Debug, Default)]
pub struct TabSyntax {
    /// The document's key on the syntax thread, once it is open there.
    key: Option<DocumentKey>,
    /// The language and text revision the thread has.
    language: Option<Language>,
    revision: u64,
    /// The lines the editor shows.
    visible: Range<usize>,
    /// The lines a second view of the tab shows (GOAL.md, M29).
    also: Option<Range<usize>>,
    /// The lines the document map shows (M30); they get colours too.
    map: Option<Range<usize>>,
    /// The latest spans; the editor draws them, mapped to newer text.
    pub highlights: Option<Highlights>,
    /// The thread said the document gets no syntax tree: no grammar for
    /// its language, too large, or the grammar failed.
    plain: bool,
}

impl TabSyntax {
    /// The lines to colour at the place the editor shows: its lines and
    /// those of the document map beside it.
    fn shown(&self) -> Range<usize> {
        match &self.map {
            Some(map) => self.visible.start.min(map.start)..self.visible.end.max(map.end),
            None => self.visible.clone(),
        }
    }

    /// Whether the document has no syntax tree and will get none until its
    /// language or text changes.
    pub fn is_plain(&self) -> bool {
        self.plain
    }

    /// The lines the editor of the tab shows, as the thread knows them.
    pub fn visible(&self) -> Range<usize> {
        self.visible.clone()
    }
}

/// The syntax thread and the documents open there.
#[derive(Debug, Default)]
pub struct SyntaxState {
    thread: Option<SyntaxThread>,
    next_key: DocumentKey,
    open: HashSet<DocumentKey>,
}

impl App {
    /// After the first frame: starts the syntax thread with the grammar
    /// folders and opens the loaded documents there.
    pub(super) fn start_syntax(&mut self) -> Task<Message> {
        let config = self.folders.as_ref().map(|folders| folders.config.clone());
        let executable = std::env::current_exe().ok();
        let roots = paths::grammar_roots(config.as_deref(), executable.as_deref());
        let (sender, receiver) = mpsc::unbounded();
        let started = SyntaxThread::start(Grammars::new(roots), move |report| {
            sender.unbounded_send(report).is_ok()
        });
        match started {
            Ok(thread) => self.syntax.thread = Some(thread),
            Err(error) => {
                self.log(&format!("no syntax thread: {error}"));
                return Task::none();
            }
        }
        self.sync_syntax();
        Task::run(receiver, Message::Syntax)
    }

    /// After every update: opens new documents on the syntax thread, sends
    /// text changes and new languages, and closes what is gone. Cheap when
    /// nothing changed: one comparison per loaded tab.
    pub(super) fn sync_syntax(&mut self) {
        let Some(thread) = &self.syntax.thread else {
            return;
        };
        let mut seen = HashSet::new();
        for (_, window) in &mut self.windows {
            for (_, tab) in window.tabs.iter_mut() {
                if let Some(key) = sync_tab(thread, &mut self.syntax.next_key, tab) {
                    seen.insert(key);
                }
                // The documents of a comparison's own (clipboard, saved
                // version) get colours too.
                for own in own_sides_mut(tab) {
                    if let Some(key) = sync_tab(thread, &mut self.syntax.next_key, own) {
                        seen.insert(key);
                    }
                }
            }
        }
        for gone in self.syntax.open.difference(&seen) {
            thread.send(Request::Close { key: *gone });
        }
        self.syntax.open = seen;
    }

    /// The editor of window `id` shows `lines` of its active tab.
    pub(super) fn on_visible_lines(
        &mut self,
        id: window::Id,
        lines: Range<usize>,
    ) -> Task<Message> {
        let thread = self.syntax.thread.as_ref();
        let Some(tab) = self
            .windows
            .iter_mut()
            .find(|(window, _)| *window == id)
            .and_then(|(_, window)| window.tabs.active_mut())
        else {
            return Task::none();
        };
        tab.syntax.visible = lines;
        if let (Some(key), Some(thread)) = (tab.syntax.key, thread) {
            thread.send(Request::Show {
                key,
                lines: tab.syntax.shown(),
                also: tab.syntax.also.clone(),
            });
        }
        Task::none()
    }

    /// The document map beside tab `tab` of window `id` shows `lines`.
    pub(super) fn on_map_lines(
        &mut self,
        id: window::Id,
        tab: TabId,
        lines: Range<usize>,
    ) -> Task<Message> {
        let thread = self.syntax.thread.as_ref();
        let Some(tab) = self
            .windows
            .iter_mut()
            .find(|(window, _)| *window == id)
            .and_then(|(_, window)| window.tabs.get_mut(tab))
        else {
            return Task::none();
        };
        if tab.syntax.map.as_ref() == Some(&lines) {
            return Task::none();
        }
        tab.syntax.map = Some(lines);
        if let (Some(key), Some(thread)) = (tab.syntax.key, thread) {
            thread.send(Request::Show {
                key,
                lines: tab.syntax.shown(),
                also: tab.syntax.also.clone(),
            });
        }
        Task::none()
    }

    /// The document map is off: only the editors' lines get colours
    /// again, from their next report on.
    pub(super) fn forget_map_lines(&mut self) {
        for (_, window) in self.windows.iter_mut() {
            for (_, tab) in window.tabs.iter_mut() {
                if tab.syntax.map.take().is_some() {
                    tab.view.forget_visible();
                }
            }
        }
    }

    /// The second view shows `lines` of the active tab `tab` at another
    /// place (`None`: no longer): colours for both places (GOAL.md, M29).
    pub(super) fn show_also_lines(
        &mut self,
        id: window::Id,
        tab: TabId,
        lines: Option<Range<usize>>,
    ) {
        let thread = self.syntax.thread.as_ref();
        let Some(tab) = self
            .windows
            .iter_mut()
            .find(|(window, _)| *window == id)
            .and_then(|(_, window)| window.tabs.get_mut(tab))
        else {
            return;
        };
        if tab.syntax.also == lines {
            return;
        }
        tab.syntax.also = lines.clone();
        if let (Some(key), Some(thread)) = (tab.syntax.key, thread) {
            thread.send(Request::Show {
                key,
                lines: tab.syntax.shown(),
                also: lines,
            });
        }
    }

    /// The second view shows `lines` of tab `tab`, not the active one.
    pub(super) fn show_lines_of(&mut self, id: window::Id, tab: TabId, lines: Range<usize>) {
        let thread = self.syntax.thread.as_ref();
        let Some(tab) = self
            .windows
            .iter_mut()
            .find(|(window, _)| *window == id)
            .and_then(|(_, window)| window.tabs.get_mut(tab))
        else {
            return;
        };
        tab.syntax.visible = lines.clone();
        tab.syntax.also = None;
        if let (Some(key), Some(thread)) = (tab.syntax.key, thread) {
            thread.send(Request::Show {
                key,
                lines,
                also: None,
            });
        }
    }

    /// No second place in the tabs of window `id` any more: the colours
    /// follow the first one only. The views report their lines again.
    pub(super) fn forget_also_lines(&mut self, id: window::Id) {
        let tabs: Vec<TabId> = self
            .window(id)
            .map(|window| {
                let with_also = window
                    .tabs
                    .iter()
                    .filter(|(_, tab)| tab.syntax.also.is_some());
                with_also.map(|(tab, _)| tab).collect()
            })
            .unwrap_or_default();
        for tab in tabs {
            self.show_also_lines(id, tab, None);
        }
    }

    /// A side of a comparison shows `lines` of tab `id`, a tab of any
    /// window or a comparison's own side. The tab's own view reports its
    /// lines again when it is shown next.
    pub(super) fn show_tab_lines(&mut self, id: TabId, lines: Range<usize>) {
        let thread = self.syntax.thread.as_ref();
        let Some(tab) = self
            .windows
            .iter_mut()
            .find_map(|(_, window)| side_tab_mut(window, id))
        else {
            return;
        };
        tab.view.forget_visible();
        tab.syntax.visible = lines.clone();
        if let (Some(key), Some(thread)) = (tab.syntax.key, thread) {
            thread.send(Request::Show {
                key,
                lines,
                also: tab.syntax.also.clone(),
            });
        }
    }

    /// A report of the syntax thread.
    pub(super) fn on_syntax_report(&mut self, report: Report) -> Task<Message> {
        match report {
            Report::Parsed(parsed) => {
                if let Some(tab) = self.syntax_tab(parsed.key) {
                    if let Some(document) = tab.document_mut() {
                        document.set_syntax_tree(parsed.tree, parsed.text_revision);
                    }
                    tab.syntax.highlights = Some(parsed.highlights);
                    tab.syntax.plain = false;
                }
            }
            Report::Plain { key } => {
                if let Some(tab) = self.syntax_tab(key) {
                    tab.syntax.highlights = None;
                    tab.syntax.plain = true;
                }
            }
            Report::Lexed { key, highlights } => {
                // Colours without a syntax tree (an own language).
                if let Some(tab) = self.syntax_tab(key) {
                    tab.syntax.highlights = Some(highlights);
                    tab.syntax.plain = true;
                }
            }
            Report::Problem { message, .. } => {
                self.log(&format!("syntax: {message}"));
                return Task::none();
            }
        }
        self.definitions_due()
    }

    /// The own languages were read again: documents in one start over on
    /// the syntax thread, with the language as the file now says.
    pub(super) fn restart_custom_syntax(&mut self) {
        for (_, window) in &mut self.windows {
            for (_, tab) in window.tabs.iter_mut() {
                let custom = tab
                    .document()
                    .is_some_and(|document| matches!(document.language(), Language::Custom(_)));
                if custom {
                    tab.syntax.language = None;
                }
            }
        }
    }

    fn syntax_tab(&mut self, key: DocumentKey) -> Option<&mut Tab> {
        self.windows
            .iter_mut()
            .flat_map(|(_, window)| window.tabs.iter_mut())
            .find_map(|(_, tab)| {
                if tab.syntax.key == Some(key) {
                    return Some(tab);
                }
                own_sides_mut(tab).find(|own| own.syntax.key == Some(key))
            })
    }
}

/// Tab `id` of a window, or a comparison's own side with this id.
fn side_tab_mut(window: &mut Window, id: TabId) -> Option<&mut Tab> {
    if window.tabs.get(id).is_some() {
        return window.tabs.get_mut(id);
    }
    App::own_side_mut(window, id)
}

/// Brings the syntax thread up to date with one tab; its key if the tab
/// has a document there.
fn sync_tab(
    thread: &SyntaxThread,
    next_key: &mut DocumentKey,
    tab: &mut Tab,
) -> Option<DocumentKey> {
    let syntax = &mut tab.syntax;
    let Content::Ready(document) = &mut tab.content else {
        // Closed, unloaded or failed: the thread forgets it.
        syntax.key = None;
        syntax.highlights = None;
        return None;
    };
    let language = document.language();
    let key = match syntax.key {
        // A document that does not record its changes is new to the thread
        // (loaded or reloaded), as is one in another language.
        Some(key) if document.records_text_changes() && syntax.language == Some(language) => key,
        known => {
            let key = known.unwrap_or_else(|| {
                *next_key += 1;
                *next_key
            });
            document.record_text_changes();
            let _ = document.take_text_changes();
            thread.send(Request::Open {
                key,
                language,
                text: document.rope(),
                text_revision: document.text_revision(),
                visible: syntax.visible.clone(),
            });
            syntax.key = Some(key);
            syntax.language = Some(language);
            syntax.revision = document.text_revision();
            syntax.plain = false;
            if known.is_some() {
                syntax.highlights = None;
            }
            return Some(key);
        }
    };
    if syntax.revision != document.text_revision() {
        thread.send(Request::Change {
            key,
            changes: document.take_text_changes(),
            text: document.rope(),
            text_revision: document.text_revision(),
        });
        syntax.revision = document.text_revision();
    }
    Some(key)
}
