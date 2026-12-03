//! Strax: a lean text editor that starts in under 150 ms.

mod editor;
mod fonts;
mod measure;
mod theme;

use std::cell::Cell;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant};

use iced::futures::channel::oneshot;
use iced::{Element, Font, Size, Subscription, Task, Theme, window};

use strax_app::keymap::Action;
use strax_core::{Document, Loaded, SaveError};

use crate::editor::Editor;
use crate::fonts::StartupFonts;
use crate::measure::{Clock, FrameProbe, Json};
use crate::theme::EditorTheme;

/// The program name; defined once in crates/strax-app/Cargo.toml (`[[bin]]`).
const BIN_NAME: &str = env!("CARGO_BIN_NAME");

const USAGE: &str = "\
Usage: {bin} [OPTIONS] [FILE]

Opens FILE, or an empty document without one.

Options:
      --renderer <auto|gpu|software>
                             gpu: wgpu only; software: tiny-skia only;
                             auto: software on Linux, elsewhere wgpu
                             falling back to tiny-skia (default)
      --verbose              Print renderer, graphics backend, adapter and
                             start-up times to stderr
      --bench-startup <FILE> Open FILE, print one JSON line with start-up
                             times to stdout and quit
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
    let args = match Args::parse(std::env::args_os().skip(1)) {
        Ok(args) => args,
        Err(Exit { message, code }) => {
            if code == 0 {
                println!("{message}");
            } else {
                eprintln!("{message}");
            }
            std::process::exit(code);
        }
    };
    configure_renderer(args.renderer);
    if args.verbose {
        AdapterLog::install();
    }

    // Fonts and file are loaded on their own threads while the main thread
    // creates the window and the renderer.
    let opened = open_in_background(args.file.clone());
    let startup = Startup {
        clock,
        t_main,
        t_window: None,
        t_loaded: None,
        fonts: None,
        document: None,
        probe: FrameProbe::default(),
        renderer_requested: args.renderer.map_or("default", Renderer::name),
        bench: args.bench,
        verbose: args.verbose,
    };
    let boot = Cell::new(Some((args, opened, startup)));

    iced::application(
        move || {
            let (args, opened, startup) = boot.take().expect("the application boots once");
            App::boot(args, opened, startup)
        },
        App::update,
        App::view,
    )
    .title(App::title)
    .style(App::style)
    .subscription(App::subscription)
    .window_size(Size::new(1200.0, 800.0))
    .run()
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
    file: Option<PathBuf>,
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
                    let Some(file) = args.next() else {
                        return Err(usage_error("--bench-startup needs a file".into()));
                    };
                    parsed.bench = true;
                    if parsed.file.replace(PathBuf::from(file)).is_some() {
                        return Err(usage_error("only one file can be opened".into()));
                    }
                }
                Some(option) if option.starts_with('-') => {
                    return Err(usage_error(format!("unknown option '{option}'")));
                }
                _ if parsed.file.is_some() => {
                    return Err(usage_error("only one file can be opened".into()));
                }
                _ => parsed.file = Some(PathBuf::from(arg)),
            }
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
    // SAFETY: this runs at the start of `main`, before any other thread is
    // started, so nothing can read the environment at the same time.
    unsafe {
        match (renderer, auto_backend) {
            (Some(Renderer::Gpu), _) => env::set_var("ICED_BACKEND", "wgpu"),
            (Some(Renderer::Software), _) => env::set_var("ICED_BACKEND", "tiny-skia"),
            (Some(Renderer::Auto), Some(backend)) => env::set_var("ICED_BACKEND", backend),
            (Some(Renderer::Auto), None) => env::remove_var("ICED_BACKEND"),
            // Without --renderer an explicit ICED_BACKEND is kept.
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

static SELECTED_ADAPTER: OnceLock<(String, String)> = OnceLock::new();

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

/// Asks wgpu which adapter it picks with the same settings. Runs after the
/// measurement, so its cost does not count.
fn probe_wgpu_adapter() -> Option<(String, String)> {
    use iced::wgpu;
    let backends = wgpu::Backends::from_env().unwrap_or(wgpu::Backends::all());
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends,
        ..Default::default()
    });
    let adapter =
        iced::futures::executor::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference:
                wgpu::PowerPreference::from_env().unwrap_or(wgpu::PowerPreference::HighPerformance),
            compatible_surface: None,
            force_fallback_adapter: false,
        }))
        .ok()?;
    let info = adapter.get_info();
    Some((format!("{:?}", info.backend).to_lowercase(), info.name))
}

/// What the background threads deliver.
#[derive(Debug)]
struct Opened {
    content: Content,
    /// The fonts loaded before the first frame.
    fonts: StartupFonts,
    /// When the document was ready and how long loading it took.
    document: (Instant, Duration),
}

#[derive(Debug)]
enum Content {
    Loading,
    Ready(Box<Document>),
    /// The file could not be shown; the message says why.
    Unavailable(String),
}

fn open_in_background(file: Option<PathBuf>) -> oneshot::Receiver<Opened> {
    let (sender, receiver) = oneshot::channel();
    let fonts = thread::Builder::new()
        .name("fonts".into())
        .spawn(fonts::load_startup_fonts)
        .expect("spawn font thread");
    thread::Builder::new()
        .name("open".into())
        .spawn(move || {
            let start = Instant::now();
            let content = open(file.as_deref());
            let document = (Instant::now(), start.elapsed());
            let fonts = fonts.join().unwrap_or_else(|_| StartupFonts::none());
            // The receiver is gone only if the window was already closed.
            let _ = sender.send(Opened {
                content,
                fonts,
                document,
            });
        })
        .expect("spawn open thread");
    receiver
}

fn open(file: Option<&Path>) -> Content {
    let Some(path) = file else {
        return Content::Ready(Box::new(Document::new()));
    };
    match Document::open(path) {
        Ok(Loaded::Text(document)) => Content::Ready(Box::new(document)),
        Ok(Loaded::Binary { len }) => Content::Unavailable(format!(
            "{} looks like a binary file ({len} bytes) and was not opened.",
            path.display()
        )),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Content::Ready(Box::new(Document::new_file(path)))
        }
        Err(error) => Content::Unavailable(format!("{}: {error}", path.display())),
    }
}

/// Start-up milestones (docs/spike/GOAL-SPIKE.md, Z5). Reported only with
/// `--bench-startup` or `--verbose`.
struct Startup {
    clock: Clock,
    t_main: Instant,
    t_window: Option<Instant>,
    /// When the loaded document reached the user interface.
    t_loaded: Option<Instant>,
    fonts: Option<(Instant, Duration)>,
    document: Option<(Instant, Duration)>,
    probe: FrameProbe,
    renderer_requested: &'static str,
    bench: bool,
    verbose: bool,
}

impl Startup {
    fn measuring(&self) -> bool {
        self.bench || self.verbose
    }

    fn report(&self, content: &Content, interface_font: Option<&str>) -> String {
        let ms = |at: Option<Instant>| at.map(|at| self.clock.ms(at));
        let duration = |d: Option<Duration>| d.map(|d| d.as_secs_f64() * 1000.0);
        let renderer = self.probe.renderer.get().unwrap_or("none");
        let adapter = if renderer == "wgpu" {
            SELECTED_ADAPTER
                .get()
                .cloned()
                .map(|adapter| (adapter, "log"))
                .or_else(|| probe_wgpu_adapter().map(|adapter| (adapter, "probe")))
        } else {
            None
        };
        let ((backend, adapter_name), adapter_source) =
            adapter.unwrap_or(((String::new(), String::new()), ""));
        let (bytes, lines) = match content {
            Content::Ready(document) => (
                document
                    .path()
                    .and_then(|path| std::fs::metadata(path).ok())
                    .map(|meta| meta.len() as f64),
                Some(document.len_lines() as f64),
            ),
            _ => (None, None),
        };
        let first_frame = self.probe.presented.get();
        Json::default()
            .text("renderer", renderer)
            .text("renderer_requested", self.renderer_requested)
            .text("backend", &backend)
            .text("adapter", &adapter_name)
            .text("adapter_source", adapter_source)
            .text("t0", self.clock.source)
            .number("t_main_ms", ms(Some(self.t_main)))
            .number("t_window_ms", ms(self.t_window))
            .number("t_first_redraw_ms", ms(self.probe.first_redraw.get()))
            .number("t_fonts_ms", ms(self.fonts.map(|f| f.0)))
            .number("fonts_ms", duration(self.fonts.map(|f| f.1)))
            .number("t_document_ms", ms(self.document.map(|d| d.0)))
            .number("open_ms", duration(self.document.map(|d| d.1)))
            .number("t_loaded_ms", ms(self.t_loaded))
            .number("t_first_draw_ms", ms(self.probe.first_text_draw.get()))
            .number("t_first_frame_ms", ms(first_frame))
            .number("t_editable_ms", ms(first_frame))
            .number("rss_mb", measure::rss_mb())
            .number("file_bytes", bytes)
            .number("lines", lines)
            .text("font", fonts::EDITOR_FAMILY)
            .text(
                "interface_font",
                interface_font.unwrap_or(fonts::EDITOR_FAMILY),
            )
            .text("os", std::env::consts::OS)
            .text("version", env!("CARGO_PKG_VERSION"))
            .finish()
    }
}

struct App {
    /// File name for the title while the file is still loading.
    file_name: Option<String>,
    content: Content,
    theme: EditorTheme,
    /// The interface font found at a fixed path; `None` until loaded or when
    /// none was found (the editor font stands in then).
    interface_family: Option<&'static str>,
    /// A message for the user, e.g. why saving failed. Cleared by the next edit.
    notice: Option<String>,
    startup: Startup,
}

#[derive(Debug)]
enum Message {
    Opened(Box<Opened>),
    Action(Action),
    WindowOpened,
    FirstFramePresented,
    /// The system fonts were added after the first frame; the value is how
    /// long reading them took.
    SystemFontsLoaded(Duration),
}

impl App {
    fn boot(
        args: Args,
        opened: oneshot::Receiver<Opened>,
        startup: Startup,
    ) -> (Self, Task<Message>) {
        let app = Self {
            file_name: args.file.as_deref().map(file_name),
            content: Content::Loading,
            theme: EditorTheme::dark(Font::with_name(fonts::EDITOR_FAMILY)),
            interface_family: None,
            notice: None,
            startup,
        };
        let task = Task::perform(opened, |opened| {
            Message::Opened(Box::new(opened.unwrap_or_else(|_| Opened {
                content: Content::Unavailable("loading stopped unexpectedly".into()),
                fonts: StartupFonts::none(),
                document: (Instant::now(), Duration::ZERO),
            })))
        });
        (app, task)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Opened(opened) => {
                let opened = *opened;
                self.startup.t_loaded = Some(Instant::now());
                self.interface_family = opened.fonts.interface_family;
                self.startup.fonts = Some((opened.fonts.finished, opened.fonts.duration));
                self.startup.document = Some(opened.document);
                self.content = opened.content;
                if self.startup.bench
                    && let Content::Unavailable(reason) = &self.content
                {
                    eprintln!("{BIN_NAME}: cannot measure: {reason}");
                    std::process::exit(1);
                }
            }
            Message::WindowOpened => {
                self.startup.t_window.get_or_insert_with(Instant::now);
            }
            Message::FirstFramePresented => {
                if self.startup.measuring() {
                    let report = self.startup.report(&self.content, self.interface_family);
                    if self.startup.bench {
                        println!("{report}");
                        return iced::exit();
                    }
                    eprintln!("{BIN_NAME}: {report}");
                }
                // Fallback fonts for characters the bundled fonts lack; read
                // only now, so they never delay the first frame.
                return Task::perform(fonts::load_system_fonts_in_background(), |duration| {
                    Message::SystemFontsLoaded(duration.unwrap_or_default())
                });
            }
            Message::SystemFontsLoaded(duration) => {
                if self.startup.verbose {
                    eprintln!(
                        "{BIN_NAME}: system fonts read in {:.1} ms",
                        duration.as_secs_f64() * 1000.0
                    );
                }
            }
            Message::Action(action) => {
                let Content::Ready(document) = &mut self.content else {
                    return Task::none();
                };
                match action {
                    Action::Edit(command) => {
                        if document.apply(command) {
                            self.notice = None;
                        }
                    }
                    Action::Save => {
                        self.notice = match document.save() {
                            Ok(()) => None,
                            Err(SaveError::NoPath) => Some(
                                "Not saved: the spike has no Save As dialog; start with a file name."
                                    .into(),
                            ),
                            Err(error) => Some(format!("Not saved: {error}")),
                        };
                    }
                    // Tabs, windows and dialogs need the multi-window
                    // application; a single document ignores them.
                    _ => {}
                }
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let (document, notice) = match &self.content {
            Content::Loading => (None, None),
            Content::Ready(document) => (Some(&**document), self.notice.as_deref()),
            Content::Unavailable(message) => (None, Some(message.as_str())),
        };
        // The probe also tells when to read the system fonts.
        Editor::new(document, notice, &self.theme, Message::Action)
            .probe(&self.startup.probe, || Message::FirstFramePresented)
            .into()
    }

    fn subscription(&self) -> Subscription<Message> {
        if self.startup.measuring() && self.startup.t_window.is_none() {
            window::open_events().map(|_| Message::WindowOpened)
        } else {
            Subscription::none()
        }
    }

    fn title(&self) -> String {
        let app = app_name();
        match &self.content {
            Content::Ready(document) => {
                let name = document
                    .path()
                    .map(file_name)
                    .unwrap_or_else(|| "Untitled".into());
                let dirty = if document.is_dirty() { " ●" } else { "" };
                format!("{name}{dirty} – {app}")
            }
            _ => match &self.file_name {
                Some(name) => format!("{name} – {app}"),
                None => app,
            },
        }
    }

    fn style(&self, _theme: &Theme) -> iced::theme::Style {
        iced::theme::Style {
            background_color: self.theme.background,
            text_color: self.theme.foreground,
        }
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

/// The program name with a capital first letter, for the window title.
fn app_name() -> String {
    let mut chars = BIN_NAME.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}
