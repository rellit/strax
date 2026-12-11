//! The hex editor of a tab (GOAL.md, M18 and M19): Tools › Bytes › Hex
//! editor shows the active tab's bytes as the hex extension renders them,
//! instead of its text; again, the text. A tab without unsaved changes
//! shows its file on disk, read as far as the screen needs it; one with
//! unsaved changes or without a file shows the bytes saving would write. A
//! file that looks binary opens with a notice and a button for this view.
//!
//! The bytes can be changed on both sides, as hex digits and as
//! characters ([`ByteEditor`]): the application holds the edits, the
//! extension only draws them. Saving writes the bytes; a text tab reads
//! its text again from the saved file. Hiding the view turns changed
//! bytes into the tab's text if they are valid in its encoding; otherwise,
//! and for a file that is not shown as text, Strax asks to save them
//! first. So does quitting, which keeps unsaved text but not bytes.
//!
//! Selected bytes can be copied, cut and pasted (M20): as hex digits on
//! the digits side, as characters on the other. The search bar finds hex
//! digits or text in the bytes with their edits, on a thread of its own,
//! so a large file keeps the window responsive.
//!
//! The extension runs on the extension thread, which starts with the first
//! view; nothing of it runs before the first frame. A view that fails or
//! stops is closed and says why in the tab's notice.

use std::io;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use iced::font::Weight;
use iced::futures::channel::{mpsc, oneshot};
use iced::widget::{button, column, container, row, text};
use iced::{Alignment, Element, Length, Task, window};

use strax_app::byte_editor::{ByteCursor, ByteEditor, ByteInput, Outcome, Side};
use strax_app::extension_thread::{Bytes, ExtensionThread, Report, ViewKey};
use strax_app::locale::{tr, trf};
use strax_app::paths;
use strax_app::tabs::TabId;
use strax_app::view_lines::ViewLines;
use strax_core::extension::{Limits, Source};
use strax_core::{ByteDirection, Document, HexError, find_bytes, format_hex, parse_hex};

use super::look::{self, Look};
use super::workspace::{AfterHex, Content, HexSource, Prompt, Question, Tab, TabHex, Window};
use super::{App, Message, WindowEvent};
use crate::extension_view::{ExtensionView, ViewCursor, ViewEvent};

/// The view the hex extension offers (`extensions/hex/extension.toml`).
const HEX_VIEW: &str = "hex";
/// The header above the bytes; the search bar sits below it.
pub(super) const HEADER_HEIGHT: f32 = 30.0;
const CLOSE_SIZE: f32 = 24.0;

/// The longest selection the search bar takes as its text.
const MAX_FIND_PREFILL: u64 = 64;

/// What the hex view and the notice of a binary file report.
#[derive(Debug, Clone)]
pub enum HexEvent {
    View(ViewEvent),
    /// The × of the header: the text again.
    Close,
    /// The button of a binary file's notice.
    Show,
    /// The search thread is through.
    Found(Found),
}

/// Where the search for bytes of a hex editor stands.
#[derive(Debug, Default)]
pub struct ByteFind {
    /// What the search bar shows instead of a count.
    status: String,
    /// The number of the newest search; older ones stop, and their
    /// results are dropped. Changed bytes count up too.
    latest: Arc<AtomicU64>,
}

impl ByteFind {
    /// What the search bar shows: where the last match is, or why there is
    /// none.
    pub fn status(&self) -> &str {
        &self.status
    }

    /// Stops a running search and forgets the last result.
    fn forget(&mut self) {
        self.latest.fetch_add(1, Ordering::Relaxed);
        self.status.clear();
    }
}

/// The result of a search for bytes.
#[derive(Debug, Clone)]
pub struct Found {
    key: ViewKey,
    /// The search's number in [`ByteFind::latest`].
    search: u64,
    result: FindResult,
}

#[derive(Debug, Clone)]
enum FindResult {
    /// The bytes at `range`; `wrapped` when the search went on at the
    /// other end.
    At {
        range: Range<u64>,
        wrapped: bool,
    },
    Missing,
    Failed(String),
}

/// The extension thread, from the first view on.
#[derive(Debug, Default)]
pub struct Extensions {
    thread: Option<ExtensionThread>,
    next_key: ViewKey,
}

impl App {
    /// Tools › Bytes › Hex editor: the active tab's bytes instead of its
    /// text, or its text again.
    pub(super) fn toggle_hex(&mut self, id: window::Id) -> Task<Message> {
        let Some(tab) = self.window(id).and_then(|window| window.tabs.active_id()) else {
            return Task::none();
        };
        if self.tab_mut(id, tab).is_some_and(|tab| tab.hex_shown()) {
            self.hide_hex(id, tab)
        } else {
            self.open_hex(id, tab, None)
        }
    }

    /// Hides the hex view of a tab. Changed bytes become its text if they
    /// can; otherwise Strax asks to save them first.
    fn hide_hex(&mut self, id: window::Id, tab_id: TabId) -> Task<Message> {
        if self.tab_mut(id, tab_id).is_some_and(|tab| tab.hex_dirty()) {
            self.load_now(id, tab_id);
        }
        let Some(tab) = self.tab_mut(id, tab_id) else {
            return Task::none();
        };
        if !tab.hex_dirty() || hex_into_text(tab) {
            tab.hex = None;
        } else {
            self.ask_save_hex(id, tab_id, AfterHex::Hide);
        }
        Task::none()
    }

    /// Opens the hex view of a tab, with the cursor and the top line of
    /// `resume`; a tab without bytes to show (a comparison, a new tab
    /// still loading) says why.
    fn open_hex(
        &mut self,
        id: window::Id,
        tab_id: TabId,
        resume: Option<(ByteCursor, u64)>,
    ) -> Task<Message> {
        let Some(tab) = self.tab_mut(id, tab_id) else {
            return Task::none();
        };
        let (source, bytes) = match hex_bytes(tab) {
            Ok(bytes) => bytes,
            Err(reason) => {
                tab.notice = Some(reason);
                return Task::none();
            }
        };
        let (thread, listen) = match self.extension_thread() {
            Ok(started) => started,
            Err(reason) => {
                if let Some(tab) = self.tab_mut(id, tab_id) {
                    tab.notice = Some(reason);
                }
                return Task::none();
            }
        };
        self.extensions.next_key += 1;
        let key = self.extensions.next_key;
        let file = match &bytes {
            Bytes::File(path) => Some(path.clone()),
            Bytes::Memory(_) | Bytes::Text(_) => None,
        };
        let handle = thread.open(key, HEX_VIEW, bytes);
        if let Some(tab) = self.tab_mut(id, tab_id) {
            tab.notice = None;
            tab.hex = Some(TabHex {
                handle,
                source,
                file,
                opened: None,
                lines: ViewLines::default(),
                editor: None,
                resume,
                find: ByteFind::default(),
            });
        }
        listen
    }

    /// Asks whether to save the changed bytes of a tab before `then`.
    fn ask_save_hex(&mut self, id: window::Id, tab_id: TabId, then: AfterHex) {
        let Some(window) = self.window_mut(id) else {
            return;
        };
        let Some(tab) = window.tabs.get(tab_id) else {
            return;
        };
        let label = tab.label();
        let question = match then {
            AfterHex::Hide => tr("Save them before the hex editor closes?"),
            AfterHex::Quit => tr(
                "Strax keeps unsaved text until the next start, but not bytes. Save them before quitting?",
            ),
        };
        let text = match &tab.content {
            Content::Ready(document) => trf(
                "The bytes changed in {} are not valid text in {}, so the text cannot take them. {}",
                &[&label, &document.encoding().encoding.name(), &question],
            ),
            _ => trf(
                "The bytes changed in {} are not saved. {}",
                &[&label, &question],
            ),
        };
        window.tabs.activate(tab_id);
        window.prompt = Some(Prompt {
            tab: tab_id,
            question: Question::SaveHex { then },
            text,
        });
    }

    /// The answer to [`Question::SaveHex`]: save or drop the bytes, then
    /// hide the view or go on quitting.
    pub(super) fn answer_save_hex(
        &mut self,
        id: window::Id,
        tab_id: TabId,
        then: AfterHex,
        save: bool,
    ) -> Task<Message> {
        let saved = if save {
            self.save_hex(id, tab_id, None, false)
        } else {
            Task::none()
        };
        let Some(tab) = self.tab_mut(id, tab_id) else {
            return saved;
        };
        if tab.hex_dirty() && save {
            // Not saved yet: a file name is being asked for, or saving
            // failed and the notice says why.
            return saved;
        }
        tab.hex = None;
        match then {
            AfterHex::Hide => saved,
            AfterHex::Quit => Task::batch([saved, self.request_quit()]),
        }
    }

    /// Quits after asking about bytes changed in hex editors that cannot
    /// become text (see [`App::quit`] for the rest).
    pub(super) fn request_quit(&mut self) -> Task<Message> {
        match self.hex_left_for_exit() {
            Some((id, tab)) => {
                self.ask_save_hex(id, tab, AfterHex::Quit);
                window::gain_focus(id)
            }
            None => self.quit(),
        }
    }

    /// Before quitting: bytes changed in hex editors become the text of
    /// their tabs where they can, which the session keeps as unsaved text.
    /// Returns the first tab whose bytes cannot.
    pub(super) fn hex_left_for_exit(&mut self) -> Option<(window::Id, TabId)> {
        let dirty: Vec<(window::Id, TabId)> = self
            .windows
            .iter()
            .flat_map(|(id, window)| {
                window
                    .tabs
                    .iter()
                    .filter(|(_, tab)| tab.hex_dirty())
                    .map(move |(tab, _)| (*id, tab))
            })
            .collect();
        for (id, tab_id) in dirty {
            self.load_now(id, tab_id);
            if let Some(tab) = self.tab_mut(id, tab_id)
                && !hex_into_text(tab)
            {
                return Some((id, tab_id));
            }
        }
        None
    }

    /// Saves the bytes of a tab's hex editor to its file, or to `path`
    /// (Save As); asks for a file name when it has none. A text tab reads
    /// its text again from the saved file, and the view opens again on it
    /// with the cursor where it was. With `then_close` the tab closes
    /// after saving.
    pub(super) fn save_hex(
        &mut self,
        id: window::Id,
        tab_id: TabId,
        path: Option<PathBuf>,
        then_close: bool,
    ) -> Task<Message> {
        let Some(tab) = self.tab_mut(id, tab_id) else {
            return Task::none();
        };
        let target = path
            .or_else(|| {
                tab.document()
                    .and_then(Document::path)
                    .map(Path::to_path_buf)
            })
            .or_else(|| tab.path.clone());
        let Some(target) = target else {
            return self.save_as_dialog(id, tab_id, then_close);
        };
        let Some(hex) = tab.hex.as_mut() else {
            return Task::none();
        };
        let Some(editor) = hex.editor.as_mut() else {
            return Task::none();
        };
        if let Err(error) = editor.save(&target) {
            tab.notice = Some(trf("Not saved: {}", &[&error]));
            if let Some(window) = self.window_mut(id) {
                window.closing = false;
            }
            return Task::none();
        }
        let resume = (editor.cursor(), hex.lines.top());
        tab.hex = None;
        if matches!(tab.content, Content::Ready(_)) {
            // The text as the saved file holds it; the old text and its
            // recovery copy are out of date.
            tab.restored = tab.state();
            tab.content = Content::Waiting;
            tab.backup_revision = None;
            tab.changed_since = None;
        }
        let backup = tab.backup.take();
        if let Some(name) = backup {
            self.remove_backup(name);
        }
        self.saved_to(id, tab_id, Some(paths::identity(&target)));
        if then_close {
            let close = self.close_tab(id, tab_id);
            return Task::batch([close, self.continue_closing(id)]);
        }
        let load = self.load_tab(id, tab_id);
        let reopen = self.open_hex(id, tab_id, Some(resume));
        Task::batch([load, reopen])
    }

    /// A key or a click for the bytes of the active tab's hex editor.
    pub(super) fn on_byte_input(&mut self, id: window::Id, input: ByteInput) -> Task<Message> {
        let Some(tab) = self
            .window_mut(id)
            .and_then(|window| window.tabs.active_mut())
        else {
            return Task::none();
        };
        let Some(hex) = tab.hex.as_mut() else {
            return Task::none();
        };
        let Some(editor) = hex.editor.as_mut() else {
            return Task::none();
        };
        match editor.apply(input) {
            Ok(outcome) => after_input(hex, outcome),
            Err(error) => tab.notice = Some(trf("The bytes could not be read: {}", &[&error])),
        }
        Task::none()
    }

    /// Copy and Cut in the hex editor: the selected bytes as the side the
    /// cursor is on shows them.
    pub(super) fn copy_bytes(&mut self, id: window::Id, cut: bool) -> Task<Message> {
        let Some(tab) = self
            .window_mut(id)
            .and_then(|window| window.tabs.active_mut())
        else {
            return Task::none();
        };
        let Some(hex) = tab.hex.as_mut() else {
            return Task::none();
        };
        let Some(editor) = hex.editor.as_mut() else {
            return Task::none();
        };
        let copied = if cut {
            editor.cut().map(|cut| {
                cut.map(|(text, outcome)| {
                    after_input(hex, outcome);
                    text
                })
            })
        } else {
            editor.copy()
        };
        match copied {
            Ok(Some(text)) => {
                // What Paste in the text knows of the last copy is stale.
                self.last_copy = None;
                iced::clipboard::write(text)
            }
            Ok(None) => Task::none(),
            Err(error) => {
                tab.notice = Some(trf("Not copied: {}", &[&error]));
                Task::none()
            }
        }
    }

    /// Paste in the hex editor: hex digits on the digits side, text on the
    /// characters side; anything else says why in the header.
    pub(super) fn paste_bytes(&mut self, id: window::Id, text: &str) {
        let Some(tab) = self
            .window_mut(id)
            .and_then(|window| window.tabs.active_mut())
        else {
            return;
        };
        let Some(hex) = tab.hex.as_mut() else {
            return;
        };
        let Some(editor) = hex.editor.as_mut() else {
            return;
        };
        match editor.paste(text) {
            Ok(outcome) => {
                after_input(hex, outcome);
                tab.notice = None;
            }
            Err(error) => {
                tab.notice = Some(trf(
                    "Not pasted: {}. The hex side takes hex digits such as 48 65; Tab goes to the characters side, which takes text.",
                    &[&error],
                ));
            }
        }
    }

    /// The search bar opens over the hex editor: the text it starts with
    /// (a short selection, as hex digits unless it is printable text on
    /// the characters side) and whether it is hex digits (on the digits
    /// side). Forgets the last search.
    pub(super) fn byte_find_start(&mut self, id: window::Id) -> (Option<String>, bool) {
        let Some(hex) = self
            .window_mut(id)
            .and_then(|window| window.tabs.active_mut())
            .and_then(|tab| tab.hex.as_mut())
        else {
            return (None, true);
        };
        hex.find.forget();
        let Some(editor) = hex.editor.as_mut() else {
            return (None, true);
        };
        let digits = editor.cursor().side == Side::Digits;
        let short = editor
            .selection()
            .is_some_and(|range| range.end - range.start <= MAX_FIND_PREFILL);
        let bytes = short
            .then(|| editor.selected_bytes().ok().flatten())
            .flatten();
        let Some(bytes) = bytes else {
            return (None, digits);
        };
        let printable = bytes.iter().all(|byte| (0x20..=0x7e).contains(byte));
        if digits || !printable {
            (Some(format_hex(&bytes)), true)
        } else {
            // Printable ASCII is UTF-8 as it is.
            (Some(String::from_utf8_lossy(&bytes).into_owned()), false)
        }
    }

    /// The search text changed: the last result no longer fits it.
    pub(super) fn forget_byte_find(&mut self, id: window::Id) {
        if let Some(hex) = self
            .window_mut(id)
            .and_then(|window| window.tabs.active_mut())
            .and_then(|tab| tab.hex.as_mut())
        {
            hex.find.forget();
        }
    }

    /// Finds `pattern` (hex digits with `hex_digits`, else text as UTF-8)
    /// in the bytes of the active tab's hex editor, after the selection or
    /// the cursor, or before them `backward`; at the end it goes on at the
    /// other end.
    pub(super) fn find_in_bytes(
        &mut self,
        id: window::Id,
        pattern: &str,
        hex_digits: bool,
        backward: bool,
    ) -> Task<Message> {
        let Some(hex) = self
            .window_mut(id)
            .and_then(|window| window.tabs.active_mut())
            .and_then(|tab| tab.hex.as_mut())
        else {
            return Task::none();
        };
        hex.find.forget();
        let Some(editor) = hex.editor.as_ref() else {
            return Task::none();
        };
        let needle = if hex_digits {
            match parse_hex(pattern) {
                Ok(bytes) => bytes,
                Err(error) => {
                    hex.find.status = match error {
                        HexError::NotADigit { .. } => tr("Not hex").into(),
                        HexError::HalfByte { .. } => tr("Half a byte").into(),
                    };
                    return Task::none();
                }
            }
        } else {
            pattern.as_bytes().to_vec()
        };
        if needle.is_empty() {
            return Task::none();
        }
        // From the byte after the start of a selected match on, or up to
        // the byte before its end, so the same match is not found again.
        let start = match (editor.selection(), backward) {
            (Some(range), false) => range.start + 1,
            (Some(range), true) => range.end - 1,
            (None, _) => editor.cursor().offset,
        };
        let reader = match editor.reader() {
            Ok(reader) => reader,
            Err(error) => {
                hex.find.status = tr("Not readable").into();
                log::warn!("hex search: {error}");
                return Task::none();
            }
        };
        let request = FindRequest {
            key: hex.handle.key(),
            reader,
            needle,
            start,
            backward,
            latest: Arc::clone(&hex.find.latest),
        };
        match find_in_background(id, request) {
            Ok(task) => {
                hex.find.status = tr("Searching …").into();
                task
            }
            Err(error) => {
                hex.find.status = tr("Not searched").into();
                log::warn!("hex search: no thread: {error}");
                Task::none()
            }
        }
    }

    /// The search thread is through: the match is selected and shown.
    fn on_found(&mut self, found: Found) {
        let Some(tab) = self.tab_with_view(found.key) else {
            return;
        };
        let Some(hex) = tab.hex.as_mut() else {
            return;
        };
        if hex.find.latest.load(Ordering::Relaxed) != found.search {
            // A newer search, or the bytes changed meanwhile.
            return;
        }
        let Some(editor) = hex.editor.as_mut() else {
            return;
        };
        hex.find.status = match found.result {
            FindResult::At { range, wrapped } => {
                let at = format!("{:#x}", range.start);
                let first_line = range.start / editor.bytes_per_line();
                editor.select(range);
                hex.lines.scroll_to(first_line);
                hex.lines.scroll_to(editor.cursor_line());
                request_lines(hex);
                if wrapped {
                    trf("at {}, wrapped", &[&at])
                } else {
                    trf("at {}", &[&at])
                }
            }
            FindResult::Missing => tr("Not found").into(),
            FindResult::Failed(error) => {
                log::warn!("hex search: {error}");
                tr("Not readable").into()
            }
        };
    }

    /// Whether the active tab shows a hex editor whose bytes can change.
    pub(super) fn edits_bytes(&self, id: window::Id) -> bool {
        self.window(id)
            .and_then(Window::active)
            .and_then(|tab| tab.hex.as_ref())
            .is_some_and(|hex| hex.editor.is_some())
    }

    /// The running extension thread; the first call starts it and listens
    /// to its reports.
    fn extension_thread(&mut self) -> Result<(ExtensionThread, Task<Message>), String> {
        if let Some(thread) = &self.extensions.thread {
            return Ok((thread.clone(), Task::none()));
        }
        let config = self.folders.as_ref().map(|folders| folders.config.clone());
        let executable = std::env::current_exe().ok();
        let roots = paths::extension_roots(config.as_deref(), executable.as_deref());
        let (sender, receiver) = mpsc::unbounded();
        let thread = ExtensionThread::start(roots, Limits::default(), move |report| {
            sender.unbounded_send(report).is_ok()
        })
        .map_err(|error| trf("The extensions could not start: {}", &[&error]))?;
        self.extensions.thread = Some(thread.clone());
        Ok((thread, Task::run(receiver, Message::Extension)))
    }

    /// A report of the extension thread for the view it names.
    pub(super) fn on_extension_report(&mut self, report: Report) -> Task<Message> {
        let key = match &report {
            Report::Opened { key, .. }
            | Report::Changed { key, .. }
            | Report::Lines { key, .. }
            | Report::Failed { key, .. } => *key,
        };
        let Some(tab) = self.tab_with_view(key) else {
            // Closed meanwhile.
            return Task::none();
        };
        match report {
            Report::Opened {
                name,
                lines,
                len,
                bytes_per_line,
                memory,
                took,
                ..
            } => {
                let Some(hex) = tab.hex.as_mut() else {
                    return Task::none();
                };
                hex.opened = Some((name, len));
                let rows = hex.lines.rows();
                hex.lines = ViewLines::new(lines);
                hex.lines.set_rows(rows);
                let mut problem = None;
                if let Some(bytes_per_line) = bytes_per_line {
                    match editable_source(hex.file.as_deref(), memory, len) {
                        Ok(source) => {
                            let mut editor = ByteEditor::new(source, bytes_per_line);
                            if let Some((cursor, top)) = hex.resume.take() {
                                editor.set_cursor(cursor);
                                hex.lines.set_top(top);
                            }
                            hex.editor = Some(editor);
                        }
                        Err(reason) => problem = Some(reason),
                    }
                }
                request_lines(hex);
                if problem.is_some() {
                    tab.notice = problem;
                }
                self.log(&format!(
                    "hex view opened: {len} bytes in {:.1} ms",
                    took.as_secs_f64() * 1000.0
                ));
            }
            Report::Changed { lines, len, .. } => {
                if let Some(hex) = tab.hex.as_mut() {
                    if let Some((_, shown)) = hex.opened.as_mut() {
                        *shown = len;
                    }
                    hex.lines.set_total(lines);
                    if let Some(editor) = &hex.editor {
                        hex.lines.scroll_to(editor.cursor_line());
                    }
                    request_lines(hex);
                }
            }
            Report::Lines { first, lines, .. } => {
                if let Some(hex) = tab.hex.as_mut() {
                    hex.lines.receive(first, lines);
                    request_lines(hex);
                }
            }
            Report::Failed { message, .. } => {
                tab.hex = None;
                tab.notice = Some(message);
            }
        }
        Task::none()
    }

    fn tab_with_view(&mut self, key: ViewKey) -> Option<&mut Tab> {
        self.windows.iter_mut().find_map(|(_, window)| {
            window.tabs.iter_mut().find_map(|(_, tab)| {
                tab.hex
                    .as_ref()
                    .is_some_and(|hex| hex.handle.key() == key)
                    .then_some(tab)
            })
        })
    }

    pub(super) fn on_hex_event(&mut self, id: window::Id, event: HexEvent) -> Task<Message> {
        match event {
            HexEvent::View(ViewEvent::Action(action)) => self.on_action(id, action),
            HexEvent::View(ViewEvent::Input(input)) => {
                if matches!(input, ByteInput::Click { .. }) {
                    self.search_lost_focus(id);
                }
                self.on_byte_input(id, input)
            }
            HexEvent::Found(found) => {
                self.on_found(found);
                Task::none()
            }
            HexEvent::Close => self.toggle_hex(id),
            HexEvent::Show => self.toggle_hex(id),
            HexEvent::View(event) => {
                let hex = self
                    .window_mut(id)
                    .and_then(|window| window.tabs.active_mut())
                    .and_then(|tab| tab.hex.as_mut());
                if let Some(hex) = hex {
                    match event {
                        ViewEvent::Rows(rows) => hex.lines.set_rows(rows),
                        ViewEvent::Top(top) => hex.lines.set_top(top),
                        ViewEvent::Action(_) | ViewEvent::Input(_) => {}
                    }
                    request_lines(hex);
                }
                Task::none()
            }
        }
    }

    /// The hex view in place of the text: a header saying which bytes it
    /// shows, or `notice` (a save that failed), with × back to the text,
    /// and the lines.
    pub(super) fn hex_view<'a>(
        &'a self,
        hex: &'a TabHex,
        notice: Option<&'a str>,
        interactive: bool,
        look: Look,
    ) -> Element<'a, WindowEvent> {
        let close = button(
            container(text("×").font(look.font).size(18).color(look.text_muted))
                .center(Length::Fill),
        )
        .width(CLOSE_SIZE)
        .height(CLOSE_SIZE)
        .padding(0)
        .on_press(WindowEvent::Hex(HexEvent::Close))
        .style(move |_, status| look.flat_button(status, 6.0, false, false));
        let changed = hex.editor.as_ref().is_some_and(ByteEditor::is_dirty);
        let (name, about) = match &hex.opened {
            Some((name, len)) => (name.clone(), describe(*len, hex.source, changed)),
            None => ("Hex".to_owned(), tr("Opening …").to_owned()),
        };
        let position = hex.editor.as_ref().map_or_else(String::new, position);
        let (about, color) = match notice {
            Some(notice) => (notice.to_owned(), look.warning),
            None => (about, look.text_muted),
        };
        let header = row![
            text(name)
                .font(look.weight(Weight::Semibold))
                .size(look::TEXT_STATUS)
                .color(look.text),
            container(
                text(about)
                    .font(look.font)
                    .size(look::TEXT_STATUS)
                    .color(color)
                    .wrapping(text::Wrapping::None),
            )
            .width(Length::Fill)
            .clip(true),
            text(position)
                .font(look.font)
                .size(look::TEXT_STATUS)
                .color(look.text_muted)
                .wrapping(text::Wrapping::None),
            close,
        ]
        .spacing(12)
        .padding([0, 8])
        .height(HEADER_HEIGHT)
        .align_y(Alignment::Center);
        let line = container(iced::widget::Space::new())
            .width(Length::Fill)
            .height(1)
            .style(move |_| look.fill(look.border));
        let cursor = hex.editor.as_ref().map(|editor| {
            let (line, active, other) = editor.cursor_places();
            ViewCursor {
                line,
                active,
                other,
                insert: editor.inserts(),
                selection: editor.selection().map(|range| (range.start, range.end)),
                bytes_per_line: editor.bytes_per_line(),
            }
        });
        let view = ExtensionView::new(hex.handle.key(), &hex.lines, &self.theme)
            .interactive(interactive)
            .cursor(cursor);
        let view = Element::from(view).map(|event| WindowEvent::Hex(HexEvent::View(event)));
        column![
            container(header).style(move |_| look.fill(look.chrome)),
            line,
            view
        ]
        .into()
    }

    /// A file that looks binary: why it is not shown, `problem` (the hex
    /// view could not open) and a button that shows its bytes.
    pub(super) fn binary_notice<'a>(
        &self,
        reason: &'a str,
        problem: Option<&'a str>,
        look: Look,
    ) -> Element<'a, WindowEvent> {
        let show = button(
            text(tr("Show as hex"))
                .font(look.weight(Weight::Semibold))
                .size(look::TEXT_UI),
        )
        .padding([7, 16])
        .on_press(WindowEvent::Hex(HexEvent::Show))
        .style(move |_, status| look.accent_button(status, 9.0));
        let mut card = column![
            text(reason)
                .font(look.font)
                .size(look::TEXT_UI)
                .color(look.text),
        ]
        .spacing(16)
        .max_width(560);
        if let Some(problem) = problem {
            card = card.push(
                text(problem)
                    .font(look.font)
                    .size(look::TEXT_UI)
                    .color(look.warning),
            );
        }
        let card = card.push(show);
        container(card)
            .center(Length::Fill)
            .padding(24)
            .style(move |_| look.fill(look.editor_background))
            .into()
    }
}

/// After a key, a click, Cut or Paste: changed bytes go to the extension,
/// which draws them, and stop a search on the old ones; the cursor stays
/// on screen.
fn after_input(hex: &mut TabHex, outcome: Outcome) {
    let Some(editor) = hex.editor.as_ref() else {
        return;
    };
    if outcome.bytes {
        // A stopped thread reports that it failed.
        hex.handle.edits(editor.edits().clone());
        hex.lines.invalidate();
        hex.find.forget();
    }
    hex.lines.scroll_to(editor.cursor_line());
    request_lines(hex);
}

/// A search for bytes, for its thread.
struct FindRequest {
    key: ViewKey,
    reader: Source,
    needle: Vec<u8>,
    start: u64,
    backward: bool,
    latest: Arc<AtomicU64>,
}

/// Searches on a thread of its own; a newer search of the same hex editor,
/// or a change of its bytes, stops it.
fn find_in_background(id: window::Id, request: FindRequest) -> io::Result<Task<Message>> {
    let search = request.latest.load(Ordering::Relaxed);
    let (sender, receiver) = oneshot::channel();
    std::thread::Builder::new()
        .name("strax-find-bytes".into())
        .spawn(move || {
            let key = request.key;
            if let Some(result) = search_bytes(request, search) {
                // The window may be gone meanwhile.
                let _ = sender.send(Found {
                    key,
                    search,
                    result,
                });
            }
        })?;
    Ok(Task::perform(receiver, Result::ok).and_then(move |found| {
        Task::done(Message::Window(
            id,
            WindowEvent::Hex(HexEvent::Found(found)),
        ))
    }))
}

/// The search itself: from the start to the end, then from the other end
/// on. `None` when it was stopped.
fn search_bytes(request: FindRequest, search: u64) -> Option<FindResult> {
    let FindRequest {
        mut reader,
        needle,
        start,
        backward,
        latest,
        ..
    } = request;
    let len = reader.len();
    let stop = || latest.load(Ordering::Relaxed) != search;
    let direction = if backward {
        ByteDirection::Backward
    } else {
        ByteDirection::Forward
    };
    let mut find = |from: u64| {
        find_bytes(
            &needle,
            len,
            from,
            direction,
            |offset, buffer: &mut [u8]| reader.read_at(offset, buffer),
            stop,
        )
    };
    let covered_all = if backward { start >= len } else { start == 0 };
    let found = match find(start) {
        Ok(None) if stop() => return None,
        // Nothing from the start on: from the other end.
        Ok(None) if !covered_all => {
            let other_end = if backward { len } else { 0 };
            find(other_end).map(|at| at.map(|at| (at, true)))
        }
        found => found.map(|at| at.map(|at| (at, false))),
    };
    Some(match found {
        Ok(Some((at, wrapped))) => FindResult::At {
            range: at..at + needle.len() as u64,
            wrapped,
        },
        Ok(None) if stop() => return None,
        Ok(None) => FindResult::Missing,
        Err(error) => FindResult::Failed(error.to_string()),
    })
}

/// Asks for the lines the screen needs, if it lacks any.
fn request_lines(hex: &mut TabHex) {
    if let Some((first, count)) = hex.lines.wanted() {
        hex.handle.lines(first, count);
    }
}

/// What the header says about the bytes: how many and from where, or
/// that they are changed.
fn describe(len: u64, source: HexSource, changed: bool) -> String {
    let unit = if len == 1 { tr("byte") } else { tr("bytes") };
    let count = group_thousands(len);
    match source {
        _ if changed => trf("{} {}, changed", &[&count, &unit]),
        HexSource::Disk => trf("{} {}, as on disk", &[&count, &unit]),
        HexSource::Unsaved => trf("{} {}, as saving would write them", &[&count, &unit]),
    }
}

/// Where the cursor is, how many bytes are selected and what typing
/// does: `Offset 0x1a · 4 selected · Overwrite`.
fn position(editor: &ByteEditor) -> String {
    let mode = if editor.inserts() {
        tr("Insert")
    } else {
        tr("Overwrite")
    };
    let offset = format!("{:#x}", editor.cursor().offset);
    match editor.selection() {
        Some(range) => trf(
            "Offset {} · {} selected · {}",
            &[&offset, &group_thousands(range.end - range.start), &mode],
        ),
        None => trf("Offset {} · {}", &[&offset, &mode]),
    }
}

/// The bytes a hex editor changes: the same the view was opened on, read
/// by the application itself. A file that changed in between is not
/// edited, since the edits would land on other bytes than those shown.
fn editable_source(
    file: Option<&Path>,
    memory: Option<Arc<[u8]>>,
    len: u64,
) -> Result<Source, String> {
    let source = match (memory, file) {
        (Some(bytes), _) => Source::from_bytes(bytes),
        (None, Some(path)) => Source::open(path)
            .map_err(|error| trf("The bytes are shown but cannot be changed: {}", &[&error]))?,
        (None, None) => return Err(tr("The bytes are shown but cannot be changed.").into()),
    };
    if source.base_len() != len {
        return Err(tr(
            "The file changed while it was opened; open the hex editor again to change its bytes.",
        )
        .into());
    }
    Ok(source)
}

/// Turns the changed bytes of a tab's hex editor into its text and closes
/// the view, if the tab shows text and they are valid in its encoding.
pub(super) fn hex_into_text(tab: &mut Tab) -> bool {
    let Some(editor) = tab.hex.as_mut().and_then(|hex| hex.editor.as_mut()) else {
        return false;
    };
    let Content::Ready(document) = &mut tab.content else {
        return false;
    };
    let Ok(bytes) = editor.to_bytes() else {
        return false;
    };
    if !document.replace_with_bytes(&bytes) {
        return false;
    }
    tab.hex = None;
    tab.changed_since
        .get_or_insert_with(std::time::Instant::now);
    true
}

/// Whether saving `tab` saves the bytes of its hex editor rather than its
/// text: they are changed, or Save As (`save_as`) copies a file not shown
/// as text.
pub(super) fn saves_bytes(tab: &Tab, save_as: bool) -> bool {
    let editor = tab.hex.as_ref().and_then(|hex| hex.editor.as_ref());
    tab.hex_dirty() || (save_as && editor.is_some() && !matches!(tab.content, Content::Ready(_)))
}

/// `1234567` as `1 234 567`, with thin spaces that do not break.
fn group_thousands(value: u64) -> String {
    let digits = value.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3 * 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push('\u{202f}');
        }
        grouped.push(digit);
    }
    grouped
}

/// The bytes a hex view of `tab` shows, or why there are none: the file
/// on disk for a tab without unsaved changes or with a file not shown as
/// text, else what saving would write.
fn hex_bytes(tab: &Tab) -> Result<(HexSource, Bytes), String> {
    match &tab.content {
        Content::Ready(document) => {
            if !document.is_dirty()
                && let Some(path) = document.path()
            {
                return Ok((HexSource::Disk, Bytes::File(path.to_path_buf())));
            }
            Ok((HexSource::Unsaved, Bytes::Text(document.save_snapshot())))
        }
        Content::Unavailable(_) | Content::Waiting | Content::Loading => match &tab.path {
            Some(path) => Ok((HexSource::Disk, Bytes::File(path.clone()))),
            None => Err(tr("This tab has no bytes to show as hex.").into()),
        },
        Content::Compare(_) => Err(tr("A comparison cannot be shown as hex.").into()),
    }
}

/// Whether Tools › Bytes › Hex editor can act on `tab`.
pub(super) fn hex_offered(tab: &Tab) -> bool {
    tab.hex_shown() || hex_bytes_available(tab)
}

fn hex_bytes_available(tab: &Tab) -> bool {
    match &tab.content {
        Content::Ready(_) => true,
        Content::Unavailable(_) | Content::Waiting | Content::Loading => tab.path.is_some(),
        Content::Compare(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_counts_are_grouped_by_thousands() {
        assert_eq!(group_thousands(0), "0");
        assert_eq!(group_thousands(999), "999");
        assert_eq!(group_thousands(1_000), "1\u{202f}000");
        assert_eq!(group_thousands(104_857_600), "104\u{202f}857\u{202f}600");
    }

    #[test]
    fn the_header_says_where_the_bytes_come_from() {
        assert_eq!(describe(1, HexSource::Disk, false), "1 byte, as on disk");
        assert_eq!(
            describe(20, HexSource::Unsaved, false),
            "20 bytes, as saving would write them"
        );
        assert_eq!(describe(21, HexSource::Disk, true), "21 bytes, changed");
    }
}
