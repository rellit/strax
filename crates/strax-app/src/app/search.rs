//! The search bar of a window: opening and closing it, searching and
//! replacing in the active document, going to a line, and counting the
//! matches on another thread. Over the hex editor it finds bytes
//! (`hex.rs`).

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use iced::Task;
use iced::futures::channel::oneshot;
use iced::widget::operation;
use iced::window;

use strax_core::{Command, Document, Matcher, TextSnapshot, parse_go_to};

use super::compare::focused_tab;
use super::workspace::Tab;
use super::{App, Message, WindowEvent};
use crate::search_bar::{
    Count, CountKey, FIND_FIELD, LINE_FIELD, Mode, REPLACE_FIELD, SearchBar, SearchEvent,
    count_matches,
};

impl App {
    /// Ctrl+F, Ctrl+H, Ctrl+G: opens the bar or switches it, focuses its
    /// field and selects the text there. A selection within one line
    /// becomes the search text.
    pub(super) fn open_search(&mut self, id: window::Id, mode: Mode) -> Task<Message> {
        // Both sit at the top right of the text.
        self.close_find_in_files(id);
        if self.edits_bytes(id) {
            return self.open_byte_search(id);
        }
        let selected = self.focused_document(id).and_then(selected_text);
        let bar = self
            .searches
            .entry(id)
            .or_insert_with(|| SearchBar::new(mode));
        // Ctrl+F keeps an open replace row.
        if !(bar.mode == Mode::Replace && mode == Mode::Find) {
            bar.mode = mode;
        }
        bar.focused = true;
        if mode != Mode::GoToLine
            && let Some(text) = selected
        {
            bar.set_pattern(text);
        }
        let field = if mode == Mode::GoToLine {
            LINE_FIELD
        } else {
            FIND_FIELD
        };
        Task::batch([operation::focus(field), operation::select_all(field)])
    }

    /// The bar over the hex editor finds bytes; neither replacing nor going
    /// to a line applies there.
    fn open_byte_search(&mut self, id: window::Id) -> Task<Message> {
        let (selected, hex_digits) = self.byte_find_start(id);
        let bar = self
            .searches
            .entry(id)
            .or_insert_with(|| SearchBar::new(Mode::Find));
        if bar.mode == Mode::GoToLine {
            bar.mode = Mode::Find;
        }
        bar.focused = true;
        bar.hex_digits = hex_digits;
        if let Some(text) = selected {
            bar.set_pattern(text);
        }
        Task::batch([
            operation::focus(FIND_FIELD),
            operation::select_all(FIND_FIELD),
        ])
    }

    /// Escape: closes the bar of a window; returns whether one was open.
    pub(super) fn close_search(&mut self, id: window::Id) -> bool {
        self.searches.remove(&id).is_some()
    }

    pub(super) fn on_search_event(&mut self, id: window::Id, event: SearchEvent) -> Task<Message> {
        if matches!(
            event,
            SearchEvent::Pattern(_) | SearchEvent::ToggleHexDigits
        ) && self.edits_bytes(id)
        {
            self.forget_byte_find(id);
        }
        let Some(bar) = self.searches.get_mut(&id) else {
            return Task::none();
        };
        match event {
            SearchEvent::Pattern(pattern) => {
                bar.focused = true;
                bar.set_pattern(pattern);
            }
            SearchEvent::Replacement(replacement) => {
                bar.focused = true;
                bar.replacement = replacement;
            }
            SearchEvent::Line(line) => {
                bar.focused = true;
                bar.line = line;
            }
            SearchEvent::Toggle(option) => bar.toggle(option),
            SearchEvent::ToggleHexDigits => bar.hex_digits = !bar.hex_digits,
            SearchEvent::ToggleReplace => {
                if bar.mode == Mode::Replace {
                    bar.mode = Mode::Find;
                } else {
                    bar.mode = Mode::Replace;
                    return operation::focus(REPLACE_FIELD);
                }
            }
            SearchEvent::Counted(count) => {
                if bar.counting.as_ref() == Some(&count.key) {
                    bar.count = Some(count);
                }
            }
            SearchEvent::Close => {
                self.searches.remove(&id);
            }
            SearchEvent::Next => return self.find_step(id, false),
            SearchEvent::Previous => return self.find_step(id, true),
            SearchEvent::Submit => return self.find_step(id, self.shift_held),
            SearchEvent::ReplaceNext => self.replace(id, false),
            SearchEvent::ReplaceAll => self.replace(id, true),
            SearchEvent::GoToLine => self.go_to_line(id),
        }
        Task::none()
    }

    /// F3 and Shift+F3: the next or previous match; without a search text
    /// the bar opens.
    pub(super) fn find_from_keys(&mut self, id: window::Id, backward: bool) -> Task<Message> {
        let bytes = self.edits_bytes(id);
        let ready = self.searches.get(&id).is_some_and(|bar| {
            if bytes {
                !bar.query.pattern.is_empty()
            } else {
                bar.matcher().is_some()
            }
        });
        if !ready {
            return self.open_search(id, Mode::Find);
        }
        self.find_step(id, backward)
    }

    /// Whether the bar has the keyboard although Tab reached the editor:
    /// none of its fields has the focus (an option was clicked).
    pub(super) fn search_has_focus(&self, id: window::Id) -> bool {
        self.searches.get(&id).is_some_and(|bar| bar.focused)
    }

    /// Tab while the bar has the keyboard but none of its fields: back to
    /// its first field. Between the fields Tab moves in the bar itself
    /// (`FocusArea::field_group`).
    pub(super) fn refocus_search(&self, id: window::Id) -> Task<Message> {
        let line = self
            .searches
            .get(&id)
            .is_some_and(|bar| bar.mode == Mode::GoToLine);
        operation::focus(if line { LINE_FIELD } else { FIND_FIELD })
    }

    /// A click in the text takes the focus from the bar.
    pub(super) fn search_lost_focus(&mut self, id: window::Id) {
        if let Some(bar) = self.searches.get_mut(&id) {
            bar.focused = false;
        }
    }

    fn find_step(&mut self, id: window::Id, backward: bool) -> Task<Message> {
        if self.edits_bytes(id) {
            let Some(bar) = self.searches.get(&id) else {
                return Task::none();
            };
            let (pattern, hex_digits) = (bar.query.pattern.clone(), bar.hex_digits);
            return self.find_in_bytes(id, &pattern, hex_digits, backward);
        }
        let Some(bar) = self.searches.get(&id).filter(|bar| bar.matcher().is_some()) else {
            return Task::none();
        };
        let query = bar.query.clone();
        let command = if backward {
            Command::FindPrevious(query)
        } else {
            Command::FindNext(query)
        };
        self.edit(id, command);
        Task::none()
    }

    fn replace(&mut self, id: window::Id, all: bool) {
        let Some(bar) = self.searches.get(&id).filter(|bar| bar.matcher().is_some()) else {
            return;
        };
        let (query, replacement) = (bar.query.clone(), bar.replacement.clone());
        let command = if all {
            Command::ReplaceAll { query, replacement }
        } else {
            Command::ReplaceNext { query, replacement }
        };
        self.edit(id, command);
    }

    /// Puts the cursor on the line typed into the bar and closes it.
    fn go_to_line(&mut self, id: window::Id) {
        let Some((line, column)) = self
            .searches
            .get(&id)
            .and_then(|bar| parse_go_to(&bar.line))
        else {
            return;
        };
        self.edit(
            id,
            Command::PlaceCursor {
                line,
                column,
                extend: false,
            },
        );
        self.searches.remove(&id);
    }

    /// Starts counting for every open bar whose count no longer fits the
    /// query, the text or the selection.
    pub(super) fn refresh_searches(&mut self) -> Task<Message> {
        let mut tasks = Vec::new();
        for (id, window) in &self.windows {
            let Some(bar) = self.searches.get_mut(id) else {
                continue;
            };
            // The hex editor shows where its search stands instead.
            if window.active().is_some_and(|tab| tab.hex.is_some()) {
                bar.count = None;
                bar.counting = None;
                continue;
            }
            // In a comparison the focused side.
            let (Some(tab), Some(document)) = (
                window.focused_id(),
                focused_tab(&self.windows, window).and_then(Tab::document),
            ) else {
                continue;
            };
            let Some(matcher) = bar.find_marks().map(|marks| marks.matcher.clone()) else {
                bar.count = None;
                bar.counting = None;
                continue;
            };
            let key = CountKey {
                tab,
                text_revision: document.text_revision(),
                generation: bar.generation,
                selection: document.selections().primary().range(),
            };
            if bar.counting.as_ref() == Some(&key) {
                continue;
            }
            bar.counting = Some(key.clone());
            let request = CountRequest {
                snapshot: document.text_snapshot(),
                matcher,
                key,
                latest: bar.latest_count.clone(),
            };
            tasks.push(count_in_background(*id, request));
        }
        Task::batch(tasks)
    }
}

/// The text of the primary selection if it lies within one line.
pub(super) fn selected_text(document: &Document) -> Option<String> {
    let primary = document.selections().primary();
    if primary.is_empty() {
        return None;
    }
    let (line, start) = document.char_to_line_col(primary.start());
    let (end_line, end) = document.char_to_line_col(primary.end());
    (line == end_line).then(|| {
        document
            .line(line)
            .text
            .chars()
            .skip(start)
            .take(end - start)
            .collect()
    })
}

struct CountRequest {
    snapshot: TextSnapshot,
    matcher: Matcher,
    key: CountKey,
    /// The number of the newest request of the bar; older ones stop.
    latest: Arc<AtomicU64>,
}

/// Counts on a thread of its own; a newer request of the same bar stops it.
fn count_in_background(id: window::Id, request: CountRequest) -> Task<Message> {
    let mine = request.latest.fetch_add(1, Ordering::Relaxed) + 1;
    let (sender, receiver) = oneshot::channel();
    let spawned = std::thread::Builder::new()
        .name("strax-count".into())
        .spawn(move || {
            let CountRequest {
                snapshot,
                matcher,
                key,
                latest,
            } = request;
            let text: String = snapshot.chunks().collect();
            let cancelled = || latest.load(Ordering::Relaxed) != mine;
            if let Some((total, current)) =
                count_matches(&text, &matcher, key.selection.clone(), cancelled)
            {
                let _ = sender.send(Count {
                    key,
                    total,
                    current,
                });
            }
        });
    if spawned.is_err() {
        // No thread: the counter keeps showing that it is counting.
        return Task::none();
    }
    Task::perform(receiver, Result::ok).and_then(move |count| {
        Task::done(Message::Window(
            id,
            WindowEvent::Search(SearchEvent::Counted(count)),
        ))
    })
}
