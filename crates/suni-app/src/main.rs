//! Suni: a lean text editor that starts in under 150 ms.

mod editor;
mod theme;

use std::cell::Cell;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::thread;

use iced::futures::channel::oneshot;
use iced::{Element, Font, Size, Task, Theme};

use suni_app::keymap::Action;
use suni_core::{Document, Loaded, SaveError};

use crate::editor::Editor;
use crate::theme::{EDITOR_FONT_CANDIDATES, EditorTheme};

/// The program name; defined once in crates/suni-app/Cargo.toml (`[[bin]]`).
const BIN_NAME: &str = env!("CARGO_BIN_NAME");

const USAGE: &str = "\
Usage: {bin} [FILE]

Opens FILE, or an empty document without one.

Options:
  -h, --help       Show this help
  -V, --version    Show the version";

fn main() -> iced::Result {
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

    // Fonts and file are loaded on their own threads while the main thread
    // creates the window and the renderer.
    let opened = open_in_background(args.file.clone());
    let boot = Cell::new(Some((args, opened)));

    iced::application(
        move || {
            let (args, opened) = boot.take().expect("the application boots once");
            App::boot(args, opened)
        },
        App::update,
        App::view,
    )
    .title(App::title)
    .style(App::style)
    .window_size(Size::new(1200.0, 800.0))
    .run()
}

/// Command line.
#[derive(Debug, Default)]
struct Args {
    file: Option<PathBuf>,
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
        for arg in args {
            match arg.to_str() {
                Some("-h" | "--help") if !only_files => {
                    return Err(Exit {
                        message: USAGE.replace("{bin}", BIN_NAME),
                        code: 0,
                    });
                }
                Some("-V" | "--version") if !only_files => {
                    return Err(Exit {
                        message: format!("{BIN_NAME} {}", env!("CARGO_PKG_VERSION")),
                        code: 0,
                    });
                }
                Some("--") if !only_files => only_files = true,
                Some(option) if option.starts_with('-') && !only_files => {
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

/// What the background threads deliver.
#[derive(Debug)]
struct Opened {
    content: Content,
    /// The editor font family found on the system.
    font_family: Option<&'static str>,
}

#[derive(Debug)]
enum Content {
    Loading,
    Ready(Document),
    /// The file could not be shown; the message says why.
    Unavailable(String),
}

fn open_in_background(file: Option<PathBuf>) -> oneshot::Receiver<Opened> {
    let (sender, receiver) = oneshot::channel();
    let fonts = thread::Builder::new()
        .name("fonts".into())
        .spawn(load_fonts)
        .expect("spawn font thread");
    thread::Builder::new()
        .name("open".into())
        .spawn(move || {
            let content = open(file.as_deref());
            let font_family = fonts.join().ok().flatten();
            // The receiver is gone only if the window was already closed.
            let _ = sender.send(Opened {
                content,
                font_family,
            });
        })
        .expect("spawn open thread");
    receiver
}

/// Builds the font database (it scans the system fonts) and picks the editor font.
fn load_fonts() -> Option<&'static str> {
    let mut font_system = iced::advanced::graphics::text::font_system().write().ok()?;
    let database = font_system.raw().db();
    EDITOR_FONT_CANDIDATES.iter().copied().find(|name| {
        database
            .faces()
            .any(|face| face.families.iter().any(|(family, _)| family == name))
    })
}

fn open(file: Option<&Path>) -> Content {
    let Some(path) = file else {
        return Content::Ready(Document::new());
    };
    match Document::open(path) {
        Ok(Loaded::Text(document)) => Content::Ready(document),
        Ok(Loaded::Binary { len }) => Content::Unavailable(format!(
            "{} looks like a binary file ({len} bytes) and was not opened.",
            path.display()
        )),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Content::Ready(Document::new_file(path))
        }
        Err(error) => Content::Unavailable(format!("{}: {error}", path.display())),
    }
}

struct App {
    /// File name for the title while the file is still loading.
    file_name: Option<String>,
    content: Content,
    theme: EditorTheme,
    /// A message for the user, e.g. why saving failed. Cleared by the next edit.
    notice: Option<String>,
}

#[derive(Debug)]
enum Message {
    Opened(Box<Opened>),
    Action(Action),
}

impl App {
    fn boot(args: Args, opened: oneshot::Receiver<Opened>) -> (Self, Task<Message>) {
        let app = Self {
            file_name: args.file.as_deref().map(file_name),
            content: Content::Loading,
            theme: EditorTheme::dark(Font::MONOSPACE),
            notice: None,
        };
        let task = Task::perform(opened, |opened| {
            Message::Opened(Box::new(opened.unwrap_or(Opened {
                content: Content::Unavailable("loading stopped unexpectedly".into()),
                font_family: None,
            })))
        });
        (app, task)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Opened(opened) => {
                if let Some(family) = opened.font_family {
                    self.theme.font = Font::with_name(family);
                }
                self.content = opened.content;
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
                }
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let (document, notice) = match &self.content {
            Content::Loading => (None, None),
            Content::Ready(document) => (Some(document), self.notice.as_deref()),
            Content::Unavailable(message) => (None, Some(message.as_str())),
        };
        Editor::new(document, notice, &self.theme, Message::Action).into()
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
