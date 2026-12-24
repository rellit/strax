//! Updates in the application (`strax_app::update`): the daily check after
//! the first frame, the header button while a newer release waits, the
//! dialog with what changed, and installing it in the way Strax was
//! installed. Checks and downloads run on threads of their own; nothing
//! happens before the first frame or during `--bench-startup`.

use std::path::PathBuf;
use std::process::Command;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use iced::futures::channel::oneshot;
use iced::{Task, window};

use strax_app::locale::{tr, trf};
use strax_app::program;
use strax_app::update::{
    self, AUR_HELPERS, Check, Downloader, Facts, Install, Plan, Release, Source, UpdateError,
    Version,
};

use super::background::after;
use super::{App, Message};
use crate::BIN_NAME;

/// The first automatic check waits this long after the first frame, so it
/// never competes with what follows the start.
const FIRST_CHECK_DELAY: Duration = Duration::from_secs(10);

/// What the update machinery reports back.
#[derive(Debug)]
pub enum UpdateMessage {
    /// An automatic check is due; the number tells which schedule set it.
    Due(u64),
    Checked {
        result: Result<(Check, Install), String>,
        /// The user asked; a failure shows in the dialog.
        asked: bool,
    },
    /// The package is downloaded and checked, or why not.
    Prepared(Result<Prepared, String>),
}

/// A package ready to install.
#[derive(Debug)]
pub enum Prepared {
    /// Run this (the installer, or opening the disk image) once Strax has
    /// quit.
    AfterQuit(Command),
    /// The new AppImage is in place at this path.
    Replaced(PathBuf),
}

/// What the update dialog and the header button ask for.
#[derive(Debug, Clone)]
pub enum UpdateEvent {
    /// The header button or the menu entry: show the dialog, checking first
    /// when no release is known yet.
    Open,
    Close,
    Install,
    /// Do not offer this version again.
    Skip,
    /// Quit and start the new AppImage.
    Restart,
    OpenPage,
}

/// The state of updates, shared by all windows.
#[derive(Default)]
pub struct Updates {
    /// The latest release when it is newer than the running version.
    pub release: Option<Box<Release>>,
    /// How to install `release` here.
    pub plan: Option<Plan>,
    pub phase: Phase,
    /// Increases with every schedule, so a timer of an earlier one is
    /// ignored.
    schedule: u64,
    /// Started when Strax has quit: the installer or the new AppImage.
    after_quit: Option<Command>,
}

/// Where checking or installing stands.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    Checking,
    /// The last check found no newer release.
    UpToDate(Version),
    /// The last check or installation failed.
    Failed(String),
    Downloading,
    /// The new AppImage is in place; restarting starts it.
    Replaced(PathBuf),
    /// The AUR helper runs in a terminal.
    InTerminal {
        terminal: String,
        command: String,
    },
}

/// The running version.
pub fn running_version() -> Version {
    // Cargo guarantees a Semantic Versioning version in Cargo.toml, so
    // this only falls back if the manifest is broken.
    Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or(Version {
        major: 0,
        minor: 0,
        patch: 0,
        pre: String::new(),
    })
}

/// Where releases come from: the repository in Cargo.toml. Debug builds
/// take `STRAX_UPDATE_SOURCE`, a server laid out like GitHub, for tests.
fn source() -> Option<Source> {
    #[cfg(debug_assertions)]
    if let Some(base) = std::env::var_os("STRAX_UPDATE_SOURCE") {
        return Some(Source::at(&base.to_string_lossy()));
    }
    Source::github(env!("CARGO_PKG_REPOSITORY"))
}

fn user_agent() -> String {
    format!("{BIN_NAME}/{}", env!("CARGO_PKG_VERSION"))
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64)
}

/// Runs `work` on a thread of its own and reports its result.
fn on_thread<T: Send + 'static>(
    name: &str,
    work: impl FnOnce() -> T + Send + 'static,
    report: impl Fn(T) -> Message + Send + 'static,
) -> Task<Message> {
    let (sender, receiver) = oneshot::channel();
    let spawned = thread::Builder::new().name(name.into()).spawn(move || {
        let _ = sender.send(work());
    });
    match spawned {
        Ok(_) => Task::perform(receiver, move |result| match result {
            Ok(value) => report(value),
            Err(_) => Message::Update(UpdateMessage::Prepared(Err(tr(
                "The update stopped unexpectedly.",
            )
            .into()))),
        }),
        Err(_) => Task::none(),
    }
}

impl App {
    /// After the first frame: the daily check, unless switched off or
    /// measuring.
    pub(super) fn start_update_checks(&mut self) -> Task<Message> {
        // `--verbose` only reports; the measurements must not be disturbed.
        let measuring =
            self.startup.bench || self.frame_bench.is_some() || self.folder_bench.is_some();
        if measuring || !self.settings.check_for_updates {
            return Task::none();
        }
        self.schedule_update_check()
    }

    /// The next automatic check: once a day after the last one, at the
    /// earliest a moment after the start.
    fn schedule_update_check(&mut self) -> Task<Message> {
        self.updates.schedule += 1;
        let schedule = self.updates.schedule;
        let since = self
            .session
            .update_checked
            .map_or(update::CHECK_INTERVAL, |last| now() - last);
        let wait = u64::try_from(update::CHECK_INTERVAL - since).unwrap_or(0);
        let delay = Duration::from_secs(wait).max(FIRST_CHECK_DELAY);
        after(delay).map(move |()| Message::Update(UpdateMessage::Due(schedule)))
    }

    pub(super) fn on_update_message(&mut self, message: UpdateMessage) -> Task<Message> {
        match message {
            UpdateMessage::Due(schedule) => {
                let busy = matches!(self.updates.phase, Phase::Checking | Phase::Downloading);
                if schedule != self.updates.schedule
                    || busy
                    || !self.settings.check_for_updates
                    || !update::is_due(self.session.update_checked, now())
                {
                    return Task::none();
                }
                self.check_for_updates(false)
            }
            UpdateMessage::Checked { result, asked } => self.on_checked(result, asked),
            UpdateMessage::Prepared(Ok(Prepared::AfterQuit(command))) => {
                self.updates.after_quit = Some(command);
                self.quit()
            }
            UpdateMessage::Prepared(Ok(Prepared::Replaced(path))) => {
                self.updates.phase = Phase::Replaced(path);
                Task::none()
            }
            UpdateMessage::Prepared(Err(message)) => {
                self.updates.phase = Phase::Failed(message);
                Task::none()
            }
        }
    }

    fn check_for_updates(&mut self, asked: bool) -> Task<Message> {
        let Some(source) = source() else {
            self.updates.phase = Phase::Failed(tr("No address for releases is known.").into());
            return Task::none();
        };
        self.updates.phase = Phase::Checking;
        on_thread(
            "update-check",
            move || {
                let downloader =
                    Downloader::find(user_agent()).map_err(|error| error.to_string())?;
                let check = update::check(&downloader, &source, BIN_NAME, &running_version())
                    .map_err(|error| error.to_string())?;
                Ok((check, Install::from_facts(&Facts::gather(BIN_NAME))))
            },
            move |result| Message::Update(UpdateMessage::Checked { result, asked }),
        )
    }

    fn on_checked(
        &mut self,
        result: Result<(Check, Install), String>,
        asked: bool,
    ) -> Task<Message> {
        match result {
            Ok((check, install)) => {
                self.session.update_checked = Some(now());
                match check {
                    Check::UpToDate(latest) => {
                        self.updates.release = None;
                        self.updates.plan = None;
                        self.updates.phase = Phase::UpToDate(latest);
                    }
                    Check::Available(release) => {
                        if let Some(source) = source() {
                            self.updates.plan =
                                Some(Plan::new(&install, &release, &source, BIN_NAME));
                        }
                        self.updates.release = Some(Box::new(release));
                        self.updates.phase = Phase::Idle;
                    }
                }
            }
            Err(message) => {
                self.log(&format!("no update check: {message}"));
                self.updates.phase = if asked {
                    Phase::Failed(message)
                } else {
                    Phase::Idle
                };
            }
        }
        if self.settings.check_for_updates {
            self.schedule_update_check()
        } else {
            Task::none()
        }
    }

    /// The release the header offers: known, not skipped, not installed
    /// already.
    pub(super) fn offered_release(&self) -> Option<&Release> {
        let release = self.updates.release.as_deref()?;
        let skipped = self.session.skipped_version.as_deref() == Some(&release.version.to_string());
        let installed = matches!(self.updates.phase, Phase::Replaced(_));
        (!skipped && !installed).then_some(release)
    }

    pub(super) fn on_update_event(&mut self, id: window::Id, event: UpdateEvent) -> Task<Message> {
        match event {
            UpdateEvent::Open => self.open_update_dialog(id),
            UpdateEvent::Close => {
                self.close_update_dialog(id);
                Task::none()
            }
            UpdateEvent::Install => self.install_update(id),
            UpdateEvent::Skip => {
                if let Some(release) = &self.updates.release {
                    self.session.skipped_version = Some(release.version.to_string());
                }
                self.close_update_dialog(id);
                Task::none()
            }
            UpdateEvent::Restart => {
                if let Phase::Replaced(path) = &self.updates.phase {
                    self.updates.after_quit = Some(Command::new(path));
                    return self.request_quit();
                }
                Task::none()
            }
            UpdateEvent::OpenPage => {
                self.open_release_page();
                self.close_update_dialog(id);
                Task::none()
            }
        }
    }

    fn open_update_dialog(&mut self, id: window::Id) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        window.chrome.dismiss();
        window.update_dialog = true;
        let settled = matches!(self.updates.phase, Phase::Idle | Phase::UpToDate(_));
        let failed = matches!(self.updates.phase, Phase::Failed(_));
        if self.updates.release.is_none() && (settled || failed) {
            return self.check_for_updates(true);
        }
        Task::none()
    }

    /// Closes the update dialog of a window; returns whether it was open.
    pub(super) fn close_update_dialog(&mut self, id: window::Id) -> bool {
        let Some(window) = self.window_mut(id) else {
            return false;
        };
        let open = std::mem::take(&mut window.update_dialog);
        // An answer that was only for the dialog goes with it.
        if open && matches!(self.updates.phase, Phase::UpToDate(_) | Phase::Failed(_)) {
            self.updates.phase = Phase::Idle;
        }
        open
    }

    fn open_release_page(&mut self) {
        let url = match (&self.updates.plan, &self.updates.release, source()) {
            (Some(Plan::Page { url } | Plan::Packaged { url }), _, _) => url.clone(),
            (_, Some(release), Some(source)) => source.page_url(&release.version),
            _ => return,
        };
        if let Err(error) = update::spawn(&mut update::open_command(url.as_ref())) {
            self.updates.phase = Phase::Failed(error.to_string());
        }
    }

    fn install_update(&mut self, id: window::Id) -> Task<Message> {
        let Some(plan) = self.updates.plan.clone() else {
            return Task::none();
        };
        match plan {
            Plan::Page { .. } | Plan::Packaged { .. } => {
                self.open_release_page();
                self.close_update_dialog(id);
                Task::none()
            }
            Plan::Aur { package } => {
                self.updates.phase = run_aur_helper(&package);
                Task::none()
            }
            Plan::Installer { file, url } | Plan::DiskImage { file, url } => {
                let installer = matches!(self.updates.plan, Some(Plan::Installer { .. }));
                self.updates.phase = Phase::Downloading;
                on_thread(
                    "update-download",
                    move || {
                        let downloader = Downloader::find(user_agent())?;
                        let destination = std::env::temp_dir()
                            .join(format!("{BIN_NAME}-update"))
                            .join(&file.name);
                        update::download_checked(&downloader, &url, &file, &destination)?;
                        Ok(Prepared::AfterQuit(if installer {
                            update::installer_command(&destination)
                        } else {
                            update::open_command(destination.as_os_str())
                        }))
                    },
                    |result: Result<Prepared, UpdateError>| {
                        Message::Update(UpdateMessage::Prepared(
                            result.map_err(|error| error.to_string()),
                        ))
                    },
                )
            }
            Plan::AppImage {
                file,
                url,
                current,
                target,
            } => {
                self.updates.phase = Phase::Downloading;
                on_thread(
                    "update-download",
                    move || {
                        let downloader = Downloader::find(user_agent())?;
                        let staging = target.with_file_name(format!(".{}.new", file.name));
                        update::download_checked(&downloader, &url, &file, &staging)?;
                        update::put_appimage_in_place(&staging, &current, &target)?;
                        Ok(Prepared::Replaced(target))
                    },
                    |result: Result<Prepared, UpdateError>| {
                        Message::Update(UpdateMessage::Prepared(
                            result.map_err(|error| error.to_string()),
                        ))
                    },
                )
            }
        }
    }

    /// Starts what was prepared to run after quitting; called by `quit`
    /// once the session is written and the instance contact removed, so a
    /// new Strax starts as the only one.
    pub(super) fn run_after_quit(&mut self) {
        if let Some(mut command) = self.updates.after_quit.take()
            && let Err(error) = update::spawn(&mut command)
        {
            eprintln!("{BIN_NAME}: {error}");
        }
    }
}

/// Opens a terminal with the AUR helper rebuilding `package`. Without a
/// helper or a terminal the dialog shows the command to run by hand.
fn run_aur_helper(package: &str) -> Phase {
    let Some(helper) = AUR_HELPERS
        .iter()
        .find(|helper| program::find_program(helper).is_some())
    else {
        return Phase::Failed(trf(
            "No AUR helper (paru, yay, pikaur, trizen) was found. Update {} as you installed it.",
            &[&package],
        ));
    };
    let command = format!("{helper} -S {package}");
    let shell = update::aur_command(helper, package);
    let terminals = update::terminal_candidates(std::env::var_os("TERMINAL"));
    for terminal in terminals {
        let program = terminal.split_whitespace().next().unwrap_or_default();
        if program::find_program(program).is_none() && !std::path::Path::new(program).is_file() {
            continue;
        }
        let line = update::terminal_command(program, &shell);
        let mut started = Command::new(&line[0]);
        started.args(&line[1..]);
        if update::spawn(&mut started).is_ok() {
            return Phase::InTerminal {
                terminal: program.to_string(),
                command,
            };
        }
    }
    Phase::Failed(trf(
        "No terminal was found. Run `{}` in a terminal to update.",
        &[&command],
    ))
}
