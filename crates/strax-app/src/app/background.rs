//! What runs beside the windows, started only after the first frame: the
//! single-instance server that takes files from second starts, and the
//! watcher that applies changes to settings.toml. Files the system asks to
//! open (macOS: the Finder) take the same way as those of second starts.

use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use iced::futures::channel::{mpsc, oneshot};
use iced::{Task, window};
use notify::{RecursiveMode, Watcher};

use strax_app::instance::{self, Contact, Request, Server};
use strax_app::key_bindings;
use strax_app::loader::apply_settings;
use strax_app::locale::{self, set_interface_language};
use strax_app::restore::WindowPlan;
use strax_app::settings_file;

use super::{App, Message};
use crate::BIN_NAME;

/// Waits this long after a change to settings.toml before reading it:
/// editors often write a file in several steps.
const SETTINGS_SETTLE: Duration = Duration::from_millis(150);

#[derive(Default)]
pub struct Background {
    /// Our entry in the instance file, removed on quit.
    contact: Option<Contact>,
    /// Requests from second starts; answered when their window has shown
    /// the tabs.
    acks: Vec<(window::Id, Request)>,
    watcher: Option<notify::RecommendedWatcher>,
    reload_pending: bool,
}

impl std::fmt::Debug for Background {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Background")
            .field("contact", &self.contact)
            .field("acks", &self.acks.len())
            .field("watching", &self.watcher.is_some())
            .finish()
    }
}

/// A task that finishes after `delay`. Without a timer thread it never
/// finishes, which only delays writing to quitting.
pub fn after(delay: Duration) -> Task<()> {
    let (sender, receiver) = oneshot::channel();
    let spawned = thread::Builder::new().name("timer".into()).spawn(move || {
        thread::sleep(delay);
        let _ = sender.send(());
    });
    match spawned {
        Ok(_) => Task::perform(receiver, |_| ()),
        Err(_) => Task::none(),
    }
}

impl App {
    /// After the first frame.
    pub(super) fn start_background(&mut self) -> Task<Message> {
        if self.startup.bench {
            return Task::none();
        }
        // The own languages before the syntax thread, so documents open
        // there in their language.
        let languages = self.start_custom_languages();
        Task::batch([
            self.watch_settings(),
            self.serve_instance(),
            languages,
            self.start_syntax(),
        ])
    }

    /// Before quitting: no more requests, no instance file.
    pub(super) fn stop_background(&mut self) {
        self.background.watcher = None;
        self.background.acks.clear();
        if let (Some(contact), Some(folders)) = (self.background.contact.take(), &self.folders) {
            instance::remove_contact(&folders.instance_file(), &contact);
        }
    }

    /// Listens for second starts and tells them where in the instance file.
    fn serve_instance(&mut self) -> Task<Message> {
        if !self.settings.single_instance {
            return Task::none();
        }
        let Some(folders) = &self.folders else {
            return Task::none();
        };
        let file = folders.instance_file();
        let server = match Server::bind() {
            Ok(server) => server,
            Err(error) => {
                self.log(&format!("no single-instance server: {error}"));
                return Task::none();
            }
        };
        let contact = server.contact().clone();
        if let Err(error) = instance::write_contact(&file, &contact) {
            self.log(&format!("instance file not written: {error}"));
            return Task::none();
        }
        let (sender, receiver) = mpsc::unbounded();
        if let Err(error) = server.serve(move |request| sender.unbounded_send(request).is_ok()) {
            instance::remove_contact(&file, &contact);
            self.log(&format!("no single-instance server: {error}"));
            return Task::none();
        }
        self.background.contact = Some(contact);
        Task::run(receiver, |request| {
            Message::InstanceRequest(Box::new(request))
        })
    }

    /// Opens the files of a second start in the window used last, or a new
    /// window when it brought none.
    pub(super) fn on_instance_request(&mut self, request: Request) -> Task<Message> {
        if self.quitting {
            return Task::none();
        }
        let (target, task) = self.open_handed_over(&request.paths);
        if let Some(window) = self.window(target) {
            window.probe.arm();
        }
        self.background.acks.push((target, request));
        Task::batch([task, window::gain_focus(target)])
    }

    /// Opens files the system asks for like those of a second start. Until
    /// the start-up documents are loaded they wait, so that an empty
    /// start-up tab can give way to them.
    pub(super) fn on_system_open(&mut self, paths: Vec<PathBuf>) -> Task<Message> {
        if let Some(waiting) = &mut self.opens_before_start {
            waiting.extend(paths);
            return Task::none();
        }
        if self.quitting || paths.is_empty() {
            return Task::none();
        }
        let (target, task) = self.open_handed_over(&paths);
        Task::batch([task, window::gain_focus(target)])
    }

    /// Once the start-up documents are loaded: the files the system asked
    /// for in the meantime.
    pub(super) fn open_waiting_system_files(&mut self) -> Task<Message> {
        let waiting = self.opens_before_start.take().unwrap_or_default();
        if waiting.is_empty() {
            return Task::none();
        }
        self.on_system_open(waiting)
    }

    /// Files from outside, as on the command line: in the window used last,
    /// or a new window when there are none (or no files: a second start
    /// without files asks for a window).
    fn open_handed_over(&mut self, paths: &[PathBuf]) -> (window::Id, Task<Message>) {
        let target = self
            .focused
            .filter(|id| self.window(*id).is_some())
            .or_else(|| self.windows.last().map(|(id, _)| *id));
        match (target, instance::diff_files(paths)) {
            (Some(target), Some(files)) => (target, self.compare_files(target, files)),
            (Some(target), None) if !paths.is_empty() => {
                (target, self.open_files(target, paths.to_vec()))
            }
            _ => self.open_window(WindowPlan::default()),
        }
    }

    /// The window shows its tabs: second starts waiting for it may finish.
    pub(super) fn ack(&mut self, id: window::Id) {
        let (done, waiting) = std::mem::take(&mut self.background.acks)
            .into_iter()
            .partition(|(window, _)| *window == id);
        self.background.acks = waiting;
        for (_, request) in done {
            request.opened();
        }
    }

    /// A closed window answers nobody; its second starts stop waiting.
    pub(super) fn forget_acks(&mut self, id: window::Id) {
        self.background.acks.retain(|(window, _)| *window != id);
    }

    /// Watches the configuration folder (editors save by renaming, so the
    /// file alone would be lost after the first save). Without the folder
    /// there is nothing to watch until the settings are opened.
    pub(super) fn watch_settings(&mut self) -> Task<Message> {
        if self.background.watcher.is_some() || self.startup.bench {
            return Task::none();
        }
        let Some(folders) = &self.folders else {
            return Task::none();
        };
        let file = folders.settings_file();
        if !folders.config.is_dir() {
            return Task::none();
        }
        let (sender, receiver) = mpsc::unbounded();
        let name = file.file_name().map(ToOwned::to_owned);
        let watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
            let Ok(event) = event else {
                return;
            };
            let ours = event
                .paths
                .iter()
                .any(|path| path.file_name() == name.as_deref());
            if ours && !event.kind.is_access() {
                let _ = sender.unbounded_send(());
            }
        });
        let watched = watcher.and_then(|mut watcher| {
            watcher
                .watch(&folders.config, RecursiveMode::NonRecursive)
                .map(|()| watcher)
        });
        match watched {
            Ok(watcher) => {
                self.background.watcher = Some(watcher);
                Task::run(receiver, |()| Message::SettingsChanged)
            }
            Err(error) => {
                self.log(&format!("settings.toml is not watched: {error}"));
                Task::none()
            }
        }
    }

    pub(super) fn on_settings_changed(&mut self) -> Task<Message> {
        if self.background.reload_pending {
            return Task::none();
        }
        self.background.reload_pending = true;
        after(SETTINGS_SETTLE).map(|()| Message::ReloadSettings)
    }

    /// Reads settings.toml again and applies it to every open document.
    /// The renderer, the session and the single instance follow at the
    /// next start.
    pub(super) fn reload_settings(&mut self) {
        self.background.reload_pending = false;
        let Some(folders) = &self.folders else {
            return;
        };
        let read = settings_file::read(&folders.settings_file());
        key_bindings::install(read.keys);
        set_interface_language(locale::resolve(read.settings.interface_language));
        self.settings = read.settings;
        self.settings_notice = read.notice;
        for (_, window) in &mut self.windows {
            for (_, tab) in window.tabs.iter_mut() {
                if let Some(document) = tab.document_mut() {
                    apply_settings(document, &self.settings);
                }
            }
        }
        if !self.settings.document_map {
            self.forget_map_lines();
        }
    }

    pub(super) fn log(&self, message: &str) {
        if self.startup.verbose {
            eprintln!("{BIN_NAME}: {message}");
        }
    }
}
