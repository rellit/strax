//! The application: windows with tabs, the session and recovery copies,
//! live settings and the single-instance server.
//!
//! All state lives in [`App`]; iced calls `update` with a [`Message`] and
//! `view` for each window. Widgets of a window send [`WindowEvent`]s, which
//! `view` tags with the window's id.

mod about;
mod background;
mod bookmarks;
mod chrome;
mod closing;
mod commands;
mod compare;
mod compare_view;
mod completion;
mod custom_languages;
mod dialog;
mod file_tree;
mod file_watch;
mod files;
mod find_in_files;
mod folder_bench;
mod folder_view;
mod frame_bench;
mod function_list;
mod git;
mod hex;
mod insert;
mod keys;
mod list_card;
mod look;
mod menus;
mod persistence;
mod printing;
mod quick_open;
mod ribbon_view;
mod search;
mod sessions;
mod settings_dialog;
mod sftp;
mod split;
mod status_bar;
mod syntax;
mod tab_bar;
mod terminal;
mod theme_editor;
mod themes;
mod update_dialog;
mod updates;
mod view;
mod window_frame;
mod window_icon;
mod workspace;

use std::collections::HashMap;
use std::ops::Range;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use iced::futures::channel::{mpsc, oneshot};
use iced::keyboard::{self, key::Named};
use iced::{Event, Size, Subscription, Task, Theme, event, mouse, window};

use strax_app::folders::Folders;
use strax_app::instance;
use strax_app::keymap::Action;
use strax_app::loader::{LoadRequest, LoadResult, NotLoaded, RemoteRequest, new_document};
use strax_app::locale::tr;
use strax_app::recovery;
use strax_app::remote;
use strax_app::restore::WindowPlan;
use strax_app::sftp::RemoteFolders;
use strax_app::tabs::TabId;
use strax_core::{Command, Invisibles, Macro, MacroRecorder, Session, Settings};

use crate::editor::{EditorEvent, ViewState};
use crate::fonts;
use crate::search_bar::{Mode, SearchBar, SearchEvent};
use crate::startup::{self, Opened, Startup};
use crate::theme::EditorTheme;
use crate::{BIN_NAME, app_name};

use self::about::AboutEvent;
use self::background::Background;
use self::chrome::UiEvent;
use self::compare::CompareEvent;
use self::folder_bench::FolderBench;
use self::folder_view::FolderEvent;
use self::frame_bench::FrameBench;
use self::hex::{Extensions, HexEvent};
use self::keys::KeyInput;
use self::look::Look;
use self::persistence::Persistence;
use self::settings_dialog::SettingsEvent;
use self::syntax::SyntaxState;
use self::terminal::{PanelEvent, Terminals};
use self::themes::Themes;
use self::updates::{UpdateEvent, UpdateMessage, Updates};
use self::window_frame::FrameEvent;
use self::workspace::{Answer, Content, Tab, Window};

/// The smallest and largest zoom of the editor text, in percent.
const ZOOM_MIN: u16 = 50;
const ZOOM_MAX: u16 = 400;

/// Everything `main` prepared before the windows exist.
pub struct Boot {
    pub folders: Option<Folders>,
    pub settings: Settings,
    /// Problems with settings.toml or the session file.
    pub notice: Option<String>,
    /// The restored session, or a new one; its windows are in `plans`.
    pub session: Session,
    /// The session file could not be read as a whole.
    pub session_damaged: bool,
    pub plans: Vec<WindowPlan>,
    /// `--diff`: the comparison to show.
    pub diff: Option<DiffStart>,
    pub opened: oneshot::Receiver<Opened>,
    /// Files the system asks to open while Strax runs (macOS: the Finder).
    pub system_opens: Option<SystemOpens>,
    pub startup: Startup,
}

/// Paths the system asks the running Strax to open, one batch per request.
pub type SystemOpens = mpsc::UnboundedReceiver<Vec<PathBuf>>;

/// The comparison of `--diff` at start-up.
pub struct DiffStart {
    /// Left and right side as (window, tab) in `Boot::plans`.
    pub sides: [(usize, usize); 2],
    /// Sides that load before the first frame besides the active tabs,
    /// after them and in this order.
    pub loads: Vec<(usize, usize)>,
}

/// What happened.
#[derive(Debug)]
pub enum Message {
    /// Fonts and the first documents are loaded.
    Started(Result<Box<Opened>, oneshot::Canceled>),
    WindowOpened,
    /// Something in a window: a key, a click on a tab, an answer.
    Window(window::Id, WindowEvent),
    CloseRequested(window::Id),
    WindowClosed(window::Id),
    Focused(window::Id),
    /// Ctrl was released: a Ctrl+Tab walk ends.
    ControlReleased(window::Id),
    Escape(window::Id),
    Loaded {
        window: window::Id,
        tab: TabId,
        result: Box<LoadResult>,
    },
    FilesPicked {
        window: window::Id,
        files: Vec<std::path::PathBuf>,
    },
    FolderPicked {
        window: window::Id,
        folder: Option<std::path::PathBuf>,
    },
    SavePathPicked {
        window: window::Id,
        tab: TabId,
        path: Option<std::path::PathBuf>,
        then_close: bool,
    },
    /// Where to export the PDF of a tab (`None`: cancelled).
    PdfPathPicked {
        window: window::Id,
        tab: TabId,
        path: Option<std::path::PathBuf>,
    },
    /// The PDF of a tab is made, or could not be (GOAL.md, M31).
    Printed {
        window: window::Id,
        tab: TabId,
        printed: printing::Printed,
    },
    /// Time to write recovery copies and the session.
    PersistTick,
    /// settings.toml changed on disk.
    SettingsChanged,
    ReloadSettings,
    /// A second start handed over files.
    InstanceRequest(Box<instance::Request>),
    /// The system asks to open files (macOS: Finder, Dock, "Open With").
    SystemOpen(Vec<PathBuf>),
    /// The system fonts were added after the first frame; the value is how
    /// long reading them took.
    SystemFontsLoaded(Duration),
    /// A key the editor did not take, or a key while Alt is held.
    Key(window::Id, KeyInput),
    /// A mouse button went down somewhere in a window (Alt+click is no
    /// tap on Alt).
    MousePressed(window::Id),
    /// The left mouse button went up somewhere in a window.
    MouseReleased(window::Id),
    /// The clipboard for Paste.
    Pasted(window::Id, Option<String>),
    /// The system's appearance from iced (Windows, macOS).
    SystemTheme(iced::theme::Mode),
    /// The system's appearance from the desktop portal (Linux).
    Appearance(Option<bool>),
    /// Files in the themes folder changed.
    ThemeFilesChanged(Vec<std::path::PathBuf>),
    /// Files in the languages folder changed (GOAL.md, M32).
    LanguageFilesChanged(Vec<std::path::PathBuf>),
    /// The language files have settled after a change: read them again.
    ReloadLanguages,
    /// Something changed in the folder of an open file (GOAL.md, M24).
    OpenFileChanged(PathBuf),
    ReloadTheme,
    /// Shift went down or up (Shift+Enter in the search field goes back).
    Shift(bool),
    /// The syntax thread parsed a document or has something to say.
    Syntax(strax_app::syntax_thread::Report),
    /// A check for a new release or its download.
    Update(UpdateMessage),
    /// A terminal has output to show or its shell ended.
    Terminal(u64, strax_app::terminal::Event),
    /// The extension thread opened a view, rendered lines or stopped one.
    Extension(strax_app::extension_thread::Report),
    /// `git` read a committed file or a status, or lines were compared.
    Git(git::GitReport),
    /// The copy of a file on a server was sent, or not.
    Sent(sftp::Sent),
}

impl Message {
    /// Whether the session or the recovery copies may have to be written.
    fn changes_state(&self) -> bool {
        if let Self::Window(_, WindowEvent::Folder(event)) = self {
            return event.changes_state();
        }
        if let Self::Window(_, WindowEvent::Frame(event)) = self {
            return matches!(event, FrameEvent::Close);
        }
        !matches!(
            self,
            Self::WindowOpened
                | Self::Focused(_)
                | Self::Escape(_)
                | Self::PersistTick
                | Self::SettingsChanged
                | Self::ReloadSettings
                | Self::SystemFontsLoaded(_)
                | Self::Key(..)
                | Self::MousePressed(_)
                | Self::MouseReleased(_)
                | Self::SystemTheme(_)
                | Self::Appearance(_)
                | Self::ThemeFilesChanged(_)
                | Self::ReloadTheme
                | Self::LanguageFilesChanged(_)
                | Self::ReloadLanguages
                | Self::Shift(_)
                | Self::Syntax(_)
                | Self::Terminal(_, strax_app::terminal::Event::Output)
                | Self::Extension(_)
                | Self::Git(_)
                | Self::Window(
                    _,
                    WindowEvent::Editor(EditorEvent::VisibleLines(_))
                        | WindowEvent::OtherEditor(EditorEvent::VisibleLines(_))
                        | WindowEvent::MapLines(..)
                        | WindowEvent::Hex(HexEvent::View(_))
                        | WindowEvent::Search(SearchEvent::Counted(_))
                        | WindowEvent::Compare(
                            CompareEvent::Report(..)
                                | CompareEvent::ScrollTo(_)
                                | CompareEvent::Editor(_, EditorEvent::VisibleLines(_))
                        )
                )
        )
    }
}

/// What the widgets of a window report.
#[derive(Debug, Clone)]
pub enum WindowEvent {
    Editor(EditorEvent),
    /// The side of the split view without the keyboard (GOAL.md, M29).
    OtherEditor(EditorEvent),
    /// The lines the document map shows (GOAL.md, M30).
    MapLines(TabId, Range<usize>),
    SelectTab(TabId),
    CloseTab(TabId),
    Answer(Answer),
    /// Header, ribbon, menus, tab bar and status bar.
    Ui(UiEvent),
    Search(SearchEvent),
    /// File tree, quick open and find in files.
    Folder(FolderEvent),
    /// A comparison tab and its commands.
    Compare(CompareEvent),
    /// The settings dialog.
    Settings(SettingsEvent),
    /// The title bar's window buttons and the edges of the window.
    Frame(FrameEvent),
    /// The update dialog and the header button.
    Update(UpdateEvent),
    /// The About dialog.
    About(AboutEvent),
    /// The terminal below the text.
    Terminal(PanelEvent),
    /// The hex view in place of the text.
    Hex(HexEvent),
}

/// The application state.
pub struct App {
    folders: Option<Folders>,
    /// Where copies of server files lie, worked out once (GOAL.md, M22).
    remote_folders: Option<RemoteFolders>,
    /// Tabs of server files from the start, fetched after the first frame.
    remote_waiting: Vec<(window::Id, TabId)>,
    settings: Settings,
    /// Problems with settings.toml or the session, until the file changes.
    settings_notice: Option<String>,
    /// Problems with recovery copies, the session or the configuration
    /// folder; cleared by the next edit.
    notice: Option<String>,
    /// In the order they were opened, which is the order in the session.
    windows: Vec<(window::Id, Window)>,
    focused: Option<window::Id>,
    /// Zoom, ribbon and recent lists; the windows are added when written.
    session: Session,
    persistence: Persistence,
    background: Background,
    theme: EditorTheme,
    /// The chrome colours of the same theme.
    look: Look,
    /// The same theme for iced's own widgets (scroll bars).
    iced_theme: Theme,
    themes: Themes,
    /// tiny-skia draws: no shadows (see `themes::software_renderer`).
    software: bool,
    macros: MacroRecorder,
    recorded_macro: Option<Macro>,
    /// Watches the folders of open files once the first frame is there.
    file_watch: Option<file_watch::FileWatch>,
    /// The fields of Tools › Insert › Numbers, kept between uses.
    number_form: insert::NumberForm,
    /// What Strax put on the clipboard last, so Paste can give each cursor
    /// its part again.
    last_copy: Option<strax_core::ClipboardText>,
    /// The interface font found at a fixed path; the editor font stands in
    /// without one.
    interface_family: Option<&'static str>,
    /// The start-up fonts are loaded; text can be shaped.
    fonts_ready: bool,
    startup: Startup,
    /// The tabs the start-up threads load, in the order of `Opened::loads`.
    startup_tabs: Vec<(window::Id, TabId)>,
    /// A window presented its first frame with text.
    started: bool,
    /// Files the system asked to open before the start-up documents were
    /// loaded; `None` once they are.
    opens_before_start: Option<Vec<PathBuf>>,
    quitting: bool,
    /// The view of a window without tabs, which only exists for a moment.
    empty_view: ViewState,
    /// The open search bars.
    searches: HashMap<window::Id, SearchBar>,
    shift_held: bool,
    /// Why the session counts as remote (`remote_mode = "auto"`).
    remote_detected: Option<&'static str>,
    /// Ctrl+Shift+8 switched the invisible characters away from the setting.
    invisibles_toggled: bool,
    /// `STRAX_BENCH_FRAMES`: frame times are measured.
    frame_bench: Option<FrameBench>,
    /// `STRAX_BENCH_FOLDER`: quick open or find in files is measured.
    folder_bench: Option<FolderBench>,
    /// The syntax thread, once started, and the documents open there.
    syntax: SyntaxState,
    /// The files of the own languages (GOAL.md, M32).
    custom_languages: custom_languages::CustomLanguages,
    /// The terminals' events and the height of their panel.
    terminals: Terminals,
    /// The extension thread, from the first hex view on.
    extensions: Extensions,
    /// New releases: the daily check and the installation.
    updates: Updates,
}

impl App {
    pub fn boot(boot: Boot) -> (Self, Task<Message>) {
        let bench = boot.startup.bench;
        let themes_dir = themes::themes_dir(boot.folders.as_ref());
        let loaded = themes::load(&boot.settings, themes_dir.as_deref(), None);
        let font = themes::editor_font(&boot.settings, &loaded.theme, false);
        let zoom = boot.session.zoom_percent;
        let software = themes::software_renderer();
        let mut app = Self {
            persistence: Persistence::new(
                boot.folders.as_ref(),
                &boot.settings,
                boot.session_damaged,
                bench,
            ),
            remote_folders: boot.folders.as_ref().map(Folders::remote_folders),
            remote_waiting: Vec::new(),
            folders: boot.folders,
            settings: boot.settings,
            settings_notice: boot.notice,
            notice: None,
            windows: Vec::new(),
            focused: None,
            session: boot.session,
            background: Background::default(),
            theme: EditorTheme::new(std::sync::Arc::new(loaded.theme.clone()), font, zoom),
            // `show_theme` below sets the chrome look, with or without
            // shadows.
            look: Look::new(&loaded.theme, font, false),
            iced_theme: Theme::Dark,
            themes: Themes::default(),
            software,
            macros: MacroRecorder::default(),
            recorded_macro: None,
            number_form: insert::NumberForm::default(),
            file_watch: None,
            last_copy: None,
            interface_family: None,
            fonts_ready: false,
            startup: boot.startup,
            startup_tabs: Vec::new(),
            opens_before_start: Some(Vec::new()),
            started: false,
            quitting: false,
            empty_view: ViewState::default(),
            searches: HashMap::new(),
            shift_held: false,
            remote_detected: remote::detect(),
            invisibles_toggled: false,
            frame_bench: FrameBench::from_env(),
            folder_bench: FolderBench::from_env(),
            syntax: SyntaxState::default(),
            custom_languages: custom_languages::CustomLanguages::default(),
            terminals: Terminals::default(),
            extensions: Extensions::default(),
            updates: Updates::default(),
        };
        let mut tasks = vec![
            Task::perform(boot.opened, |opened| Message::Started(opened.map(Box::new))),
            iced::system::theme().map(Message::SystemTheme),
        ];
        if let Some(system_opens) = boot.system_opens {
            tasks.push(Task::run(system_opens, Message::SystemOpen));
        }
        for plan in boot.plans {
            let (window, active) = Window::planned(plan);
            let (id, opened) = window::open(window_settings());
            app.windows.push((id, window));
            if let Some(tab) = app.tab_mut(id, active) {
                tab.content = Content::Loading;
            }
            app.startup_tabs.push((id, active));
            tasks.push(after_open(opened));
        }
        if let Some(diff) = boot.diff {
            app.boot_comparison(&diff);
        }
        // Problems of the theme show in the first window.
        app.show_theme(loaded);
        (app, Task::batch(tasks))
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let persist = message.changes_state();
        let task = match message {
            Message::Started(opened) => self.on_started(opened),
            Message::WindowOpened => {
                self.startup.t_window.get_or_insert_with(Instant::now);
                Task::none()
            }
            Message::Window(id, event) => self.on_window_event(id, event),
            Message::CloseRequested(id) => self.on_close_requested(id),
            Message::WindowClosed(id) => self.on_window_closed(id),
            Message::Focused(id) => {
                self.focused = Some(id);
                if let Some(window) = self.window_mut(id) {
                    window.chrome.alt_down = false;
                }
                self.git_may_have_changed(id);
                Task::none()
            }
            Message::ControlReleased(id) => {
                if let Some(window) = self.window_mut(id) {
                    window.tabs.finish_walk();
                }
                Task::none()
            }
            Message::Escape(id) => self.on_escape(id),
            Message::Shift(held) => {
                self.shift_held = held;
                Task::none()
            }
            Message::Loaded {
                window,
                tab,
                result,
            } => self.on_loaded(window, tab, *result),
            Message::FilesPicked { window, files } => self.open_files(window, files),
            Message::FolderPicked { window, folder } => self.on_folder_picked(window, folder),
            Message::SavePathPicked {
                window,
                tab,
                path,
                then_close,
            } => self.on_save_path(window, tab, path, then_close),
            Message::PdfPathPicked { window, tab, path } => match path {
                Some(path) => self.make_pdf(window, tab, printing::PdfTarget::File(path)),
                None => Task::none(),
            },
            Message::Printed {
                window,
                tab,
                printed,
            } => {
                self.on_printed(window, tab, printed);
                Task::none()
            }
            Message::PersistTick => self.on_persist_tick(),
            Message::SettingsChanged => self.on_settings_changed(),
            Message::ReloadSettings => {
                self.reload_settings();
                self.after_settings_reload()
            }
            Message::InstanceRequest(request) => self.on_instance_request(*request),
            Message::SystemOpen(paths) => self.on_system_open(paths),
            Message::Syntax(report) => self.on_syntax_report(report),
            Message::SystemFontsLoaded(duration) => {
                if self.startup.verbose {
                    eprintln!(
                        "{BIN_NAME}: system fonts read in {:.1} ms",
                        duration.as_secs_f64() * 1000.0
                    );
                }
                self.on_system_fonts();
                Task::none()
            }
            Message::Key(id, input) => self.on_key(id, input),
            Message::MousePressed(id) => {
                if let Some(window) = self.window_mut(id) {
                    window.chrome.alt_down = false;
                    if let Some(dialog) = window.settings.as_mut() {
                        dialog.hide_focus();
                    }
                }
                Task::none()
            }
            Message::MouseReleased(id) => {
                self.on_mouse_released(id);
                Task::none()
            }
            Message::Pasted(id, text) => self.paste(id, text),
            Message::SystemTheme(mode) => {
                self.on_appearance(match mode {
                    iced::theme::Mode::Dark => Some(true),
                    iced::theme::Mode::Light => Some(false),
                    iced::theme::Mode::None => None,
                });
                Task::none()
            }
            Message::Appearance(dark) => {
                self.on_appearance(dark);
                Task::none()
            }
            Message::ThemeFilesChanged(paths) => self.on_theme_files_changed(paths),
            Message::LanguageFilesChanged(paths) => self.on_language_files_changed(paths),
            Message::ReloadLanguages => {
                self.load_custom_languages();
                Task::none()
            }
            Message::ReloadTheme => {
                self.reload_theme();
                Task::none()
            }
            Message::Update(message) => self.on_update_message(message),
            Message::Terminal(terminal, event) => self.on_terminal_event(terminal, event),
            Message::Extension(report) => self.on_extension_report(report),
            Message::Git(report) => self.on_git_report(report),
            Message::Sent(sent) => self.on_sent(sent),
            Message::OpenFileChanged(path) => self.on_open_file_changed(path),
        };
        self.follow_splits();
        self.sync_syntax();
        self.settle_terminal_focus();
        let task = Task::batch([
            task,
            self.refresh_searches(),
            self.sync_comparisons(),
            self.sync_git(),
            self.sync_sends(),
            self.sync_file_watch(),
        ]);
        if persist {
            Task::batch([task, self.schedule_persist()])
        } else {
            task
        }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            window::close_requests().map(Message::CloseRequested),
            window::close_events().map(Message::WindowClosed),
            window::resize_events()
                .map(|(id, _)| Message::Window(id, WindowEvent::Frame(FrameEvent::Resized))),
            event::listen_with(window_event),
            iced::system::theme_changes().map(Message::SystemTheme),
            event::listen_with(shift_event),
        ])
    }

    pub fn title(&self, id: window::Id) -> String {
        let app = app_name();
        let Some(window) = self.window(id) else {
            return app;
        };
        let Some(tab) = window.active() else {
            return app;
        };
        let dirty = if tab.is_dirty() { " ●" } else { "" };
        let folder = window
            .folder
            .as_deref()
            .map(|folder| format!(" – {}", strax_app::paths::label(folder)))
            .unwrap_or_default();
        format!("{}{dirty}{folder} – {app}", tab.label())
    }

    /// The theme for iced's own widgets, from the colours of the theme
    /// shown.
    pub fn iced_theme(&self, _id: window::Id) -> Theme {
        self.iced_theme.clone()
    }

    pub fn style(&self, _theme: &Theme) -> iced::theme::Style {
        iced::theme::Style {
            background_color: self.theme.background,
            text_color: self.theme.foreground,
        }
    }

    fn on_started(&mut self, opened: Result<Box<Opened>, oneshot::Canceled>) -> Task<Message> {
        let loaded = self.apply_startup_documents(opened);
        Task::batch([loaded, self.open_waiting_system_files()])
    }

    /// Fonts and the start-up documents into their tabs.
    fn apply_startup_documents(
        &mut self,
        opened: Result<Box<Opened>, oneshot::Canceled>,
    ) -> Task<Message> {
        self.startup.t_loaded = Some(Instant::now());
        self.fonts_ready = true;
        let targets = std::mem::take(&mut self.startup_tabs);
        let Ok(opened) = opened else {
            // No start-up thread: load here, then tab by tab.
            let fonts = fonts::load_startup_fonts();
            self.interface_family = fonts.interface_family;
            self.look = self.chrome_look();
            let tasks: Vec<_> = targets
                .into_iter()
                .map(|(window, tab)| {
                    if let Some(tab) = self.tab_mut(window, tab) {
                        tab.content = Content::Waiting;
                    }
                    self.load_tab(window, tab)
                })
                .collect();
            return Task::batch(tasks);
        };
        let opened = *opened;
        self.interface_family = opened.fonts.interface_family;
        self.look = self.chrome_look();
        self.startup.fonts = Some((opened.fonts.finished, opened.fonts.duration));
        self.startup.documents = Some(opened.finished);
        self.startup.open = opened.loads.first().map(|load| load.took);
        for ((window, tab), result) in targets.into_iter().zip(opened.loads) {
            if self.startup.bench
                && let Err(reason) = &result.document
            {
                eprintln!("{BIN_NAME}: cannot measure: {reason}");
                std::process::exit(1);
            }
            if result.later {
                // A file on a server: fetched after the first frame, which
                // says so meanwhile. No network before the first frame.
                self.wait_for_server(window, tab);
                continue;
            }
            self.apply_load(window, tab, result);
        }
        Task::none()
    }

    fn on_window_event(&mut self, id: window::Id, event: WindowEvent) -> Task<Message> {
        match event {
            WindowEvent::Editor(EditorEvent::Action(action)) => self.on_action(id, action),
            WindowEvent::Editor(EditorEvent::Presented) => self.on_presented(id),
            WindowEvent::Editor(EditorEvent::VisibleLines(lines)) => {
                self.on_visible_lines(id, lines)
            }
            // A click or key on the other side moves the keyboard there
            // first.
            WindowEvent::OtherEditor(EditorEvent::Action(action)) => {
                let focus = self.focus_other_side(id);
                Task::batch([focus, self.on_action(id, action)])
            }
            WindowEvent::OtherEditor(EditorEvent::Presented) => Task::none(),
            WindowEvent::OtherEditor(EditorEvent::VisibleLines(lines)) => {
                self.on_other_lines(id, lines)
            }
            WindowEvent::MapLines(tab, lines) => self.on_map_lines(id, tab, lines),
            WindowEvent::Search(event) => self.on_search_event(id, event),
            WindowEvent::SelectTab(tab) => {
                self.dismiss(id);
                self.show(id, tab)
            }
            WindowEvent::CloseTab(tab) => self.request_close_tab(id, tab),
            WindowEvent::Answer(answer) => self.answer(id, answer),
            WindowEvent::Ui(event) => self.on_ui(id, event),
            WindowEvent::Folder(event) => self.on_folder_event(id, event),
            WindowEvent::Compare(event) => self.on_compare_event(id, event),
            WindowEvent::Settings(event) => self.on_settings_event(id, event),
            WindowEvent::Frame(event) => self.on_frame_event(id, event),
            WindowEvent::Update(event) => self.on_update_event(id, event),
            WindowEvent::About(event) => self.on_about_event(id, event),
            WindowEvent::Terminal(event) => self.on_panel_event(id, event),
            WindowEvent::Hex(event) => self.on_hex_event(id, event),
        }
    }

    fn on_action(&mut self, id: window::Id, action: Action) -> Task<Message> {
        let search_has_focus = self.search_has_focus(id);
        // Saving in a comparison saves the focused side's tab.
        let focused = self.focused_tab_id(id);
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        if window.prompt.is_some() {
            return Task::none();
        }
        let active = window.tabs.active_id();
        match action {
            Action::Edit(Command::Tab) if search_has_focus => self.refocus_search(id),
            Action::Edit(command) => {
                if let Some(task) = self.completion_key(id, &command) {
                    return task;
                }
                if matches!(
                    command,
                    Command::PlaceCursor { .. }
                        | Command::ToggleCursor { .. }
                        | Command::ColumnSelect { .. }
                ) {
                    self.search_lost_focus(id);
                }
                let trigger = completion::Trigger::of(&command);
                self.edit(id, command);
                self.follow_completion(id, trigger);
                Task::none()
            }
            Action::Save => focused.map_or_else(Task::none, |(window, tab)| {
                self.save(window, tab, None, false)
            }),
            Action::SaveAs => focused.map_or_else(Task::none, |(window, tab)| {
                self.save_as_dialog(window, tab, false)
            }),
            Action::Open => self.open_dialog(id),
            Action::OpenFolder => self.folder_dialog(id),
            Action::NewTab => self.new_tab(id),
            Action::NewWindow => self.open_window(WindowPlan::default()).1,
            Action::CloseTab => {
                active.map_or_else(Task::none, |tab| self.request_close_tab(id, tab))
            }
            Action::ReopenClosedTab => self.reopen_closed(id),
            Action::SwitchTabRecent { backward } => {
                let shown = window.tabs.walk_recent(backward);
                shown.map_or_else(Task::none, |tab| self.load_tab(id, tab))
            }
            Action::SwitchTabInBar { backward } => {
                let shown = window.tabs.step_in_bar(backward);
                shown.map_or_else(Task::none, |tab| self.load_tab(id, tab))
            }
            Action::OpenSettings => self.open_settings_dialog(id),
            Action::ZoomIn | Action::ZoomOut | Action::ZoomReset => {
                self.zoom(&action);
                Task::none()
            }
            Action::ToggleInvisibles => {
                self.invisibles_toggled = !self.invisibles_toggled;
                Task::none()
            }
            Action::Find => self.open_search(id, Mode::Find),
            Action::Replace => self.open_search(id, Mode::Replace),
            Action::GoToLine => self.open_search(id, Mode::GoToLine),
            Action::Complete => {
                self.open_completion(id);
                Task::none()
            }
            Action::FindNext => self.find_from_keys(id, false),
            Action::FindPrevious => self.find_from_keys(id, true),
            Action::Copy => self.copy_to_clipboard(id, false),
            Action::Cut => self.copy_to_clipboard(id, true),
            Action::Paste => self.paste_from_clipboard(id),
            Action::QuickOpen => self.open_quick_open(id),
            Action::ToggleFileTree => self.toggle_tree(id),
            Action::FindInFiles => self.open_find_in_files(id),
            Action::ToggleTerminal => self.toggle_terminal(id),
            Action::NextDifference { backward } => self.jump_to_difference(id, backward),
            Action::TakeBlock { to_right } => self.take_block_at_cursor(id, to_right),
            Action::FocusSide { right } => self.focus_side(id, right),
            Action::FunctionList => self.open_function_list(id),
            Action::Ui(action) => self.on_bound_ui_action(id, action),
        }
    }

    /// The editor look at another zoom, in percent.
    fn zoomed(&self, zoom: u16) -> EditorTheme {
        themes::editor_theme(
            &self.settings,
            self.theme.source.clone(),
            self.theme.font,
            zoom,
        )
    }

    /// Ctrl+Plus, Ctrl+Minus, Ctrl+0 and Ctrl+wheel: the editor text of all
    /// tabs in steps of `zoom_step` between 50 and 400 %, kept in the session.
    fn zoom(&mut self, action: &Action) {
        let step = self.settings.zoom_step;
        let zoom = self.theme.zoom;
        let zoom = match action {
            Action::ZoomIn => zoom.saturating_add(step).min(ZOOM_MAX),
            Action::ZoomOut => zoom.saturating_sub(step).max(ZOOM_MIN),
            _ => 100,
        };
        if zoom != self.theme.zoom {
            self.theme = self.zoomed(zoom);
            self.session.zoom_percent = zoom;
        }
    }

    /// Remote mode: as set, or as detected for `auto`. The only place that
    /// decides it; the chrome look (shadows) and the editor ask here.
    fn remote(&self) -> bool {
        remote::remote(self.settings.remote_mode, self.remote_detected.is_some())
    }

    /// The invisible characters to show: the setting, or after Ctrl+Shift+8
    /// all of them (none if the setting already shows all).
    fn invisibles(&self) -> Invisibles {
        match (self.invisibles_toggled, self.settings.show_invisibles) {
            (false, setting) => setting,
            (true, Invisibles::All) => Invisibles::None,
            (true, _) => Invisibles::All,
        }
    }

    /// Applies a command to the active document, in a comparison to the
    /// focused side.
    fn edit(&mut self, id: window::Id, command: Command) {
        self.macros.record(&command);
        let Some(tab) = self.focused_tab_mut(id) else {
            return;
        };
        let following = tab.follow.is_some();
        let Content::Ready(document) = &mut tab.content else {
            return;
        };
        if document.refuses(&command) {
            // Shown when a key would change a read-only text.
            let notice = if following {
                tr(
                    "This tab follows its file and is read-only meanwhile. Stop with Following in the status bar.",
                )
            } else {
                tr(
                    "This tab is read-only. Switch it off with Read-only in the menu or the status bar.",
                )
            };
            tab.notice = Some(notice.into());
            return;
        }
        let text_before = document.text_revision();
        if !document.apply(command) {
            return;
        }
        let text_changed = document.text_revision() != text_before;
        tab.notice = None;
        if text_changed {
            tab.changed_since.get_or_insert_with(Instant::now);
            self.notice = None;
        }
    }

    /// The first frame of a window with text has been presented.
    fn on_presented(&mut self, id: window::Id) -> Task<Message> {
        self.ack(id);
        if self.started {
            return Task::batch([self.bench_frame(id), self.folder_bench_frame(id)]);
        }
        self.started = true;
        // A GPU that fails hands over to tiny-skia without asking.
        let drawn_by = self
            .window(id)
            .and_then(|window| window.probe.renderer.get());
        if drawn_by == Some("tiny-skia") && !self.software {
            self.software = true;
            self.look = self.chrome_look();
        }
        if self.startup.bench && self.active_comparison(id).is_some() {
            // `--bench-startup --diff` reports when the differences show.
            return Task::none();
        }
        if self.startup.measuring()
            && let Some(window) = self.window(id)
        {
            let report = self.startup.report(
                &window.probe,
                self.focused_document(id),
                window.tabs.len(),
                self.interface_family,
                None,
            );
            if self.startup.bench {
                println!("{report}");
                return iced::exit();
            }
            eprintln!("{BIN_NAME}: {report}");
        }
        // Fallback fonts for characters the bundled fonts lack, the
        // single-instance server and the settings watcher: only now, so they
        // never delay the first frame.
        let system_fonts = Task::perform(fonts::load_system_fonts_in_background(), |duration| {
            Message::SystemFontsLoaded(duration.unwrap_or_default())
        });
        let bench = self.bench_frame(id);
        let folder_bench = self.folder_bench_frame(id);
        Task::batch([
            system_fonts,
            self.start_background(),
            self.start_theme_watch(),
            self.start_folders(),
            self.start_update_checks(),
            self.fetch_waiting_remote(),
            bench,
            folder_bench,
        ])
    }

    /// Opens a window as planned and loads its active tab.
    fn open_window(&mut self, plan: WindowPlan) -> (window::Id, Task<Message>) {
        let (window, active) = Window::planned(plan);
        let (id, opened) = window::open(window_settings());
        self.windows.push((id, window));
        let load = self.load_tab(id, active);
        (id, Task::batch([after_open(opened), load]))
    }

    /// Activates a tab, loads it if needed and brings its window forward.
    fn show(&mut self, id: window::Id, tab: TabId) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        window.tabs.activate(tab);
        let load = self.load_tab(id, tab);
        if self.focused == Some(id) {
            load
        } else {
            Task::batch([load, window::gain_focus(id)])
        }
    }

    /// Starts loading a tab that is not loaded yet. New documents need no
    /// thread.
    fn load_tab(&mut self, id: window::Id, tab_id: TabId) -> Task<Message> {
        let recovery_dir = self.folders.as_ref().map(Folders::recovery_dir);
        let remote_folders = self.remote_folders.clone();
        let settings = self.settings.clone();
        let Some(tab) = self.tab_mut(id, tab_id) else {
            return Task::none();
        };
        if !matches!(tab.content, Content::Waiting) {
            return Task::none();
        }
        if tab.path.is_none() && tab.backup.is_none() {
            tab.content = Content::Ready(Box::new(new_document(&settings)));
            return Task::none();
        }
        tab.content = Content::Loading;
        let remote = remote_folders.and_then(|folders| {
            let file = folders.file_of(tab.path.as_ref()?)?;
            Some(RemoteRequest {
                folders,
                file,
                later: false,
            })
        });
        if let Some(remote) = &remote {
            // Up to the connection timeout; the tab says why it is empty.
            tab.notice = Some(sftp::fetching_notice(&remote.file));
        }
        let request = LoadRequest {
            path: tab.path.clone(),
            encoding: tab.restored.encoding.clone(),
            backup: tab.backup.as_ref().and_then(|name| {
                recovery_dir
                    .as_ref()
                    .and_then(|folder| recovery::path_of(folder, name))
            }),
            cursor: tab.restored.cursor,
            read_only: tab.restored.read_only,
            remote,
        };
        let receiver = startup::load_later(request, settings);
        Task::perform(receiver, move |result| Message::Loaded {
            window: id,
            tab: tab_id,
            result: Box::new(result.unwrap_or_else(|_| LoadResult {
                document: Err(NotLoaded::failed(tr("Loading stopped unexpectedly."))),
                notice: None,
                took: Duration::ZERO,
                later: false,
            })),
        })
    }

    fn on_loaded(&mut self, id: window::Id, tab: TabId, result: LoadResult) -> Task<Message> {
        let failed = result.document.is_err();
        self.apply_load(id, tab, result);
        if failed {
            // No text will be drawn; a second start must not wait for it.
            self.ack(id);
        }
        self.continue_closing(id)
    }

    fn apply_load(&mut self, id: window::Id, tab: TabId, result: LoadResult) {
        if let Some(loaded) = self.tab_mut(id, tab) {
            loaded.accept(result);
        }
        self.select_pending_spot(id, tab);
    }

    fn window(&self, id: window::Id) -> Option<&Window> {
        self.windows
            .iter()
            .find(|(window, _)| *window == id)
            .map(|(_, window)| window)
    }

    fn window_mut(&mut self, id: window::Id) -> Option<&mut Window> {
        self.windows
            .iter_mut()
            .find(|(window, _)| *window == id)
            .map(|(_, window)| window)
    }

    /// A tab of window `id`, or a comparison's own side there (so loading
    /// reaches it).
    fn tab_mut(&mut self, id: window::Id, tab: TabId) -> Option<&mut Tab> {
        let window = self.window_mut(id)?;
        if window.tabs.get(tab).is_some() {
            return window.tabs.get_mut(tab);
        }
        Self::own_side_mut(window, tab)
    }
}

fn window_settings() -> window::Settings {
    window_icon::window_settings(window_frame::window_settings(window::Settings {
        size: Size::new(1200.0, 800.0),
        // Closing asks about unsaved tabs or keeps them for the next start.
        exit_on_close_request: false,
        ..window::Settings::default()
    }))
}

/// What follows the opening of a window: it counts for the start-up
/// measurement and gets its icon where that needs an open window.
fn after_open(opened: Task<window::Id>) -> Task<Message> {
    opened.then(|id| {
        Task::batch([
            Task::done(Message::WindowOpened),
            window_icon::once_open(id),
        ])
    })
}

/// Events the application needs from every window, whatever has the focus.
fn window_event(event: Event, status: event::Status, id: window::Id) -> Option<Message> {
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(Named::Escape),
            ..
        }) => Some(Message::Escape(id)),
        // Keys the editor did not take go to the chrome (key tips, Ctrl+F1).
        // With Alt held every key counts, Shift and Ctrl too, so Alt+key,
        // Shift+Alt+drag and Shift+Alt+I do not show key tips. Otherwise
        // Shift, Ctrl and the logo key alone matter to nobody.
        Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            modifiers,
            physical_key,
            ..
        }) if modifiers.alt()
            || (status == event::Status::Ignored
                && !matches!(
                    key,
                    keyboard::Key::Named(Named::Shift | Named::Control | Named::Super)
                )) =>
        {
            Some(Message::Key(
                id,
                KeyInput {
                    latin: key.to_latin(physical_key),
                    key,
                    modifiers,
                    pressed: true,
                    captured: status == event::Status::Captured,
                },
            ))
        }
        Event::Keyboard(keyboard::Event::KeyReleased {
            key: key @ keyboard::Key::Named(Named::Alt),
            modifiers,
            ..
        }) => Some(Message::Key(
            id,
            KeyInput {
                key,
                latin: None,
                modifiers,
                pressed: false,
                captured: false,
            },
        )),
        Event::Mouse(mouse::Event::ButtonPressed(_)) => Some(Message::MousePressed(id)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
            Some(Message::MouseReleased(id))
        }
        Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) if !modifiers.control() => {
            Some(Message::ControlReleased(id))
        }
        Event::Window(window::Event::Focused) => Some(Message::Focused(id)),
        _ => None,
    }
}

/// Whether Shift is held, for Shift+Enter in the search field.
fn shift_event(event: Event, _status: event::Status, _id: window::Id) -> Option<Message> {
    match event {
        Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
            Some(Message::Shift(modifiers.shift()))
        }
        _ => None,
    }
}
