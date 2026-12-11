//! Strax: a lean text editor that starts in under 150 ms.

// A GUI program on Windows: otherwise Windows opens a console window beside
// the editor whenever it starts from the Start menu, by double-click or
// through "Open with". Output for a terminal goes through `console::attach`.
// Debug builds and tests keep their console for development.
#![cfg_attr(
    all(windows, not(debug_assertions), not(test)),
    windows_subsystem = "windows"
)]

mod app;
mod cell;
mod console;
mod divider;
mod editor;
mod extension_view;
mod first_fit;
mod focus_area;
mod fonts;
mod icon;
mod key_event;
mod logo_mark;
mod measure;
#[cfg(target_os = "macos")]
mod open_documents;
mod popover;
mod search_bar;
mod startup;
mod terminal_view;
mod theme;

use std::cell::Cell;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use strax_app::folders::Folders;
use strax_app::instance::{self, Handoff, Timeouts};
use strax_app::key_bindings::{self, KeyBindings};
use strax_app::loader::{LoadRequest, RemoteRequest};
use strax_app::locale::{self, set_interface_language, tr, trf};
use strax_app::restore::{self, WindowPlan};
use strax_app::settings_file::{self, SettingsRead};
use strax_app::{paths, recovery};
use strax_core::{RendererChoice, Session, Settings, Severity, SshPath, SshPathError, TabState};

use crate::app::{App, Boot, DiffStart, SystemOpens};
use crate::measure::Clock;
use crate::startup::{SELECTED_ADAPTER, Startup};

/// The program name; defined once in crates/strax-app/Cargo.toml (`[[bin]]`).
pub const BIN_NAME: &str = env!("CARGO_BIN_NAME");

const USAGE: &str = "\
Usage: {bin} [OPTIONS] [FILE...]
       {bin} [OPTIONS] --diff <LEFT> <RIGHT>

Opens each FILE in a tab, or an empty document without one. With --diff,
LEFT and RIGHT open side by side in a comparison. When {bin} is already
running, the files open there. A FILE ssh://[user@]host[:port]/path is
fetched with sftp, using your SSH keys or agent, and sent back on saving;
ssh://host/~/path is below the home folder.

Options:
      --diff <LEFT> <RIGHT>  Compare two files side by side
      --renderer <auto|gpu|software>
                             gpu: wgpu only; software: tiny-skia only;
                             auto: software on Linux, elsewhere wgpu
                             falling back to tiny-skia (default: the
                             renderer setting, else auto)
      --verbose              Print renderer, graphics backend, adapter and
                             start-up times to stderr
      --bench-startup <FILE> Open FILE in a new instance, print one JSON
                             line with start-up times to stdout and quit;
                             with --diff instead of FILE, quit once the
                             differences are shown
  -h, --help                 Show this help
  -V, --version              Show the version";

/// The wgpu backends per platform: DirectX 12 only on Windows (a Vulkan
/// instance costs several hundred milliseconds there), Metal on macOS, Vulkan
/// elsewhere. Without Vulkan, `auto` falls back to the software renderer.
///
/// "vulkan,gl" would add OpenGL as a fallback, but wgpu then creates both
/// instances on every start, even when Vulkan works: measured on Linux (RX 480,
/// RADV, 20 runs each) the window came after 131.8 instead of 66.5 ms (median)
/// and the process used 108.4 instead of 82.1 MB
/// (docs/spike/results-linux-gpu-log-100k*.md). OpenGL is still available with
/// `WGPU_BACKEND=gl`.
const WGPU_BACKENDS: &str = if cfg!(windows) {
    "dx12"
} else if cfg!(target_os = "macos") {
    "metal"
} else {
    "vulkan"
};

fn main() -> iced::Result {
    let clock = Clock::start();
    let t_main = Instant::now();
    let args = arguments();
    if args.verbose || args.bench {
        // Both write to the terminal while the editor runs.
        console::attach();
    }
    let folders = Folders::locate(&app_name());
    let read = read_settings(folders.as_ref());
    let diff = args.diff.as_ref().map(|files| {
        files.each_ref().map(|file| {
            resolve_file(file, folders.as_ref()).unwrap_or_else(|| paths::identity(file))
        })
    });
    let files: Vec<PathBuf> = match &diff {
        Some(sides) => sides.to_vec(),
        None => args
            .files
            .iter()
            .filter_map(|file| resolve_file(file, folders.as_ref()))
            .collect(),
    };
    let request = diff
        .as_ref()
        .map_or_else(|| files.clone(), instance::diff_request);
    let single_instance = read.settings.single_instance && !args.bench;
    // The Finder starts Strax without arguments and sends the files in an
    // Apple Event once the event loop runs. Such a start hands them over
    // then (`open_documents`), not empty-handed now.
    let files_follow = request.is_empty() && started_by_the_system();
    if single_instance
        && !files_follow
        && let Some(folders) = &folders
        && hand_over(&folders.instance_file(), &request, args.verbose)
    {
        return Ok(());
    }
    let launch_hand_over = (single_instance && files_follow)
        .then(|| folders.as_ref().map(Folders::instance_file))
        .flatten()
        .map(|file| hand_over_at_launch(file, args.verbose));

    // Before any thread starts (see `configure_renderer`).
    configure_renderer(args.renderer.or(match read.settings.renderer {
        RendererChoice::Auto => None,
        RendererChoice::Gpu => Some(Renderer::Gpu),
        RendererChoice::Software => Some(Renderer::Software),
    }));
    if args.verbose {
        AdapterLog::install();
    }
    let system_opens = listen_to_the_system(launch_hand_over);
    let startup = Startup {
        clock,
        t_main,
        t_window: None,
        t_loaded: None,
        fonts: None,
        documents: None,
        open: None,
        settings: read.took,
        session: None,
        renderer_requested: args.renderer.map_or("default", Renderer::name),
        bench: args.bench,
        verbose: args.verbose,
    };
    run(prepare(folders, read, files, diff, system_opens, startup))
}

/// Whether the system started Strax to open files it sends later, as the
/// Finder does on macOS: launchd (process 1) starts every app the Finder,
/// the Dock or `open` launch, whereas a shell is the parent of a start from
/// the terminal. Elsewhere files always come as arguments.
fn started_by_the_system() -> bool {
    #[cfg(target_os = "macos")]
    return std::os::unix::process::parent_id() == 1;
    #[cfg(not(target_os = "macos"))]
    return false;
}

/// Files the system asks the running Strax to open (macOS: from the Finder,
/// the Dock and "Open With"), if it has such a way.
#[cfg(target_os = "macos")]
fn listen_to_the_system(at_launch: Option<HandOverAtLaunch>) -> Option<SystemOpens> {
    Some(open_documents::listen(at_launch))
}

#[cfg(not(target_os = "macos"))]
fn listen_to_the_system(_at_launch: Option<HandOverAtLaunch>) -> Option<SystemOpens> {
    None
}

/// Gets the files a start by the system brings (macOS: the open-documents
/// event during the launch) before the application does. It hands them to
/// a running Strax and ends this process if that took them; when it
/// returns, the files open here.
type HandOverAtLaunch = Box<dyn FnOnce(&[PathBuf])>;

fn hand_over_at_launch(instance_file: PathBuf, verbose: bool) -> HandOverAtLaunch {
    Box::new(move |files| {
        if hand_over(&instance_file, files, verbose) {
            // Before any window: this start has nothing left to do.
            std::process::exit(0);
        }
    })
}

/// The command line, or the end of the process for help, version and
/// usage errors.
fn arguments() -> Args {
    match Args::parse(std::env::args_os().skip(1)) {
        Ok(args) => args,
        Err(Exit { message, code }) => {
            console::attach();
            if code == 0 {
                println!("{message}");
            } else {
                eprintln!("{message}");
            }
            std::process::exit(code);
        }
    }
}

/// The settings, or the defaults with a notice when there is no
/// configuration folder.
/// The language of the interface is set here, before the first text.
fn read_settings(folders: Option<&Folders>) -> SettingsRead {
    let Some(folders) = folders else {
        let settings = Settings::default();
        set_interface_language(locale::resolve(settings.interface_language));
        return SettingsRead {
            settings,
            keys: KeyBindings::default(),
            notice: Some(
                tr("No configuration folder found; all settings use their defaults").into(),
            ),
            took: Duration::ZERO,
        };
    };
    let read = settings_file::read(&folders.settings_file());
    set_interface_language(locale::resolve(read.settings.interface_language));
    read
}

/// Reads the last session, plans the windows and starts loading their
/// active tabs, both sides of `--diff` and the fonts in the background.
fn prepare(
    folders: Option<Folders>,
    read: SettingsRead,
    files: Vec<PathBuf>,
    diff: Option<[PathBuf; 2]>,
    system_opens: Option<SystemOpens>,
    mut startup: Startup,
) -> Boot {
    let last = read_session(folders.as_ref());
    startup.session = last.took;
    let restored = last
        .session
        .as_ref()
        .filter(|_| read.settings.restore_session);
    let plans = restore::plan(restored, &files);
    let mut requests = startup_requests(&plans, folders.as_ref());
    let diff = diff
        .and_then(|files| restore::diff_sides(&plans, &files))
        .map(|sides| DiffStart {
            sides,
            loads: restore::diff_loads(&plans, sides),
        });
    if let Some(diff) = &diff {
        // In the order `App::boot` expects them; `diff_loads` names planned
        // tabs only, so the indices hold.
        requests.extend(
            diff.loads
                .iter()
                .map(|&(window, tab)| load_request(&plans[window].tabs[tab], folders.as_ref())),
        );
    }
    // Not `Session::default()`: a new session has 100 % zoom.
    let mut session = match last.session {
        Some(session) => session,
        None => Session::new(),
    };
    for file in files {
        session.remember_file(file);
    }
    // Fonts and documents load on their own threads while the main thread
    // creates the windows and the renderer.
    let opened = startup::load_in_background(requests, read.settings.clone());
    key_bindings::install(read.keys);
    let notice = [read.notice, last.notice]
        .into_iter()
        .flatten()
        .reduce(|first, second| format!("{first} | {second}"));
    Boot {
        folders,
        settings: read.settings,
        notice,
        session,
        session_damaged: last.damaged,
        plans,
        diff,
        opened,
        system_opens,
        startup,
    }
}

fn run(boot: Boot) -> iced::Result {
    let boot = Cell::new(Some(boot));
    iced::daemon(
        move || {
            // iced 0.14 calls the boot function exactly once per run.
            App::boot(boot.take().expect("the application boots once"))
        },
        App::update,
        App::view,
    )
    .title(App::title)
    .style(App::style)
    .theme(App::iced_theme)
    .subscription(App::subscription)
    .run()
}

/// Hands the files to the running Strax named in the instance file.
/// Returns true when it took them.
fn hand_over(instance_file: &Path, files: &[PathBuf], verbose: bool) -> bool {
    match instance::hand_off(instance_file, files, Timeouts::default()) {
        Handoff::Delivered { opened } => {
            if verbose && !opened {
                eprintln!("{BIN_NAME}: the running instance did not report the tabs as shown");
            }
            true
        }
        Handoff::NoInstance(reason) => {
            if verbose {
                eprintln!("{BIN_NAME}: starting a new instance: {reason}");
            }
            false
        }
    }
}

/// The session file of the last run and how reading it went.
#[derive(Default)]
struct SessionRead {
    session: Option<Session>,
    took: Option<Duration>,
    /// A problem for the user.
    notice: Option<String>,
    /// The file exists but could not be read as a whole; recovery copies it
    /// may refer to must not be swept.
    damaged: bool,
}

/// Reads the session file. Its recent files count even when the windows
/// are not restored.
fn read_session(folders: Option<&Folders>) -> SessionRead {
    let Some(folders) = folders else {
        return SessionRead::default();
    };
    let start = Instant::now();
    let text = match std::fs::read_to_string(folders.session_file()) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return SessionRead {
                took: Some(start.elapsed()),
                ..SessionRead::default()
            };
        }
        Err(error) => {
            return SessionRead {
                took: Some(start.elapsed()),
                notice: Some(trf("The last session cannot be read ({})", &[&error])),
                damaged: true,
                ..SessionRead::default()
            };
        }
    };
    let (session, problems) = Session::parse(&text);
    SessionRead {
        session: Some(session),
        took: Some(start.elapsed()),
        notice: settings_file::notice("session.toml", &problems),
        damaged: problems
            .iter()
            .any(|problem| problem.severity == Severity::Error),
    }
}

/// A file from the command line as the path of its tab: a file on a server
/// (`ssh://…`) as its copy (GOAL.md, M22), any other as an identity.
/// `None`, with the reason on the terminal, for a server name Strax does
/// not accept.
fn resolve_file(file: &Path, folders: Option<&Folders>) -> Option<PathBuf> {
    let Some(text) = file.to_str() else {
        return Some(paths::identity(file));
    };
    match SshPath::parse(text) {
        Ok(remote) => match folders {
            Some(folders) => Some(folders.remote_folders().copy_of(&remote)),
            None => {
                eprintln!("{BIN_NAME}: {text}: files on a server need a data folder");
                None
            }
        },
        Err(SshPathError::NotSsh) => Some(paths::identity(file)),
        Err(error) => {
            eprintln!("{BIN_NAME}: {text}: {error}");
            None
        }
    }
}

/// The active tab of each window, loaded before the first frame.
fn startup_requests(plans: &[WindowPlan], folders: Option<&Folders>) -> Vec<LoadRequest> {
    plans
        .iter()
        .map(|plan| load_request(&plan.tabs[plan.active], folders))
        .collect()
}

fn load_request(tab: &TabState, folders: Option<&Folders>) -> LoadRequest {
    LoadRequest {
        path: tab.path.clone(),
        encoding: tab.encoding.clone(),
        backup: tab.backup.as_ref().and_then(|name| {
            folders.and_then(|folders| recovery::path_of(&folders.recovery_dir(), name))
        }),
        cursor: tab.cursor,
        read_only: tab.read_only,
        remote: folders.and_then(|folders| {
            let folders = folders.remote_folders();
            let file = folders.file_of(tab.path.as_ref()?)?;
            Some(RemoteRequest {
                folders,
                file,
                later: true,
            })
        }),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Renderer {
    Auto,
    Gpu,
    Software,
}

impl Renderer {
    fn name(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Gpu => "gpu",
            Self::Software => "software",
        }
    }
}

/// Command line.
#[derive(Debug, Default)]
struct Args {
    files: Vec<PathBuf>,
    /// `--diff LEFT RIGHT`.
    diff: Option<[PathBuf; 2]>,
    renderer: Option<Renderer>,
    verbose: bool,
    bench: bool,
}

/// Leave without starting: help, version or a usage error.
struct Exit {
    message: String,
    code: i32,
}

impl Args {
    fn parse(args: impl Iterator<Item = OsString>) -> Result<Self, Exit> {
        let usage_error = |message: String| Exit {
            message: format!("{message}\n\n{}", USAGE.replace("{bin}", BIN_NAME)),
            code: 2,
        };
        let mut parsed = Args::default();
        let mut only_files = false;
        let mut args = args.peekable();
        while let Some(arg) = args.next() {
            let option = if only_files { None } else { arg.to_str() };
            match option {
                Some("-h" | "--help") => {
                    return Err(Exit {
                        message: USAGE.replace("{bin}", BIN_NAME),
                        code: 0,
                    });
                }
                Some("-V" | "--version") => {
                    return Err(Exit {
                        message: format!("{BIN_NAME} {}", env!("CARGO_PKG_VERSION")),
                        code: 0,
                    });
                }
                Some("--") => only_files = true,
                // Older macOS versions, and newer ones in some cases, add a
                // process serial number when the Finder starts an app.
                Some(option) if cfg!(target_os = "macos") && option.starts_with("-psn_") => {}
                Some("--verbose") => parsed.verbose = true,
                Some("--renderer") => {
                    let value = args.next().and_then(|value| value.into_string().ok());
                    parsed.renderer = Some(match value.as_deref() {
                        Some("auto") => Renderer::Auto,
                        Some("gpu") => Renderer::Gpu,
                        Some("software") => Renderer::Software,
                        _ => {
                            return Err(usage_error(
                                "--renderer needs auto, gpu or software".into(),
                            ));
                        }
                    });
                }
                Some("--bench-startup") => {
                    parsed.bench = true;
                    // `--bench-startup --diff LEFT RIGHT` measures a comparison.
                    if args.peek().and_then(|next| next.to_str()) == Some("--diff") {
                        continue;
                    }
                    let Some(file) = args.next() else {
                        return Err(usage_error("--bench-startup needs a file".into()));
                    };
                    parsed.files.push(PathBuf::from(file));
                }
                Some("--diff") => {
                    let (Some(left), Some(right)) = (args.next(), args.next()) else {
                        return Err(usage_error("--diff needs two files".into()));
                    };
                    parsed.diff = Some([PathBuf::from(left), PathBuf::from(right)]);
                }
                Some(option) if option.starts_with('-') => {
                    return Err(usage_error(format!("unknown option '{option}'")));
                }
                _ => parsed.files.push(PathBuf::from(arg)),
            }
        }
        if parsed.diff.is_some() && !parsed.files.is_empty() {
            return Err(usage_error(
                "--diff compares two files and opens no others".into(),
            ));
        }
        if parsed.bench && parsed.files.len() > 1 {
            return Err(usage_error("--bench-startup opens exactly one file".into()));
        }
        Ok(parsed)
    }
}

/// Sets the environment variables iced and wgpu read when they create the
/// renderer (checked in the sources of iced 0.14 and wgpu 27).
fn configure_renderer(renderer: Option<Renderer>) {
    use std::env;
    let wgpu_backends = if cfg!(any(windows, target_os = "macos")) {
        // Fixed: never Vulkan or OpenGL on Windows, Metal on macOS.
        Some(WGPU_BACKENDS)
    } else {
        // Elsewhere an explicit choice is kept for experiments.
        env::var_os("WGPU_BACKEND")
            .is_none()
            .then_some(WGPU_BACKENDS)
    };
    // On Linux the software renderer is ready sooner and needs less memory
    // than Vulkan (docs/SPIKE-REPORT.md); elsewhere iced tries wgpu first and
    // falls back to tiny-skia.
    let auto_backend = (!cfg!(any(windows, target_os = "macos"))).then_some("tiny-skia");
    // SAFETY: this runs in `main` before any other thread is started (the
    // settings and the single-instance check run on the main thread), so
    // nothing can read the environment at the same time.
    unsafe {
        match (renderer, auto_backend) {
            (Some(Renderer::Gpu), _) => env::set_var("ICED_BACKEND", "wgpu"),
            (Some(Renderer::Software), _) => env::set_var("ICED_BACKEND", "tiny-skia"),
            (Some(Renderer::Auto), Some(backend)) => env::set_var("ICED_BACKEND", backend),
            (Some(Renderer::Auto), None) => env::remove_var("ICED_BACKEND"),
            // Without a choice an explicit ICED_BACKEND is kept.
            (None, Some(backend)) if env::var_os("ICED_BACKEND").is_none() => {
                env::set_var("ICED_BACKEND", backend);
            }
            (None, _) => {}
        }
        if let Some(backends) = wgpu_backends {
            env::set_var("WGPU_BACKEND", backends);
        }
        // A text editor does not need the discrete GPU of a laptop; waking it
        // up costs start-up time and battery.
        if env::var_os("WGPU_POWER_PREF").is_none() {
            env::set_var("WGPU_POWER_PREF", "low");
        }
    }
}

/// The wgpu adapter as iced_wgpu reports it at info level ("Selected: …").
/// Only installed with `--verbose`: at info level iced_wgpu also enumerates
/// every adapter, which would distort `--bench-startup`.
struct AdapterLog;

impl AdapterLog {
    fn install() {
        static LOGGER: AdapterLog = AdapterLog;
        if log::set_logger(&LOGGER).is_ok() {
            log::set_max_level(log::LevelFilter::Info);
        }
    }
}

impl log::Log for AdapterLog {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::Level::Warn
            || (metadata.level() <= log::Level::Info && metadata.target().starts_with("iced_wgpu"))
    }

    fn log(&self, record: &log::Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let message = record.args().to_string();
        if let Some(info) = message.strip_prefix("Selected: ") {
            // The adapter info in Debug format: `name: "…",` and `backend: …,`.
            let field = |key: &str, quoted: bool| {
                let start = info.find(key)? + key.len();
                let rest = &info[start..];
                let end = rest.find(if quoted { '"' } else { ',' })?;
                Some(rest[..end].trim().to_string())
            };
            if let (Some(name), Some(backend)) =
                (field("name: \"", true), field("backend: ", false))
            {
                let _ = SELECTED_ADAPTER.set((backend.to_lowercase(), name));
            }
        } else if record.level() <= log::Level::Warn {
            eprintln!("{BIN_NAME}: {}: {message}", record.target());
        }
    }

    fn flush(&self) {}
}

/// The program name with a capital first letter, for window titles and the
/// configuration folders.
pub fn app_name() -> String {
    let mut chars = BIN_NAME.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn a_process_serial_number_from_the_finder_is_no_file() {
        let arguments = ["-psn_0_1234567", "notes.txt"].map(OsString::from);
        let Ok(args) = Args::parse(arguments.into_iter()) else {
            panic!("-psn_ is refused");
        };
        assert_eq!(args.files, [PathBuf::from("notes.txt")]);
    }
}
