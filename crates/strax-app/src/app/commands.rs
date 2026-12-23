//! What the ribbon, the menu, the pickers, the status bar and the tab
//! bar ask for: commands on the active document, files, settings written to
//! settings.toml, the clipboard and macros.

use std::path::PathBuf;

use iced::{Task, window};

use strax_app::byte_editor::ByteInput;
use strax_app::keymap::Action;
use strax_app::locale::{tr, trf};
use strax_app::restore::WindowPlan;
use strax_app::ribbon::{RibbonTab, UiAction};
use strax_app::settings_file;
use strax_app::tabs::TabId;
use strax_core::{
    ClipboardText, Command, Document, Indentation, Invisibles, Language, Paste, TextEncoding,
    Transform, write_file_atomically,
};

use super::chrome::{EncodingUse, Origin, Picker, Popup, TabCommand, UiEvent};
use super::printing::PdfTarget;
use super::workspace::{Content, Prompt, Question};
use super::{App, Message};
use crate::search_bar::Mode;

impl App {
    pub(super) fn on_ui(&mut self, id: window::Id, event: UiEvent) -> Task<Message> {
        match event {
            UiEvent::Action(action) => self.on_ui_action(id, action),
            UiEvent::ChooseRibbonTab(tab) => {
                self.choose_ribbon_tab(id, tab);
                Task::none()
            }
            UiEvent::Toggle(popup) => {
                self.toggle_popup(id, popup);
                Task::none()
            }
            UiEvent::Dismiss => {
                if let Some(window) = self.window_mut(id) {
                    window.chrome.dismiss();
                }
                Task::none()
            }
            UiEvent::OpenRecent(path) => {
                self.dismiss(id);
                self.open_files(id, vec![path])
            }
            UiEvent::Encoding(use_, encoding) => {
                self.dismiss(id);
                self.choose_encoding(id, use_, encoding)
            }
            UiEvent::Language(language) => {
                self.dismiss(id);
                self.choose_language(id, language);
                Task::none()
            }
            UiEvent::DefineLanguage => {
                self.dismiss(id);
                self.define_language(id)
            }
            UiEvent::LineEnding(ending) => self.command(id, Command::ConvertLineEndings(ending)),
            UiEvent::Indentation(indentation) => {
                self.dismiss(id);
                self.choose_indentation(id, indentation);
                Task::none()
            }
            UiEvent::Case(case) => self.command(id, Command::ChangeCase(case)),
            UiEvent::Sort { descending } => self.command(id, Command::SortLines { descending }),
            UiEvent::Transform(transform) => {
                self.dismiss(id);
                self.transform(id, transform);
                Task::none()
            }
            UiEvent::ZoomReset => {
                self.dismiss(id);
                self.zoom(&Action::ZoomReset);
                Task::none()
            }
            UiEvent::TabPressed(tab) => {
                self.dismiss(id);
                if let Some(window) = self.window_mut(id) {
                    window.chrome.dragging = Some(tab);
                }
                self.show(id, tab)
            }
            UiEvent::TabEntered(tab) => {
                self.drag_over(id, tab);
                Task::none()
            }
            UiEvent::TabMiddleClicked(tab) => {
                self.dismiss(id);
                self.request_close_tab(id, tab)
            }
            UiEvent::Tab(tab, command) => {
                self.dismiss(id);
                self.tab_command(id, tab, command)
            }
            UiEvent::NewTab => {
                self.dismiss(id);
                self.new_tab(id)
            }
            UiEvent::Insert(event) => self.on_insert(id, event),
            UiEvent::Bookmark(event) => self.on_bookmark(id, event),
        }
    }

    /// Closes menus, pickers, key tips and the opened collapsed ribbon.
    pub(super) fn dismiss(&mut self, id: window::Id) {
        if let Some(window) = self.window_mut(id) {
            window.chrome.dismiss();
        }
    }

    fn choose_ribbon_tab(&mut self, id: window::Id, tab: RibbonTab) {
        let collapsed = self.session.ribbon_collapsed;
        let Some(window) = self.window_mut(id) else {
            return;
        };
        let chrome = &mut window.chrome;
        chrome.popup = None;
        chrome.focus = None;
        if collapsed {
            // A click on the open tab closes the ribbon again.
            chrome.peek = !(chrome.peek && chrome.ribbon_tab == tab);
        }
        chrome.ribbon_tab = tab;
    }

    fn toggle_popup(&mut self, id: window::Id, popup: Popup) {
        let Some(window) = self.window_mut(id) else {
            return;
        };
        let chrome = &mut window.chrome;
        chrome.popup = match (&chrome.popup, popup) {
            // The submenu opens and closes inside the open menu.
            (Some(Popup::Menu { recent }), Popup::Menu { recent: true }) => {
                Some(Popup::Menu { recent: !recent })
            }
            (Some(open), popup) if *open == popup => None,
            (_, popup) => Some(popup),
        };
        if chrome
            .key_tips
            .as_ref()
            .is_some_and(|tips| tips.level != super::chrome::TipLevel::Menu)
        {
            chrome.key_tips = None;
            chrome.focus = None;
        }
    }

    /// Opens a picker next to where the action came from.
    fn open_picker(&mut self, id: window::Id, picker: Picker, action: UiAction) {
        let Some(window) = self.window_mut(id) else {
            return;
        };
        let origin = match window.chrome.popup {
            Some(Popup::Menu { .. }) | Some(Popup::Picker(_, Origin::Menu)) => Origin::Menu,
            _ => Origin::Ribbon(action),
        };
        self.open_picker_at(id, picker, origin);
    }

    fn open_picker_at(&mut self, id: window::Id, picker: Picker, origin: Origin) {
        let Some(window) = self.window_mut(id) else {
            return;
        };
        window.chrome.key_tips = None;
        window.chrome.focus = None;
        window.chrome.popup = Some(Popup::Picker(picker, origin));
    }

    /// A button or menu entry from an own shortcut of the settings. Its
    /// picker opens at the menu button: the ribbon may show another tab or
    /// be collapsed.
    pub(super) fn on_bound_ui_action(&mut self, id: window::Id, action: UiAction) -> Task<Message> {
        match picker_of(action) {
            Some(picker) => {
                self.open_picker_at(id, picker, Origin::Menu);
                Task::none()
            }
            None => self.on_ui_action(id, action),
        }
    }

    fn on_ui_action(&mut self, id: window::Id, action: UiAction) -> Task<Message> {
        if action == UiAction::OpenRecent {
            self.toggle_popup(id, Popup::Menu { recent: true });
            return Task::none();
        }
        if let Some(picker) = picker_of(action) {
            self.open_picker(id, picker, action);
            return Task::none();
        }
        self.dismiss(id);
        // In a comparison the focused side's tab.
        let focused = self.focused_tab_id(id);
        match action {
            UiAction::New => self.new_tab(id),
            UiAction::Open => self.open_dialog(id),
            UiAction::OpenFolder => self.folder_dialog(id),
            UiAction::OpenFromServer => self.open_from_server(id),
            UiAction::QuickOpen => self.open_quick_open(id),
            UiAction::FileTree => self.toggle_tree(id),
            UiAction::Terminal => self.toggle_terminal(id),
            UiAction::Hex => self.toggle_hex(id),
            UiAction::FindInFiles => self.open_find_in_files(id),
            UiAction::Save => focused.map_or_else(Task::none, |(window, tab)| {
                self.save(window, tab, None, false)
            }),
            UiAction::SaveAs => focused.map_or_else(Task::none, |(window, tab)| {
                self.save_as_dialog(window, tab, false)
            }),
            UiAction::SaveAll => self.save_all(),
            UiAction::Print => self.printable(id).map_or_else(Task::none, |(tab, _)| {
                self.make_pdf(id, tab, PdfTarget::Viewer)
            }),
            UiAction::ExportPdf => self.export_pdf_dialog(id),
            UiAction::OpenSession => self.open_sessions_card(id, false),
            UiAction::SaveSession => self.open_sessions_card(id, true),
            UiAction::ReadOnly => {
                self.toggle_read_only(id);
                Task::none()
            }
            UiAction::Follow => {
                self.toggle_follow(id);
                Task::none()
            }
            UiAction::NewWindow => self.open_window(WindowPlan::default()).1,
            UiAction::Settings => self.open_settings_dialog(id),
            UiAction::Updates => self.on_update_event(id, super::updates::UpdateEvent::Open),
            UiAction::About => self.open_about_dialog(id),
            UiAction::Exit => self.request_quit(),
            UiAction::Paste => self.paste_from_clipboard(id),
            UiAction::Cut => self.copy_to_clipboard(id, true),
            UiAction::Copy => self.copy_to_clipboard(id, false),
            UiAction::Undo => self.command(id, Command::Undo),
            UiAction::NextOccurrence => self.command(id, Command::AddNextOccurrence),
            UiAction::AllOccurrences => self.command(id, Command::SelectAllOccurrences),
            UiAction::Find => self.open_search(id, Mode::Find),
            UiAction::Replace => self.open_search(id, Mode::Replace),
            UiAction::GoToLine => self.open_search(id, Mode::GoToLine),
            UiAction::ZoomIn | UiAction::ZoomOut | UiAction::ZoomReset => {
                self.zoom(&match action {
                    UiAction::ZoomIn => Action::ZoomIn,
                    UiAction::ZoomOut => Action::ZoomOut,
                    _ => Action::ZoomReset,
                });
                Task::none()
            }
            UiAction::Redo => self.command(id, Command::Redo),
            UiAction::DuplicateLines => self.command(id, Command::DuplicateLines),
            UiAction::DeleteLines => self.command(id, Command::DeleteLines),
            UiAction::Whitespace => {
                let value = if self.settings.show_invisibles == Invisibles::All {
                    "\"selection\""
                } else {
                    "\"all\""
                };
                self.set_settings(&[("show_invisibles", Some(value))])
            }
            UiAction::LineEndingMarks => {
                let value = if self.settings.show_line_endings {
                    "false"
                } else {
                    "true"
                };
                self.set_settings(&[("show_line_endings", Some(value))])
            }
            UiAction::WordWrap => {
                let value = if self.settings.word_wrap {
                    "false"
                } else {
                    "true"
                };
                self.set_settings(&[("word_wrap", Some(value))])
            }
            UiAction::IndentSpaces | UiAction::IndentTabs => {
                let width = self
                    .active_document(id)
                    .map_or(4, |document| document.indentation().width());
                let indentation = if action == UiAction::IndentTabs {
                    Indentation::Tabs(width)
                } else {
                    Indentation::Spaces(width)
                };
                self.command(id, Command::ConvertIndentation(indentation))
            }
            UiAction::ToggleLineComment => self.command(id, Command::ToggleLineComment),
            UiAction::ToggleBlockComment => self.command(id, Command::ToggleBlockComment),
            UiAction::FoldAll => self.command(id, Command::FoldAll),
            UiAction::SplitView => self.toggle_split(id),
            UiAction::FunctionList => self.open_function_list(id),
            UiAction::DocumentMap => {
                let value = if self.settings.document_map {
                    "false"
                } else {
                    "true"
                };
                self.set_settings(&[("document_map", Some(value))])
            }
            UiAction::UnfoldAll => self.command(id, Command::UnfoldAll),
            UiAction::RemoveDuplicateLines => self.command(id, Command::RemoveDuplicateLines),
            UiAction::TrimTrailingWhitespace => self.command(id, Command::TrimTrailingWhitespace),
            UiAction::RemoveEmptyLines => self.command(id, Command::RemoveEmptyLines),
            UiAction::FormatJson => {
                self.transform(id, Transform::FormatJson);
                Task::none()
            }
            UiAction::RecordMacro => {
                if self.macros.is_recording() {
                    if let Some(recorded) = self.macros.stop() {
                        self.recorded_macro = Some(recorded);
                    }
                } else {
                    self.macros.start();
                }
                Task::none()
            }
            UiAction::PlayMacro => {
                self.play_macro(id);
                Task::none()
            }
            UiAction::ToggleRibbon => {
                self.toggle_ribbon();
                Task::none()
            }
            UiAction::CompareWithFile => self.compare_file_dialog(id),
            UiAction::CompareWithSaved => self.compare_with_saved(id),
            UiAction::CompareWithCommit => self.compare_with_commit(id),
            UiAction::CompareWithClipboard => self.read_clipboard_to_compare(id),
            // Pickers are opened above.
            _ => Task::none(),
        }
    }

    /// Ctrl+F1 or the arrow in the header. The state is kept in the session.
    pub(super) fn toggle_ribbon(&mut self) {
        self.session.ribbon_collapsed = !self.session.ribbon_collapsed;
        for (_, window) in &mut self.windows {
            window.chrome.peek = false;
        }
    }

    /// Applies a command to the active document and closes popups.
    /// A command of the ribbon or a menu for the active document; Undo
    /// and Redo act on the bytes while the hex editor is shown.
    pub(super) fn command(&mut self, id: window::Id, command: Command) -> Task<Message> {
        self.dismiss(id);
        if self.edits_bytes(id) {
            return match command {
                Command::Undo => self.on_byte_input(id, ByteInput::Undo),
                Command::Redo => self.on_byte_input(id, ByteInput::Redo),
                _ => Task::none(),
            };
        }
        self.edit(id, command);
        Task::none()
    }

    /// The document commands go to: the active tab's, in a comparison the
    /// focused side's.
    pub(super) fn active_document(&self, id: window::Id) -> Option<&Document> {
        self.focused_document(id)
    }

    fn active_document_mut(&mut self, id: window::Id) -> Option<&mut Document> {
        self.focused_tab_mut(id)?.document_mut()
    }

    /// Copy, or cut: the document decides what goes on the clipboard (the
    /// selections, or whole lines without one).
    pub(super) fn copy_to_clipboard(&mut self, id: window::Id, cut: bool) -> Task<Message> {
        if self.edits_bytes(id) {
            return self.copy_bytes(id, cut);
        }
        let Some(copied) = self.active_document(id).map(Document::copy) else {
            return Task::none();
        };
        if cut {
            self.edit(id, Command::Cut);
        }
        let text = copied.text.clone();
        self.last_copy = Some(copied);
        iced::clipboard::write(text)
    }

    /// Paste: asks for the clipboard; [`App::paste`] gets it.
    pub(super) fn paste_from_clipboard(&self, id: window::Id) -> Task<Message> {
        iced::clipboard::read().map(move |text| Message::Pasted(id, text))
    }

    /// The clipboard arrived for Paste. When it still holds what Strax
    /// copied, the parts go to their cursors as they were copied.
    pub(super) fn paste(&mut self, id: window::Id, text: Option<String>) -> Task<Message> {
        let Some(text) = text.filter(|text| !text.is_empty()) else {
            return Task::none();
        };
        if self.paste_into_terminal(id, &text) {
            return Task::none();
        }
        if self.edits_bytes(id) {
            self.paste_bytes(id, &text);
            return Task::none();
        }
        let (parts, whole_lines) = match &self.last_copy {
            Some(ClipboardText {
                text: copied,
                parts,
                whole_lines,
            }) if *copied == text => (Some(parts.clone()), *whole_lines),
            _ => (None, false),
        };
        self.edit(
            id,
            Command::Paste(Paste {
                text,
                parts,
                whole_lines,
            }),
        );
        Task::none()
    }

    fn play_macro(&mut self, id: window::Id) {
        let Some(recorded) = self.recorded_macro.clone() else {
            return;
        };
        if let Some(document) = self.active_document_mut(id)
            && document.play_macro(&recorded, 1)
            && let Some(tab) = self
                .window_mut(id)
                .and_then(|window| window.tabs.active_mut())
        {
            tab.changed_since
                .get_or_insert_with(std::time::Instant::now);
        }
    }

    fn transform(&mut self, id: window::Id, transform: Transform) {
        let Some(document) = self.active_document_mut(id) else {
            return;
        };
        match document.transform(transform) {
            Ok(true) => {
                if let Some(tab) = self
                    .window_mut(id)
                    .and_then(|window| window.tabs.active_mut())
                {
                    tab.changed_since
                        .get_or_insert_with(std::time::Instant::now);
                }
            }
            Ok(false) => {}
            Err(failure) => {
                let (line, column) = document.char_to_line_col(failure.position);
                let text = trf(
                    "Line {}, column {}: {}",
                    &[&(line + 1), &(column + 1), &failure],
                );
                self.problem(id, tr("The text cannot be converted"), text);
            }
        }
    }

    fn choose_language(&mut self, id: window::Id, language: Option<Language>) {
        let Some(document) = self.active_document_mut(id) else {
            return;
        };
        let chosen = language;
        let language = language.unwrap_or_else(|| {
            let first_line = document.line(0).text.into_owned();
            Language::detect(document.path(), &first_line)
        });
        document.set_language(language);
        if let Some(tab) = self
            .window_mut(id)
            .and_then(|window| window.tabs.active_mut())
        {
            // A detected language is detected again on the next start.
            tab.restored.language = chosen.map(|language| language.id().to_string());
        }
    }

    /// A change of kind converts the indentation; a change of width only
    /// sets it.
    fn choose_indentation(&mut self, id: window::Id, indentation: Indentation) {
        let Some(document) = self.active_document_mut(id) else {
            return;
        };
        let same_kind = matches!(
            (document.indentation(), indentation),
            (Indentation::Spaces(_), Indentation::Spaces(_))
                | (Indentation::Tabs(_), Indentation::Tabs(_))
        );
        if same_kind {
            document.set_indentation(indentation);
        } else {
            self.edit(id, Command::ConvertIndentation(indentation));
        }
    }

    /// Reopen the file with a character set, or convert and save with it.
    fn choose_encoding(
        &mut self,
        id: window::Id,
        use_: EncodingUse,
        encoding: TextEncoding,
    ) -> Task<Message> {
        self.session.remember_encoding(encoding.name());
        let Some((tab_window, tab_id)) = self.focused_tab_id(id) else {
            return Task::none();
        };
        match use_ {
            EncodingUse::Reopen => {
                self.reopen_with(tab_window, tab_id, encoding);
                Task::none()
            }
            EncodingUse::Save => {
                let Some(document) = self.active_document_mut(id) else {
                    return Task::none();
                };
                let bom = document.encoding().bom;
                match document.set_encoding(encoding, bom) {
                    Ok(_) => self.save(tab_window, tab_id, None, false),
                    Err(unmappable) => {
                        self.problem(
                            id,
                            tr("The character set cannot hold the text"),
                            unmappable.to_string(),
                        );
                        Task::none()
                    }
                }
            }
        }
    }

    /// Protects the focused tab's text from changes, or allows them again.
    pub(super) fn toggle_read_only(&mut self, id: window::Id) {
        let Some(tab) = self.focused_tab_mut(id) else {
            return;
        };
        if let Some(document) = tab.document_mut() {
            let read_only = !document.is_read_only();
            document.set_read_only(read_only);
            tab.notice = None;
        }
    }

    /// Reads the file of a tab again in `encoding`. Unsaved changes are
    /// lost; the tab must have a file.
    fn reopen_with(&mut self, id: window::Id, tab_id: TabId, encoding: TextEncoding) {
        let Some(tab) = self.tab_mut(id, tab_id) else {
            return;
        };
        let Some(path) = tab.document().and_then(Document::path).map(PathBuf::from) else {
            return;
        };
        let read_only = tab.document().is_some_and(Document::is_read_only);
        match Document::open_with_encoding(&path, encoding) {
            Ok(mut document) => {
                strax_app::loader::apply_settings(&mut document, &self.settings);
                document.set_read_only(read_only);
                if let Some(tab) = self.tab_mut(id, tab_id) {
                    tab.view.keep_position(&document);
                    tab.content = Content::Ready(Box::new(document));
                    tab.restored.encoding = Some(encoding.name().to_string());
                    tab.notice = None;
                }
            }
            Err(error) => {
                self.problem(
                    id,
                    tr("The file cannot be read"),
                    format!("{}: {error}", path.display()),
                );
            }
        }
    }

    /// Saves every tab with changes that has a file; new tabs keep their
    /// changes in the recovery copies.
    fn save_all(&mut self) -> Task<Message> {
        let targets: Vec<(window::Id, TabId)> = self
            .windows
            .iter()
            .flat_map(|(window, state)| {
                state
                    .tabs
                    .iter()
                    .filter(|(_, tab)| tab.is_dirty() && tab.path.is_some())
                    .map(move |(tab, _)| (*window, tab))
            })
            .collect();
        Task::batch(
            targets
                .into_iter()
                .map(|(window, tab)| self.save(window, tab, None, false)),
        )
    }

    /// A dialog that reports a problem in a window.
    pub(super) fn problem(&mut self, id: window::Id, title: &str, text: String) {
        let Some(window) = self.window_mut(id) else {
            return;
        };
        let Some(tab) = window.tabs.active_id() else {
            return;
        };
        window.prompt = Some(Prompt {
            tab,
            question: Question::Problem {
                title: title.to_string(),
            },
            text,
        });
    }

    /// Writes settings to settings.toml, keeping everything else in it, and
    /// applies them at once.
    pub(super) fn set_settings(&mut self, changes: &[(&str, Option<&str>)]) -> Task<Message> {
        let Some(file) = self.folders.as_ref().map(|folders| folders.settings_file()) else {
            self.notice = Some(tr("No configuration folder found for settings.toml").into());
            return Task::none();
        };
        let written = settings_file::create_if_missing(&file)
            .and_then(|_| std::fs::read_to_string(&file))
            .and_then(|mut text| {
                for (key, value) in changes {
                    text = strax_core::set_setting(&text, key, *value);
                }
                write_file_atomically(&file, text.as_bytes())
            });
        if let Err(error) = written {
            self.notice = Some(format!("{} cannot be written: {error}", file.display()));
            return Task::none();
        }
        self.reload_settings();
        let reloaded = self.after_settings_reload();
        let watch = if self.started {
            self.watch_settings()
        } else {
            Task::none()
        };
        Task::batch([reloaded, watch])
    }

    /// While a tab is dragged, it takes the place of the tab the cursor
    /// enters.
    fn drag_over(&mut self, id: window::Id, entered: TabId) {
        let Some(window) = self.window_mut(id) else {
            return;
        };
        let Some(dragged) = window.chrome.dragging.filter(|dragged| *dragged != entered) else {
            return;
        };
        if let Some(index) = window.tabs.index_of(entered) {
            window.tabs.move_tab(dragged, index);
        }
    }

    /// The left button went up anywhere: dragging ends.
    pub(super) fn on_mouse_released(&mut self, id: window::Id) {
        if let Some(window) = self.window_mut(id) {
            window.chrome.dragging = None;
            window.chrome.alt_down = false;
        }
    }

    fn tab_command(&mut self, id: window::Id, tab: TabId, command: TabCommand) -> Task<Message> {
        if command == TabCommand::ShowBeside {
            return self.show_beside(id, tab);
        }
        let Some(window) = self.window(id) else {
            return Task::none();
        };
        let index = window.tabs.index_of(tab).unwrap_or(0);
        let others: Vec<TabId> = window
            .tabs
            .iter()
            .enumerate()
            .filter(|(position, (other, state))| match command {
                TabCommand::Close => *other == tab,
                TabCommand::CloseOthers => *other != tab,
                TabCommand::CloseToTheRight => *position > index,
                TabCommand::CloseSaved => !state.is_dirty(),
                TabCommand::CopyPath | TabCommand::ShowBeside => false,
            })
            .map(|(_, (other, _))| other)
            .collect();
        if command == TabCommand::CopyPath {
            let path = window.tabs.get(tab).and_then(|tab| tab.path.clone());
            return path.map_or_else(Task::none, |path| {
                iced::clipboard::write(path.display().to_string())
            });
        }
        // Tabs without changes close at once; the first with changes asks,
        // and the rest stay open.
        let mut tasks = Vec::new();
        for other in others {
            let asking = self
                .window(id)
                .is_some_and(|window| window.prompt.is_some());
            if asking {
                break;
            }
            tasks.push(self.request_close_tab(id, other));
        }
        Task::batch(tasks)
    }
}

/// The picker a button or menu entry opens, if it opens one.
fn picker_of(action: UiAction) -> Option<Picker> {
    Some(match action {
        UiAction::SaveWithEncoding => Picker::Encoding(EncodingUse::Save),
        UiAction::ReopenWithEncoding => Picker::Encoding(EncodingUse::Reopen),
        UiAction::EncodingMenu => Picker::EncodingChoice,
        UiAction::SortLines => Picker::SortOrder,
        UiAction::ChangeCase => Picker::Case,
        UiAction::IndentWidth => Picker::IndentWidth,
        UiAction::LanguageMenu => Picker::Language,
        UiAction::LineEndingMenu => Picker::LineEnding,
        UiAction::Base64 => Picker::Base64,
        UiAction::UrlEncoding => Picker::Url,
        UiAction::CompareWithActiveTab => Picker::CompareTab,
        UiAction::InsertDateTime => Picker::DateTime,
        UiAction::Checksum => Picker::Checksum,
        UiAction::InsertNumbers => Picker::Numbers,
        UiAction::Bookmarks => Picker::Bookmarks,
        _ => return None,
    })
}
