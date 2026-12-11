//! Themes at run time: the theme the settings and the system's appearance
//! ask for, loaded with the theme files it extends; reloaded when one of
//! them changes or the appearance changes; problems shown with file and
//! line. Watching starts after the first frame.

use std::path::{Path, PathBuf};
use std::process::Child;
use std::sync::Arc;
use std::time::Duration;

use iced::advanced::graphics::text::font_system;
use iced::futures::channel::mpsc;
use iced::{Font, Task};
use notify::{RecursiveMode, Watcher};

use strax_app::appearance;
use strax_app::folders::Folders;
use strax_app::locale::{tr, trf};
use strax_core::{LoadedTheme, Settings, Theme, ThemeProblem};

use super::background::after;
use super::look::Look;
use super::workspace::{Prompt, Question};
use super::{App, Message};
use crate::fonts;
use crate::theme::EditorTheme;

/// Editors often save in several steps; wait before reading again.
const SETTLE: Duration = Duration::from_millis(150);

/// Light and dark come from the system's appearance.
pub(super) fn follows_system(settings: &Settings) -> bool {
    settings.theme_light.is_some() || settings.theme_dark.is_some()
}

/// What the application knows about its themes.
#[derive(Default)]
pub struct Themes {
    /// `Some(true)` while the system shows dark windows; `None` unknown.
    pub system_dark: Option<bool>,
    /// The theme files the shown theme was read from.
    files: Vec<PathBuf>,
    /// Problems already shown, so a reload does not show them again.
    reported: Vec<ThemeProblem>,
    watcher: Option<notify::RecommendedWatcher>,
    reload_pending: bool,
    /// `gdbus monitor` for the appearance on Linux.
    monitor: Option<Child>,
    /// The system fonts are read; before that only the bundled fonts exist.
    pub system_fonts: bool,
    /// The font family last reported as not installed.
    missing_font: Option<String>,
}

impl std::fmt::Debug for Themes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Themes")
            .field("system_dark", &self.system_dark)
            .field("files", &self.files)
            .field("watching", &self.watcher.is_some())
            .finish()
    }
}

/// The folder with the theme files.
pub fn themes_dir(folders: Option<&Folders>) -> Option<PathBuf> {
    folders.map(|folders| folders.config.join("themes"))
}

/// The theme the settings ask for at the given appearance, with the editor
/// look built from it.
pub fn load(
    settings: &Settings,
    themes_dir: Option<&Path>,
    system_dark: Option<bool>,
) -> LoadedTheme {
    Theme::load(settings.theme_for(system_dark), themes_dir)
}

/// The editor font: the family of the settings, else of the theme, once
/// the system fonts are read and it is among them; else the bundled one.
/// Until then (the first frame) the bundled font keeps the grid, instead of
/// a stand-in that the chosen font would replace a moment later.
pub fn editor_font(settings: &Settings, theme: &Theme, system_fonts: bool) -> Font {
    match chosen_family(settings, theme) {
        // Fonts are named by `&'static str` in iced; a family set by the
        // user lives as long as the program, so leaking it once per change
        // is the honest lifetime.
        Some(family) if system_fonts && is_installed(family) => {
            Font::with_name(Box::leak(family.to_owned().into_boxed_str()))
        }
        _ => Font::with_name(fonts::EDITOR_FAMILY),
    }
}

/// A family other than the bundled one, from the settings or the theme.
fn chosen_family<'a>(settings: &'a Settings, theme: &'a Theme) -> Option<&'a str> {
    settings
        .font_family
        .as_deref()
        .or(theme.font.editor_family.as_deref())
        .filter(|family| *family != fonts::EDITOR_FAMILY)
}

/// Whether iced's font system has a face of `family`. The name must match
/// exactly, as it must when the text is shaped.
fn is_installed(family: &str) -> bool {
    font_system().write().is_ok_and(|mut fonts| {
        fonts
            .raw()
            .db()
            .faces()
            .any(|face| face.families.iter().any(|(name, _)| name == family))
    })
}

/// The editor look of `theme` in `font` at `zoom` percent, with the font
/// size of the settings if they set one.
pub fn editor_theme(settings: &Settings, theme: Arc<Theme>, font: Font, zoom: u16) -> EditorTheme {
    let mut editor = EditorTheme::new(theme, font, zoom);
    if let Some(size) = settings.font_size {
        editor.font_size = size * f32::from(zoom) / 100.0;
    }
    editor
}

/// Whether tiny-skia draws, as chosen before the window opened (`main`
/// sets `ICED_BACKEND`). It gets no shadows: iced_tiny_skia 0.14.1 draws a
/// shadow without the clip of the redrawn region, so every partial redraw
/// darkens the card under it a little more. A GPU that fails and hands
/// over to tiny-skia is noticed after the first frame.
pub fn software_renderer() -> bool {
    std::env::var_os("ICED_BACKEND").is_some_and(|backend| backend == "tiny-skia")
}

/// `mine.toml: line 5: …`. All theme files lie in the themes folder, so
/// the file name says enough and the dialog stays readable.
fn problem_line(problem: &ThemeProblem) -> String {
    let file = problem.path.file_name().map_or_else(
        || problem.path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    );
    if problem.problem.line == 0 {
        format!("{file}: {}", problem.problem.message)
    } else {
        format!("{file}: {}", problem.problem)
    }
}

/// iced's own widgets (scroll bars, text inputs) in the theme's colours.
fn iced_theme(look: &Look) -> iced::Theme {
    iced::Theme::custom(
        "Strax",
        iced::theme::Palette {
            background: look.chrome,
            text: look.text,
            primary: look.accent,
            success: look.accent,
            warning: look.warning,
            danger: look.warning,
        },
    )
}

impl App {
    /// Shows `loaded`: editor and chrome take its colours; new problems are
    /// reported in a dialog.
    pub(super) fn show_theme(&mut self, loaded: LoadedTheme) {
        let font = editor_font(&self.settings, &loaded.theme, self.themes.system_fonts);
        if self.themes.system_fonts {
            self.report_missing_font(&loaded.theme);
        }
        self.theme = editor_theme(
            &self.settings,
            Arc::new(loaded.theme),
            font,
            self.theme.zoom,
        );
        self.look = self.chrome_look();
        self.iced_theme = iced_theme(&self.look);
        self.themes.files = loaded.files;
        if loaded.problems != self.themes.reported {
            self.themes.reported = loaded.problems.clone();
            self.report_theme_problems(&loaded.problems);
        }
    }

    /// Loads the theme again from the settings, the appearance and the
    /// files.
    pub(super) fn reload_theme(&mut self) {
        self.themes.reload_pending = false;
        let dir = themes_dir(self.folders.as_ref());
        let loaded = load(&self.settings, dir.as_deref(), self.themes.system_dark);
        self.show_theme(loaded);
    }

    /// The system's appearance changed (or is known for the first time).
    pub(super) fn on_appearance(&mut self, dark: Option<bool>) {
        if self.themes.system_dark == dark {
            return;
        }
        self.themes.system_dark = dark;
        if follows_system(&self.settings) {
            self.reload_theme();
        }
    }

    /// The system fonts are read: a chosen editor font can be shown now.
    pub(super) fn on_system_fonts(&mut self) {
        self.themes.system_fonts = true;
        if chosen_family(&self.settings, &self.theme.source).is_some() {
            self.reload_theme();
        }
    }

    /// A chosen editor font that is not installed, once per family.
    fn report_missing_font(&mut self, theme: &Theme) {
        let missing = chosen_family(&self.settings, theme)
            .filter(|family| !is_installed(family))
            .map(str::to_owned);
        if missing == self.themes.missing_font {
            return;
        }
        self.themes.missing_font.clone_from(&missing);
        if let Some(family) = missing {
            self.report(
                tr("Font not found"),
                trf(
                    "No font named “{}” is installed. Strax shows {} instead.",
                    &[&family, &fonts::EDITOR_FAMILY],
                ),
            );
        }
    }

    /// The problems of a theme as a dialog in the window in front.
    fn report_theme_problems(&mut self, problems: &[ThemeProblem]) {
        if problems.is_empty() {
            return;
        }
        let lines: Vec<String> = problems.iter().map(problem_line).collect();
        self.report(tr("The theme has problems"), lines.join("\n"));
    }

    /// A problem dialog in the window in front, unless it already asks
    /// something.
    pub(super) fn report(&mut self, title: &str, text: String) {
        let target = self
            .focused
            .or_else(|| self.windows.first().map(|(id, _)| *id));
        let Some(window) = target.and_then(|id| self.window_mut(id)) else {
            return;
        };
        let Some(tab) = window.tabs.active_id() else {
            return;
        };
        if window.prompt.is_some() {
            return;
        }
        window.prompt = Some(Prompt {
            tab,
            question: Question::Problem {
                title: title.to_owned(),
            },
            text,
        });
    }

    /// After the first frame: watch the theme files, and on Linux ask the
    /// desktop for its appearance when the settings follow it.
    pub(super) fn start_theme_watch(&mut self) -> Task<Message> {
        Task::batch([self.watch_themes(), self.watch_appearance()])
    }

    pub(super) fn stop_theme_watch(&mut self) {
        self.themes.watcher = None;
        if let Some(mut monitor) = self.themes.monitor.take() {
            let _ = monitor.kill();
            let _ = monitor.wait();
        }
    }

    fn watch_themes(&mut self) -> Task<Message> {
        if self.themes.watcher.is_some() || self.startup.bench {
            return Task::none();
        }
        let Some(dir) = themes_dir(self.folders.as_ref()).filter(|dir| dir.is_dir()) else {
            return Task::none();
        };
        let (sender, receiver) = mpsc::unbounded();
        let watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
            if let Ok(event) = event
                && !event.kind.is_access()
            {
                let _ = sender.unbounded_send(event.paths);
            }
        });
        let watched = watcher.and_then(|mut watcher| {
            watcher
                .watch(&dir, RecursiveMode::NonRecursive)
                .map(|()| watcher)
        });
        match watched {
            Ok(watcher) => {
                self.themes.watcher = Some(watcher);
                Task::run(receiver, Message::ThemeFilesChanged)
            }
            Err(_) => Task::none(),
        }
    }

    /// A file in the themes folder changed: reload when the theme shown
    /// was read from it, or when the theme fell back because a file was
    /// missing.
    pub(super) fn on_theme_files_changed(&mut self, paths: Vec<PathBuf>) -> Task<Message> {
        let ours = paths.iter().any(|path| {
            self.themes.files.contains(path)
                || path
                    .file_stem()
                    .is_some_and(|stem| stem == self.settings.theme_for(self.themes.system_dark))
        });
        if !ours || self.themes.reload_pending {
            return Task::none();
        }
        self.themes.reload_pending = true;
        after(SETTLE).map(|()| Message::ReloadTheme)
    }

    fn watch_appearance(&mut self) -> Task<Message> {
        if !cfg!(target_os = "linux")
            || !follows_system(&self.settings)
            || self.themes.monitor.is_some()
            || self.startup.bench
        {
            return Task::none();
        }
        let (sender, receiver) = mpsc::unbounded();
        let first = sender.clone();
        let asked = std::thread::Builder::new()
            .name("appearance".into())
            .spawn(move || {
                let _ = first.unbounded_send(appearance::read());
            });
        if asked.is_err() {
            return Task::none();
        }
        self.themes.monitor = appearance::watch(move |dark| sender.unbounded_send(dark).is_ok());
        Task::run(receiver, Message::Appearance)
    }

    /// Settings changed: the theme may be another one now.
    pub(super) fn after_settings_reload(&mut self) -> Task<Message> {
        self.reload_theme();
        self.start_theme_watch()
    }
}
