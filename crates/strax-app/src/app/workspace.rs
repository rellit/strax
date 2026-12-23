//! Windows and their tabs as the application holds them: a tab knows its
//! file before its document is loaded, and keeps cursor, scroll position
//! and recovery copy across switching and restarts.

use std::path::PathBuf;
use std::time::Instant;

use strax_app::byte_editor::{ByteCursor, ByteEditor};
use strax_app::extension_thread::ViewHandle;
use strax_app::loader::{LoadResult, NotLoaded};
use strax_app::locale::tr;
use strax_app::paths;
use strax_app::restore::{WindowPlan, worth_keeping};
use strax_app::tabs::{TabId, TabList};
use strax_app::terminal::Terminal;
use strax_app::view_lines::ViewLines;

use super::completion::CompletionList;
use super::file_watch::{DiskStamp, Follow};
use strax_core::{Document, EncodingOrigin, Language, TabState, WindowState};

use super::about::AboutDialog;
use super::chrome::Chrome;
use super::compare::Comparison;
use super::folder_view::FolderView;
use super::git::TabGit;
use super::hex::ByteFind;
use super::settings_dialog::SettingsDialog;
use super::sftp::Sending;
use super::split::Split;
use super::syntax::TabSyntax;
use super::window_frame::WindowFrame;
use crate::editor::ViewState;
use crate::measure::FrameProbe;

/// What a tab shows.
#[derive(Debug)]
pub enum Content {
    /// Not loaded yet; loads when the tab becomes active.
    Waiting,
    Loading,
    Ready(Box<Document>),
    /// The file cannot be shown as text; the reason says why, and whether
    /// its bytes can be shown as hex.
    Unavailable(NotLoaded),
    /// Two documents side by side (see [`Comparison`]); never kept in the
    /// session.
    Compare(Box<Comparison>),
}

/// One tab.
#[derive(Debug)]
pub struct Tab {
    /// The file's identity (see [`paths::identity`]); `None` for a new
    /// document that was never saved.
    pub path: Option<PathBuf>,
    pub content: Content,
    pub view: ViewState,
    /// Cursor, language and encoding from the session, used until the
    /// document is loaded.
    pub restored: TabState,
    /// Name of the recovery copy with the unsaved text.
    pub backup: Option<String>,
    /// The text revision the recovery copy holds.
    pub backup_revision: Option<u64>,
    /// When the text first changed after the last recovery copy.
    pub changed_since: Option<Instant>,
    /// Something the user should know about this tab, e.g. why saving failed.
    pub notice: Option<String>,
    /// Syntax colours and the tab's document on the syntax thread.
    pub syntax: TabSyntax,
    /// The tab's terminal, from its first use until its shell ends;
    /// dropping it ends the shell.
    pub terminal: Option<TabTerminal>,
    /// The hex view shown instead of the text; dropping it closes the view
    /// on the extension thread.
    pub hex: Option<TabHex>,
    /// The file in the last commit and the lines changed since (Git).
    pub git: TabGit,
    /// For the copy of a file on a server: whether it still has to go back.
    pub sending: Sending,
    /// The file as the tab last read or wrote it (GOAL.md, M24).
    pub disk: Option<DiskStamp>,
    /// The tab follows its file as it grows (`tail -f`).
    pub follow: Option<Follow>,
    /// Words offered to complete the word at the cursor (GOAL.md, M26).
    pub completion: Option<CompletionList>,
}

/// The terminal of a tab (GOAL.md, M17).
#[derive(Debug)]
pub struct TabTerminal {
    pub terminal: Terminal,
    /// Shown below the text; a hidden terminal keeps running.
    pub open: bool,
}

/// The hex view of a tab (GOAL.md, M18), shown instead of its text, and
/// its bytes as they are edited (M19).
#[derive(Debug)]
pub struct TabHex {
    /// The view on the extension thread.
    pub handle: ViewHandle,
    /// Where the bytes come from, for the header.
    pub source: HexSource,
    /// The file the bytes are read from; `None` for bytes in memory.
    pub file: Option<PathBuf>,
    /// The view's name and how many bytes it shows, once it is open.
    pub opened: Option<(String, u64)>,
    /// The lines on screen and those the extension sent.
    pub lines: ViewLines,
    /// The bytes with their edits, once an editable view is open.
    pub editor: Option<ByteEditor>,
    /// The cursor and the top line to go back to once the view is open:
    /// after a save it opens again on the saved file.
    pub resume: Option<(ByteCursor, u64)>,
    /// Where the search for bytes stands.
    pub find: ByteFind,
}

/// Which bytes a hex view shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HexSource {
    /// The file as it is on disk: the tab has no unsaved changes, or its
    /// file is not shown as text.
    Disk,
    /// What saving the text would write.
    Unsaved,
}

impl Tab {
    /// A tab as the session describes it; nothing loaded.
    pub fn restored(mut state: TabState) -> Self {
        Self {
            path: state.path.clone(),
            content: Content::Waiting,
            view: ViewState::starting_at(state.scroll_line),
            backup: state.backup.take(),
            backup_revision: None,
            changed_since: None,
            notice: None,
            syntax: TabSyntax::default(),
            terminal: None,
            hex: None,
            git: TabGit::default(),
            sending: Sending::Idle,
            disk: None,
            follow: None,
            completion: None,
            restored: state,
        }
    }

    /// A tab for a file (an identity), loaded when it becomes active.
    pub fn for_file(path: PathBuf) -> Self {
        Self::restored(TabState {
            path: Some(path),
            ..TabState::default()
        })
    }

    /// A tab with a document that is already there.
    pub fn with_document(document: Document) -> Self {
        let mut tab = Self::restored(TabState::default());
        tab.path = document.path().map(paths::identity);
        tab.content = Content::Ready(Box::new(document));
        tab
    }

    /// Takes the result of loading. A result for a tab that is no longer
    /// loading (it was loaded on the spot to save it) is late and dropped.
    pub fn accept(&mut self, result: LoadResult) {
        if !matches!(self.content, Content::Loading) {
            return;
        }
        match result.document {
            Ok(mut document) => {
                // A restored tab shows what it showed, not its cursor.
                self.view.keep_position(&document);
                let bookmarks = std::mem::take(&mut self.restored.bookmarks);
                if !bookmarks.is_empty() {
                    document.set_bookmarks(bookmarks);
                }
                // A language chosen by hand stays chosen.
                if let Some(id) = &self.restored.language {
                    document.set_language(Language::from_saved_id(id));
                }
                if document.is_dirty() {
                    // The text came from the recovery copy.
                    self.backup_revision = Some(document.text_revision());
                }
                self.content = Content::Ready(Box::new(document));
                self.notice = result.notice;
                self.disk = self.path.as_deref().and_then(DiskStamp::of);
            }
            Err(reason) => {
                self.content = Content::Unavailable(reason);
                self.notice = None;
            }
        }
    }

    pub fn document(&self) -> Option<&Document> {
        match &self.content {
            Content::Ready(document) => Some(document),
            _ => None,
        }
    }

    pub fn document_mut(&mut self) -> Option<&mut Document> {
        match &mut self.content {
            Content::Ready(document) => Some(document),
            _ => None,
        }
    }

    /// Unsaved changes, also when they wait in a recovery copy, bytes
    /// changed in the hex editor, and a copy of a server file that did not
    /// get back to the server.
    pub fn is_dirty(&self) -> bool {
        if self.hex_dirty() || self.sending == Sending::Failed {
            return true;
        }
        match &self.content {
            Content::Ready(document) => document.is_dirty(),
            _ => self.backup.is_some(),
        }
    }

    /// A new, empty, unchanged tab, which a file opened next replaces;
    /// not if a terminal runs in it.
    pub fn is_pristine(&self) -> bool {
        self.path.is_none()
            && self.backup.is_none()
            && self.terminal.is_none()
            && self
                .document()
                .is_some_and(|document| !document.is_dirty() && document.len_chars() == 0)
    }

    /// Whether the tab's terminal is shown below its text.
    pub fn terminal_open(&self) -> bool {
        self.terminal.as_ref().is_some_and(|panel| panel.open)
    }

    /// Whether the hex view is shown instead of the text.
    pub fn hex_shown(&self) -> bool {
        self.hex.is_some()
    }

    /// Whether the hex editor holds bytes that are not saved.
    pub fn hex_dirty(&self) -> bool {
        self.hex
            .as_ref()
            .and_then(|hex| hex.editor.as_ref())
            .is_some_and(ByteEditor::is_dirty)
    }

    /// The name on the tab and in the window title.
    pub fn label(&self) -> String {
        if let Content::Compare(comparison) = &self.content {
            return comparison.label();
        }
        let path = self
            .document()
            .and_then(Document::path)
            .or(self.path.as_deref());
        path.map_or_else(|| tr("Untitled").to_string(), paths::label)
    }

    /// What the session keeps of this tab.
    pub fn state(&self) -> TabState {
        let Some(document) = self.document() else {
            return TabState {
                path: self.path.clone(),
                backup: self.backup.clone(),
                scroll_line: self.view.top_line(),
                ..self.restored.clone()
            };
        };
        let encoding = document.encoding();
        TabState {
            path: self.path.clone(),
            backup: self.backup.clone().filter(|_| document.is_dirty()),
            cursor: document.cursor_line_col(),
            scroll_line: self.view.top_line(),
            language: self.restored.language.clone(),
            encoding: (encoding.origin == EncodingOrigin::Chosen)
                .then(|| encoding.encoding.name().to_string())
                .or_else(|| self.restored.encoding.clone()),
            read_only: document.is_read_only(),
            bookmarks: document.bookmarks().iter().copied().collect(),
        }
    }
}

/// A question that covers the editor until it is answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Question {
    /// Closing a tab with unsaved changes.
    SaveBeforeClose,
    /// The file of a tab with unsaved changes changed on disk.
    ChangedOnDisk,
    /// Saving would write over changes someone else made on disk.
    OverwriteChanged { then_close: bool },
    /// Saving would replace invalid bytes with U+FFFD. `path` is the
    /// target of Save As, `None` for the tab's own file.
    SaveLossy {
        path: Option<PathBuf>,
        then_close: bool,
    },
    /// Bytes changed in the hex editor cannot become the tab's text: they
    /// are not valid in its encoding, or the tab shows no text. Saving
    /// them comes before `then`.
    SaveHex { then: AfterHex },
    /// Something went wrong; the text says what. Only OK.
    Problem { title: String },
}

/// What waits for the answer about unsaved bytes of the hex editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AfterHex {
    /// Hiding the hex view (Tools › Bytes › Hex editor).
    Hide,
    /// Quitting, which keeps unsaved text but not unsaved bytes.
    Quit,
}

/// The answers a question offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Save,
    Discard,
    SaveAnyway,
    Cancel,
    /// Read the file again from disk.
    Reload,
    /// Keep the text in the tab although the file changed.
    Keep,
}

/// A question about a tab, or a problem to report (then `tab` is the tab
/// that was active).
#[derive(Debug, Clone)]
pub struct Prompt {
    pub tab: TabId,
    pub question: Question,
    pub text: String,
}

impl Prompt {
    /// The buttons, left to right.
    pub fn answers(&self) -> Vec<(&'static str, Answer)> {
        match self.question {
            Question::SaveBeforeClose | Question::SaveHex { .. } => vec![
                (tr("Save"), Answer::Save),
                (tr("Don't Save"), Answer::Discard),
                (tr("Cancel"), Answer::Cancel),
            ],
            Question::SaveLossy { .. } | Question::OverwriteChanged { .. } => vec![
                (tr("Save Anyway"), Answer::SaveAnyway),
                (tr("Cancel"), Answer::Cancel),
            ],
            Question::ChangedOnDisk => vec![
                (tr("Reload"), Answer::Reload),
                (tr("Keep Mine"), Answer::Keep),
            ],
            Question::Problem { .. } => vec![(tr("OK"), Answer::Cancel)],
        }
    }
}

/// One window.
#[derive(Debug, Default)]
pub struct Window {
    pub tabs: TabList<Tab>,
    /// The folder opened with Open Folder.
    pub folder: Option<PathBuf>,
    pub file_tree_open: bool,
    /// The file tree, quick open and find in files of the folder.
    pub folder_view: FolderView,
    /// Tells when a frame with text has been presented.
    pub probe: FrameProbe,
    pub prompt: Option<Prompt>,
    /// The settings dialog is open over the window.
    pub settings: Option<SettingsDialog>,
    /// The update dialog is open over the window.
    pub update_dialog: bool,
    /// The About dialog is open over the window.
    pub about: Option<AboutDialog>,
    /// The window closes and asks about unsaved tabs one by one.
    pub closing: bool,
    /// Menus, key tips and dragging in the header, ribbon and tab bar.
    pub chrome: Chrome,
    /// The title bar's window buttons and the edges.
    pub frame: WindowFrame,
    /// The second view beside the active tab (GOAL.md, M29).
    pub split: Option<Split>,
}

impl Window {
    /// A window as planned for start-up; the active tab is activated.
    pub fn planned(plan: WindowPlan) -> (Self, TabId) {
        let mut window = Self {
            folder: plan.folder,
            file_tree_open: plan.file_tree_open,
            ..Self::default()
        };
        let mut active = None;
        for (index, state) in plan.tabs.into_iter().enumerate() {
            let id = window.tabs.push(Tab::restored(state));
            if index == plan.active || active.is_none() {
                active = Some(id);
            }
        }
        let active = match active {
            Some(active) => active,
            None => window.tabs.push(Tab::restored(TabState::default())),
        };
        window.tabs.activate(active);
        (window, active)
    }

    pub fn active(&self) -> Option<&Tab> {
        self.tabs.active()
    }

    /// What the session keeps of this window: tabs with a file or unsaved
    /// text.
    pub fn state(&self) -> WindowState {
        let active = self.tabs.active_id();
        let mut tabs = Vec::new();
        let mut active_index = 0;
        for (id, tab) in self.tabs.iter() {
            let state = tab.state();
            if !worth_keeping(&state) {
                continue;
            }
            if Some(id) == active {
                active_index = tabs.len();
            }
            tabs.push(state);
        }
        WindowState {
            tabs,
            active: active_index,
            folder: self.folder.clone(),
            file_tree_open: self.file_tree_open,
        }
    }
}
