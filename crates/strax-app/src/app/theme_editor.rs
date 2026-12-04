//! The theme editor of the settings dialog (docs/DESIGN.md, "Themes
//! bearbeiten"): one colour group at a time, a hex field and swatches per
//! colour, a small preview and contrast warnings. Every change is written
//! at once into a theme file that names only what differs from its base,
//! and the theme is loaded again from that file, so the window shows what
//! the file says. A copy of a bundled theme gets its file with the first
//! change. Built only while the page is open.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use iced::font::{Style as FontStyle, Weight};
use iced::widget::text::Span;
use iced::widget::{
    Column, Row, Space, button, column, container, rich_text, row, scrollable, span, text,
    text_input,
};
use iced::{Alignment, Border, Element, Font, Length, Task, window};
use rfd::AsyncFileDialog;

use strax_app::icons::Icon;

use strax_core::{
    ColorKey, ContrastIssue, Theme, ThemeFile, new_theme_file, set_theme_color, set_theme_name,
    theme_file_stem, write_file_atomically,
};

use super::look::{self, Look};
use super::ribbon_view::muted;
use super::settings_dialog::{SettingsEvent, builtin_label, is_builtin, quoted};
use super::themes::themes_dir;
use super::{App, Message, WindowEvent};
use crate::icon::icon;
use crate::theme::color;

const ROW_SWATCH: f32 = 28.0;
const SMALL_SWATCH: f32 = 22.0;
const HEX_WIDTH: f32 = 104.0;
const NAME_WIDTH: f32 = 190.0;
const SWATCH_LABEL_WIDTH: f32 = 128.0;
const PREVIEW_TEXT: f32 = 13.5;
const PREVIEW_LINE: f32 = 21.0;
const PREVIEW_NUMBER_WIDTH: f32 = 22.0;
/// Warnings shown under one colour before "and n more".
const MAX_WARNINGS: usize = 3;
/// Other colours of the theme offered as swatches.
const THEME_SWATCHES: usize = 12;

/// The groups of colours, one shown at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Group {
    Window,
    #[default]
    Editor,
    Syntax,
    Compare,
}

impl Group {
    const ALL: [Group; 4] = [Group::Window, Group::Editor, Group::Syntax, Group::Compare];

    fn name(self) -> &'static str {
        match self {
            Group::Window => "Window",
            Group::Editor => "Editor",
            Group::Syntax => "Syntax",
            Group::Compare => "Compare",
        }
    }

    /// The table of the theme file the group shows.
    fn table(self) -> &'static str {
        match self {
            Group::Window => "ui",
            Group::Editor => "editor",
            Group::Syntax => "syntax",
            Group::Compare => "diff",
        }
    }

    fn keys(self) -> impl Iterator<Item = ColorKey> {
        ColorKey::ALL
            .into_iter()
            .filter(move |key| key.table == self.table())
    }
}

/// The open editor page of a theme.
#[derive(Debug)]
pub struct ThemeEditor {
    /// The theme file's name without `.toml`; `None` for a copy of a
    /// bundled theme until the first change writes it.
    file: Option<String>,
    /// The text of the file as last read or written.
    text: String,
    /// The colours the file sets itself.
    own: BTreeMap<ColorKey, strax_core::Color>,
    /// The theme it extends, and its name in the dialog.
    base: String,
    base_label: String,
    /// The name field.
    name: String,
    group: Group,
    /// What is typed into a hex field, kept while it is typed.
    typed: HashMap<ColorKey, String>,
    /// The colour whose swatches are open.
    swatches: Option<ColorKey>,
    /// The base meets the goals of a high-contrast theme, so the theme is
    /// held to them.
    high: bool,
    /// Why the file cannot be changed here; the page then only shows it.
    read_only: Option<String>,
    confirm_delete: bool,
}

/// What the editor page reports.
#[derive(Debug, Clone)]
pub enum ThemeEditorEvent {
    /// "Customize …" or "Edit …" beside the heading "Theme".
    Open,
    Back,
    Group(Group),
    Name(String),
    /// Text typed into the hex field of a colour.
    Hex(ColorKey, String),
    /// A swatch or "Fix" chose a colour.
    Pick(ColorKey, strax_core::Color),
    /// The colour of the base applies again.
    Reset(ColorKey),
    /// Opens or closes the swatches of a colour.
    Swatches(ColorKey),
    OpenFile,
    Export,
    Exported(Option<PathBuf>),
    Delete,
    ConfirmDelete(bool),
    /// "Add theme file …" under "Your themes".
    AddFile,
    FilePicked(Option<PathBuf>),
}

impl ThemeEditor {
    /// The page for the theme `name`: a copy for a bundled theme, the file
    /// itself for one of the themes folder.
    fn open(name: &str, dir: Option<&Path>) -> Self {
        let mut page = Self {
            file: None,
            text: String::new(),
            own: BTreeMap::new(),
            base: name.to_string(),
            base_label: theme_label(name, dir),
            name: String::new(),
            group: Group::default(),
            typed: HashMap::new(),
            swatches: None,
            high: false,
            read_only: None,
            confirm_delete: false,
        };
        if is_builtin(name) {
            page.name = format!("My {}", page.base_label);
        } else {
            page.file = Some(name.to_string());
            page.name = name.to_string();
            let read = dir
                .and_then(|dir| fs::read_to_string(dir.join(format!("{name}.toml"))).ok())
                .ok_or_else(|| format!("{name}.toml cannot be read."))
                .and_then(|text| match ThemeFile::read(&text) {
                    Ok(file) => Ok((text, file)),
                    Err(problem) => Err(format!("{name}.toml: {problem}")),
                });
            match read {
                Ok((text, file)) => {
                    page.text = text;
                    page.own = file.colors;
                    page.base_label = theme_label(&file.extends, dir);
                    page.base = file.extends;
                    if let Some(own_name) = file.name {
                        page.name = own_name;
                    }
                }
                Err(reason) => page.read_only = Some(reason),
            }
        }
        page.high = Theme::load(&page.base, dir).theme.meets_high_contrast();
        page
    }

    /// The rules the theme misses where one of the file's own colours
    /// takes part; what the base brings is not the user's doing.
    fn issues(&self, theme: &Theme) -> Vec<ContrastIssue> {
        theme
            .contrast_issues(self.high)
            .into_iter()
            .filter(|issue| {
                self.own.contains_key(&issue.rule.foreground)
                    || self.own.contains_key(&issue.rule.background)
            })
            .collect()
    }

    /// Whether a colour of the file has a warning.
    fn warned(&self, key: ColorKey, issues: &[ContrastIssue]) -> bool {
        self.own.contains_key(&key) && issues.iter().any(|issue| issue.rule.involves(key))
    }

    fn editable(&self) -> bool {
        self.read_only.is_none()
    }

    /// The name for a new file: the name field, else "My <base>".
    fn new_name(&self) -> String {
        match self.name.trim() {
            "" => format!("My {}", self.base_label),
            name => name.to_string(),
        }
    }
}

/// The name of a theme in the dialog.
fn theme_label(name: &str, dir: Option<&Path>) -> String {
    if Theme::BUILTIN.contains(&name) {
        return builtin_label(name).to_string();
    }
    if let Some(ported) = Theme::PORTED.iter().find(|ported| ported.name == name) {
        return ported.label.to_string();
    }
    dir.and_then(|dir| fs::read_to_string(dir.join(format!("{name}.toml"))).ok())
        .and_then(|text| ThemeFile::read(&text).ok())
        .and_then(|file| file.name)
        .unwrap_or_else(|| name.to_string())
}

/// A colour typed as `#RRGGBB`, `#RRGGBBAA` or without `#`.
fn parse_hex(typed: &str) -> Option<strax_core::Color> {
    let typed = typed.trim();
    let hex = typed.strip_prefix('#').unwrap_or(typed);
    strax_core::Color::parse(&format!("#{hex}"))
}

/// The colour in three steps towards black, itself, and three steps
/// towards white; the alpha stays.
fn tones(value: strax_core::Color) -> [strax_core::Color; 7] {
    let black = strax_core::Color::rgb(0x000000);
    let white = strax_core::Color::rgb(0xFFFFFF);
    [
        value.mix(black, 0.3),
        value.mix(black, 0.2),
        value.mix(black, 0.1),
        value,
        value.mix(white, 0.1),
        value.mix(white, 0.2),
        value.mix(white, 0.3),
    ]
    .map(|tone| strax_core::Color { a: value.a, ..tone })
}

/// Other colours of the theme to choose from: text and accents first.
fn theme_colors(theme: &Theme, except: strax_core::Color) -> Vec<strax_core::Color> {
    let preferred = [
        "editor.foreground",
        "ui.accent",
        "syntax.keyword",
        "syntax.string",
        "syntax.function",
        "syntax.type",
        "syntax.number",
        "syntax.tag",
        "syntax.comment",
        "editor.background",
        "ui.chrome",
        "ui.text_muted",
        "editor.selection",
        "editor.current_line",
    ];
    let mut colors: Vec<strax_core::Color> = Vec::new();
    let keys = preferred
        .iter()
        .filter_map(|path| ColorKey::named(path))
        .chain(ColorKey::ALL);
    for key in keys {
        let found = theme.color(key);
        if found != except && !colors.contains(&found) {
            colors.push(found);
        }
        if colors.len() == THEME_SWATCHES {
            break;
        }
    }
    colors
}

/// Copies the theme file `source` into `dir` under a free name, after
/// reading it as a theme. A file already in `dir` is used as it is. Returns
/// the name of the theme.
fn copy_theme_file(source: &Path, dir: &Path) -> Result<String, String> {
    let shown = source.file_name().map_or_else(
        || source.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    );
    let text =
        fs::read_to_string(source).map_err(|error| format!("{shown} cannot be read: {error}"))?;
    ThemeFile::read(&text).map_err(|problem| format!("{shown} is not a theme file: {problem}"))?;
    let wanted = source.file_stem().map_or_else(
        || "theme".into(),
        |stem| stem.to_string_lossy().into_owned(),
    );
    if source.parent() == Some(dir) {
        return Ok(wanted);
    }
    let stem = theme_file_stem(&wanted, &|stem| dir.join(format!("{stem}.toml")).exists());
    fs::create_dir_all(dir)
        .and_then(|()| write_file_atomically(&dir.join(format!("{stem}.toml")), text.as_bytes()))
        .map_err(|error| format!("{stem}.toml cannot be written: {error}"))?;
    Ok(stem)
}

fn event(event: ThemeEditorEvent) -> WindowEvent {
    WindowEvent::Settings(SettingsEvent::Theme(event))
}

fn message(id: window::Id, event: ThemeEditorEvent) -> Message {
    Message::Window(id, WindowEvent::Settings(SettingsEvent::Theme(event)))
}

impl App {
    pub(super) fn on_theme_editor_event(
        &mut self,
        id: window::Id,
        event: ThemeEditorEvent,
    ) -> Task<Message> {
        match event {
            ThemeEditorEvent::Open => {
                self.open_theme_editor(id);
                Task::none()
            }
            ThemeEditorEvent::Back => {
                self.leave_theme_editor(id);
                Task::none()
            }
            ThemeEditorEvent::Group(group) => {
                self.edit_page(id, |page| page.group = group);
                Task::none()
            }
            ThemeEditorEvent::Name(name) => self.rename_theme(id, name),
            ThemeEditorEvent::Hex(key, typed) => {
                let color = parse_hex(&typed);
                self.edit_page(id, |page| {
                    page.typed.insert(key, typed);
                });
                match color {
                    Some(color) => self.change_color(id, key, Some(color)),
                    None => Task::none(),
                }
            }
            ThemeEditorEvent::Pick(key, color) => {
                self.edit_page(id, |page| {
                    page.typed.remove(&key);
                });
                self.change_color(id, key, Some(color))
            }
            ThemeEditorEvent::Reset(key) => {
                self.edit_page(id, |page| {
                    page.typed.remove(&key);
                });
                self.change_color(id, key, None)
            }
            ThemeEditorEvent::Swatches(key) => {
                self.edit_page(id, |page| {
                    page.swatches = (page.swatches != Some(key)).then_some(key);
                });
                Task::none()
            }
            ThemeEditorEvent::OpenFile => self.open_theme_file(id),
            ThemeEditorEvent::Export => self.export_theme(id),
            ThemeEditorEvent::Exported(path) => {
                self.on_exported(id, path);
                Task::none()
            }
            ThemeEditorEvent::Delete => {
                self.edit_page(id, |page| page.confirm_delete = true);
                Task::none()
            }
            ThemeEditorEvent::ConfirmDelete(true) => self.delete_theme(id),
            ThemeEditorEvent::ConfirmDelete(false) => {
                self.edit_page(id, |page| page.confirm_delete = false);
                Task::none()
            }
            ThemeEditorEvent::AddFile => pick_theme_file(id),
            ThemeEditorEvent::FilePicked(path) => self.add_theme_file(id, path),
        }
    }

    /// Esc on the editor page goes back to Appearance; returns whether the
    /// page was open.
    pub(super) fn leave_theme_editor(&mut self, id: window::Id) -> bool {
        let dir = themes_dir(self.folders.as_ref());
        let Some(dialog) = self
            .window_mut(id)
            .and_then(|window| window.settings.as_mut())
        else {
            return false;
        };
        if dialog.theme_editor.take().is_none() {
            return false;
        }
        // Names and colours of the theme files may have changed.
        dialog.reload_themes(dir.as_deref());
        dialog.message = None;
        true
    }

    fn open_theme_editor(&mut self, id: window::Id) {
        let dir = themes_dir(self.folders.as_ref());
        let name = self.settings.theme_for(self.themes.system_dark).to_string();
        let page = ThemeEditor::open(&name, dir.as_deref());
        if let Some(dialog) = self
            .window_mut(id)
            .and_then(|window| window.settings.as_mut())
        {
            dialog.message = None;
            dialog.theme_editor = Some(page);
        }
    }

    fn edit_page(&mut self, id: window::Id, change: impl FnOnce(&mut ThemeEditor)) {
        if let Some(page) = self.theme_page(id) {
            change(page);
        }
    }

    fn theme_page(&mut self, id: window::Id) -> Option<&mut ThemeEditor> {
        self.window_mut(id)
            .and_then(|window| window.settings.as_mut())
            .and_then(|dialog| dialog.theme_editor.as_mut())
    }

    /// A message in the footer of the dialog; `None` clears it.
    fn say(&mut self, id: window::Id, text: Option<String>) {
        if let Some(dialog) = self
            .window_mut(id)
            .and_then(|window| window.settings.as_mut())
        {
            dialog.message = text;
        }
    }

    /// The theme as the only one, as a click on its card chooses it.
    fn choose_theme(&mut self, name: &str) -> Task<Message> {
        let value = quoted(name);
        self.set_settings(&[
            ("theme", Some(&value)),
            ("theme_light", None),
            ("theme_dark", None),
        ])
    }

    /// Writes one colour into the theme file (made now for a copy) and
    /// shows the theme as the file gives it.
    fn change_color(
        &mut self,
        id: window::Id,
        key: ColorKey,
        color: Option<strax_core::Color>,
    ) -> Task<Message> {
        let Some(dir) = themes_dir(self.folders.as_ref()) else {
            self.say(
                id,
                Some("No configuration folder found for theme files".into()),
            );
            return Task::none();
        };
        let Some(page) = self.theme_page(id).filter(|page| page.editable()) else {
            return Task::none();
        };
        let (stem, text) = match &page.file {
            Some(stem) => (stem.clone(), page.text.clone()),
            None => {
                let name = page.new_name();
                let taken = |stem: &str| dir.join(format!("{stem}.toml")).exists();
                (
                    theme_file_stem(&name, &taken),
                    new_theme_file(&name, &page.base),
                )
            }
        };
        let created = page.file.is_none();
        let changed = match set_theme_color(&text, key, color) {
            Ok(changed) => changed,
            Err(error) => {
                self.say(id, Some(format!("{stem}.toml: {error}")));
                return Task::none();
            }
        };
        let path = dir.join(format!("{stem}.toml"));
        let written = fs::create_dir_all(&dir)
            .and_then(|()| write_file_atomically(&path, changed.as_bytes()));
        if let Err(error) = written {
            self.say(
                id,
                Some(format!("{} cannot be written: {error}", path.display())),
            );
            return Task::none();
        }
        if let Some(page) = self.theme_page(id) {
            page.own = ThemeFile::read(&changed)
                .map(|file| file.colors)
                .unwrap_or_default();
            page.text = changed;
            page.file = Some(stem.clone());
        }
        self.say(id, None);
        if created {
            let chosen = self.choose_theme(&stem);
            if let Some(dialog) = self
                .window_mut(id)
                .and_then(|window| window.settings.as_mut())
            {
                dialog.reload_themes(Some(&dir));
            }
            chosen
        } else {
            self.reload_theme();
            Task::none()
        }
    }

    /// The name field: kept for a copy until its file is made, else written
    /// as `name` at once.
    fn rename_theme(&mut self, id: window::Id, name: String) -> Task<Message> {
        let dir = themes_dir(self.folders.as_ref());
        let Some(page) = self.theme_page(id).filter(|page| page.editable()) else {
            return Task::none();
        };
        page.name = name;
        let (Some(stem), Some(dir)) = (page.file.clone(), dir) else {
            return Task::none();
        };
        let trimmed = page.name.trim();
        let changed = set_theme_name(&page.text, Some(trimmed).filter(|name| !name.is_empty()));
        let path = dir.join(format!("{stem}.toml"));
        match write_file_atomically(&path, changed.as_bytes()) {
            Ok(()) => {
                page.text = changed;
                self.say(id, None);
            }
            Err(error) => {
                self.say(
                    id,
                    Some(format!("{} cannot be written: {error}", path.display())),
                );
            }
        }
        Task::none()
    }

    /// "Open file": the theme file as a tab; the dialog closes.
    fn open_theme_file(&mut self, id: window::Id) -> Task<Message> {
        let dir = themes_dir(self.folders.as_ref());
        let file = self.theme_page(id).and_then(|page| page.file.clone());
        let (Some(dir), Some(stem)) = (dir, file) else {
            return Task::none();
        };
        self.close_settings_dialog(id);
        self.open_files(id, vec![dir.join(format!("{stem}.toml"))])
    }

    fn export_theme(&mut self, id: window::Id) -> Task<Message> {
        let Some(stem) = self.theme_page(id).and_then(|page| page.file.clone()) else {
            return Task::none();
        };
        let dialog = AsyncFileDialog::new()
            .set_title("Export theme")
            .set_file_name(format!("{stem}.toml"));
        window::run(id, move |handle| dialog.set_parent(handle).save_file()).then(move |chosen| {
            Task::perform(chosen, move |file| {
                message(
                    id,
                    ThemeEditorEvent::Exported(file.map(|file| file.path().to_path_buf())),
                )
            })
        })
    }

    fn on_exported(&mut self, id: window::Id, path: Option<PathBuf>) {
        let Some(path) = path else {
            return;
        };
        let Some(text) = self.theme_page(id).map(|page| page.text.clone()) else {
            return;
        };
        let said = match write_file_atomically(&path, text.as_bytes()) {
            Ok(()) => format!("Exported to {}", path.display()),
            Err(error) => format!("{} cannot be written: {error}", path.display()),
        };
        self.say(id, Some(said));
    }

    /// Deletes the theme file; its base applies again.
    fn delete_theme(&mut self, id: window::Id) -> Task<Message> {
        let Some(dir) = themes_dir(self.folders.as_ref()) else {
            return Task::none();
        };
        let Some((stem, base)) = self
            .theme_page(id)
            .and_then(|page| Some((page.file.clone()?, page.base.clone())))
        else {
            return Task::none();
        };
        let path = dir.join(format!("{stem}.toml"));
        if let Err(error) = fs::remove_file(&path) {
            self.say(
                id,
                Some(format!("{} cannot be deleted: {error}", path.display())),
            );
            return Task::none();
        }
        let chosen = self.choose_theme(&base);
        self.leave_theme_editor(id);
        self.say(id, Some(format!("Deleted {stem}.toml")));
        chosen
    }

    fn add_theme_file(&mut self, id: window::Id, path: Option<PathBuf>) -> Task<Message> {
        let Some(path) = path else {
            return Task::none();
        };
        let Some(dir) = themes_dir(self.folders.as_ref()) else {
            self.say(
                id,
                Some("No configuration folder found for theme files".into()),
            );
            return Task::none();
        };
        match copy_theme_file(&path, &dir) {
            Ok(stem) => {
                let chosen = self.choose_theme(&stem);
                if let Some(dialog) = self
                    .window_mut(id)
                    .and_then(|window| window.settings.as_mut())
                {
                    dialog.reload_themes(Some(&dir));
                    dialog.message = Some(format!("Added {stem}.toml"));
                }
                chosen
            }
            Err(problem) => {
                self.say(id, Some(problem));
                Task::none()
            }
        }
    }

    /// The editor page in place of Appearance.
    pub(super) fn theme_editor_page<'a>(
        &'a self,
        page: &'a ThemeEditor,
        look: Look,
    ) -> Element<'a, WindowEvent> {
        let theme: &Theme = &self.theme.source;
        let issues = page.issues(theme);
        let mut content = Column::new()
            .spacing(12)
            .height(Length::Fill)
            .push(page_header(page, look))
            .push(muted(where_line(page), look));
        if let Some(reason) = &page.read_only {
            content = content.push(warning(reason.clone(), look));
        }
        content = content.push(groups(page, &issues, look));
        match page.group {
            Group::Editor | Group::Syntax => {
                content = content.push(code_preview(theme, self.theme.font, look));
            }
            Group::Compare => content = content.push(compare_preview(theme, self.theme.font, look)),
            Group::Window => {}
        }
        let mut rows = Column::with_children(
            page.group
                .keys()
                .map(|key| color_row(page, theme, key, &issues, look)),
        )
        .spacing(12);
        if page.file.is_some() && page.editable() {
            rows = rows
                .push(Space::new().height(4))
                .push(delete_row(page, look));
        }
        content
            .push(
                scrollable(container(rows).padding(iced::Padding::default().right(14)))
                    .direction(scrollable::Direction::Vertical(
                        scrollable::Scrollbar::new().width(4).scroller_width(4),
                    ))
                    .height(Length::Fill),
            )
            .into()
    }
}

fn pick_theme_file(id: window::Id) -> Task<Message> {
    let dialog = AsyncFileDialog::new()
        .set_title("Add theme file")
        .add_filter("Theme", &["toml"]);
    window::run(id, move |handle| dialog.set_parent(handle).pick_file()).then(move |chosen| {
        Task::perform(chosen, move |file| {
            message(
                id,
                ThemeEditorEvent::FilePicked(file.map(|file| file.path().to_path_buf())),
            )
        })
    })
}

/// "Customize Nord …" for a bundled theme, "Edit Paper …" for a file.
pub(super) fn customize_button<'a>(
    label: &str,
    bundled: bool,
    look: Look,
) -> Element<'a, WindowEvent> {
    let verb = if bundled { "Customize" } else { "Edit" };
    button(
        text(format!("{verb} {label} …"))
            .font(look.font)
            .size(look::TEXT_STATUS),
    )
    .padding([6, 12])
    .on_press(event(ThemeEditorEvent::Open))
    .style(move |_, status| look.outline_button(status, 8.0))
    .into()
}

/// "Add theme file …" beside the heading "Your themes".
pub(super) fn add_file_button<'a>(look: Look) -> Element<'a, WindowEvent> {
    button(
        text("Add theme file …")
            .font(look.font)
            .size(look::TEXT_STATUS),
    )
    .padding([6, 12])
    .on_press(event(ThemeEditorEvent::AddFile))
    .style(move |_, status| look.outline_button(status, 8.0))
    .into()
}

fn where_line(page: &ThemeEditor) -> String {
    match &page.file {
        Some(stem) => format!("Based on {} · {stem}.toml", page.base_label),
        None => format!(
            "Based on {} · saved as a file of its own with the first change",
            page.base_label
        ),
    }
}

/// Back, the name field, and what can be done with the file.
fn page_header<'a>(page: &'a ThemeEditor, look: Look) -> Element<'a, WindowEvent> {
    let back = button(
        row![
            icon(Icon::ChevronLeft, 18.0, look.text),
            text("Appearance").font(look.font).size(look::TEXT_UI),
        ]
        .spacing(2)
        .align_y(Alignment::Center),
    )
    .padding([6, 10])
    .on_press(event(ThemeEditorEvent::Back))
    .style(move |_, status| look.flat_button(status, 8.0, false, false));
    let name = text_input("Name", &page.name)
        .on_input_maybe(
            page.editable()
                .then_some(|name: String| event(ThemeEditorEvent::Name(name))),
        )
        .font(look.weight(Weight::Semibold))
        .size(look::TEXT_UI)
        .padding([7, 10])
        .width(NAME_WIDTH)
        .style(field_style(look, false));
    let action = |label: &'a str, on_press: Option<ThemeEditorEvent>| {
        button(text(label).font(look.font).size(look::TEXT_STATUS))
            .padding([6, 12])
            .on_press_maybe(on_press.map(event))
            .style(move |_, status| look.outline_button(status, 8.0))
    };
    let has_file = page.file.is_some();
    row![
        back,
        name,
        Space::new().width(Length::Fill),
        action("Open file", has_file.then_some(ThemeEditorEvent::OpenFile)),
        action(
            "Export …",
            (has_file && page.editable()).then_some(ThemeEditorEvent::Export)
        ),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

/// The groups as segments; a group with a warning carries the warning
/// sign.
fn groups<'a>(
    page: &ThemeEditor,
    issues: &[ContrastIssue],
    look: Look,
) -> Element<'a, WindowEvent> {
    let buttons = Group::ALL.iter().map(|&group| {
        let on = group == page.group;
        let warned = group.keys().any(|key| page.warned(key, issues));
        let mut label = Row::new().spacing(5).align_y(Alignment::Center);
        if warned {
            label = label.push(icon(Icon::Warning, 15.0, look.warning));
        }
        label = label.push(
            text(group.name())
                .font(look.weight(if on { Weight::Semibold } else { Weight::Normal }))
                .size(look::TEXT_SMALL_BUTTON)
                .wrapping(text::Wrapping::None),
        );
        button(label)
            .padding([7, 12])
            .on_press(event(ThemeEditorEvent::Group(group)))
            .style(move |_, status| look.flat_button(status, 7.0, on, false))
            .into()
    });
    container(Row::with_children(buttons).spacing(2))
        .padding(3)
        .style(move |_| container::Style {
            background: Some(look.chrome.into()),
            border: Border::default()
                .rounded(10.0)
                .color(look.border)
                .width(1.0),
            ..container::Style::default()
        })
        .into()
}

/// The name of a colour on the page.
fn label(key: ColorKey) -> &'static str {
    match (key.table, key.key) {
        ("ui", "chrome") => "Window",
        ("ui", "ribbon") => "Ribbon and dialogs",
        ("ui", "border") => "Borders",
        ("ui", "text") => "Text",
        ("ui", "text_muted") => "Quiet text",
        ("ui", "tab_active") => "Active tab",
        ("ui", "tab_hover") => "Hover",
        ("ui", "accent") => "Accent",
        ("ui", "accent_on") => "Text on the accent",
        ("ui", "accent_soft") => "Soft accent",
        ("ui", "accent_strong") => "Text on the soft accent",
        ("editor", "background") => "Background",
        ("editor", "foreground") => "Text",
        ("editor", "current_line") => "Current line",
        ("editor", "line_number") => "Line numbers",
        ("editor", "cursor") => "Cursor",
        ("editor", "selection") => "Selection",
        ("editor", "selection_inactive") => "Selection without focus",
        ("editor", "find_match") => "Search match",
        ("editor", "whitespace") => "Invisibles",
        ("editor", "bracket_match") => "Matching bracket",
        ("editor", "control_char") => "Control characters",
        ("syntax", "keyword") => "Keywords",
        ("syntax", "string") => "Strings",
        ("syntax", "comment") => "Comments",
        ("syntax", "function") => "Functions",
        ("syntax", "type") => "Types",
        ("syntax", "number") => "Numbers",
        ("syntax", "constant") => "Constants",
        ("syntax", "tag") => "Tags",
        ("syntax", "attribute") => "Attributes",
        ("diff", "added_line") => "Added lines",
        ("diff", "removed_line") => "Removed lines",
        ("diff", "changed_line") => "Changed lines",
        ("diff", "added_char") => "Added characters",
        ("diff", "removed_char") => "Removed characters",
        ("diff", "changed_char") => "Changed characters",
        _ => key.key,
    }
}

/// The other colour of a rule, with its group when it is in another one.
fn partner_name(partner: ColorKey, key: ColorKey) -> String {
    if partner.table == key.table {
        label(partner).to_string()
    } else {
        let group = Group::ALL
            .iter()
            .find(|group| group.table() == partner.table)
            .map_or(partner.table, |group| group.name());
        format!("{} ({group})", label(partner))
    }
}

/// "3.1:1 on Background, needs 4.5:1" under the colour `key`.
fn describe(issue: &ContrastIssue, key: ColorKey) -> String {
    let partner = partner_name(issue.rule.partner(key), key);
    let ratio = format!("{:.1}:1", issue.ratio);
    if issue.rule.foreground == key {
        format!("{ratio} on {partner}, needs {}:1", issue.goal)
    } else {
        format!("{partner} on this: {ratio}, needs {}:1", issue.goal)
    }
}

/// One colour: swatch, name, key, hex field, reset; below it the open
/// swatches and its warnings.
fn color_row<'a>(
    page: &'a ThemeEditor,
    theme: &Theme,
    key: ColorKey,
    issues: &[ContrastIssue],
    look: Look,
) -> Element<'a, WindowEvent> {
    let value = theme.color(key);
    let own = page.own.contains_key(&key);
    let editable = page.editable();
    let typed = page.typed.get(&key);
    let invalid = typed.is_some_and(|typed| parse_hex(typed).is_none());
    let shown = typed.cloned().unwrap_or_else(|| value.to_string());
    let swatch = button(Space::new().width(ROW_SWATCH).height(ROW_SWATCH))
        .padding(0)
        .on_press_maybe(editable.then_some(event(ThemeEditorEvent::Swatches(key))))
        .style(move |_, status| swatch_style(value, status, false, 7.0, look));
    let origin = if own {
        key.to_string()
    } else {
        format!("{key} · from {}", page.base_label)
    };
    let names = column![
        text(label(key))
            .font(look.weight(if own {
                Weight::Semibold
            } else {
                Weight::Normal
            }))
            .size(look::TEXT_UI)
            .color(look.text),
        text(origin)
            .font(look.font)
            .size(look::TEXT_GROUP)
            .color(look.text_muted),
    ]
    .spacing(2)
    .width(Length::Fill);
    let hex = text_input("#RRGGBB", &shown)
        .on_input_maybe(
            editable.then_some(move |typed: String| event(ThemeEditorEvent::Hex(key, typed))),
        )
        .font(look.font)
        .size(look::TEXT_SMALL_BUTTON)
        .padding([7, 10])
        .width(HEX_WIDTH)
        .style(field_style(look, invalid));
    let reset: Element<'a, WindowEvent> = if own && editable {
        button(container(icon(Icon::Undo, 18.0, look.text_muted)).center(Length::Fill))
            .width(34)
            .height(34)
            .on_press(event(ThemeEditorEvent::Reset(key)))
            .style(move |_, status| look.flat_button(status, 8.0, false, false))
            .into()
    } else {
        Space::new().width(34).height(34).into()
    };
    let mut block = Column::new().spacing(8).push(
        row![swatch, names, hex, reset]
            .spacing(12)
            .align_y(Alignment::Center),
    );
    if page.swatches == Some(key) && editable {
        block = block.push(swatch_strip(key, value, theme, look));
    }
    // Pushed only when there is something to say: an empty element would
    // still add the column's spacing and make the row jump when it turns own.
    if let Some(warnings) = own
        .then(|| warnings(page, theme, key, issues, look))
        .flatten()
    {
        block = block.push(warnings);
    }
    block.into()
}

/// Lighter and darker steps of the colour, and other colours of the theme.
fn swatch_strip<'a>(
    key: ColorKey,
    value: strax_core::Color,
    theme: &Theme,
    look: Look,
) -> Element<'a, WindowEvent> {
    let line = |name: &'a str, colors: Vec<strax_core::Color>| {
        let swatches = colors.into_iter().map(|choice| {
            button(Space::new().width(SMALL_SWATCH).height(SMALL_SWATCH))
                .padding(0)
                .on_press(event(ThemeEditorEvent::Pick(key, choice)))
                .style(move |_, status| swatch_style(choice, status, choice == value, 5.0, look))
                .into()
        });
        row![
            container(muted(name, look)).width(SWATCH_LABEL_WIDTH),
            Row::with_children(swatches).spacing(4),
        ]
        .align_y(Alignment::Center)
    };
    container(
        column![
            line("Darker · lighter", tones(value).to_vec()),
            line("In this theme", theme_colors(theme, value)),
        ]
        .spacing(6),
    )
    .padding(iced::Padding::default().left(ROW_SWATCH + 12.0))
    .into()
}

/// The contrast warnings of one of the file's colours, with "Fix" when a
/// lighter or darker step meets them all; nothing when it has none.
fn warnings<'a>(
    page: &ThemeEditor,
    theme: &Theme,
    key: ColorKey,
    issues: &[ContrastIssue],
    look: Look,
) -> Option<Element<'a, WindowEvent>> {
    let mine: Vec<&ContrastIssue> = issues
        .iter()
        .filter(|issue| issue.rule.involves(key))
        .collect();
    if mine.is_empty() {
        return None;
    }
    let mut lines = Column::new().spacing(4);
    for issue in mine.iter().take(MAX_WARNINGS) {
        lines = lines.push(warning(describe(issue, key), look));
    }
    if mine.len() > MAX_WARNINGS {
        lines = lines.push(muted(
            format!("and {} more", mine.len() - MAX_WARNINGS),
            look,
        ));
    }
    let value = theme.color(key);
    let fix = theme
        .readable_color(key, page.high)
        .filter(|readable| *readable != value)
        .filter(|_| page.editable());
    let mut line = Row::new()
        .spacing(10)
        .align_y(Alignment::Start)
        .push(container(lines).width(Length::Fill));
    if let Some(readable) = fix {
        line = line.push(
            button(text("Fix").font(look.font).size(look::TEXT_STATUS))
                .padding([4, 12])
                .on_press(event(ThemeEditorEvent::Pick(key, readable)))
                .style(move |_, status| look.outline_button(status, 7.0)),
        );
    }
    Some(
        container(line)
            .padding(iced::Padding::default().left(ROW_SWATCH + 12.0))
            .into(),
    )
}

/// A line in the warning colour with the warning sign, not colour alone.
fn warning<'a>(said: String, look: Look) -> Element<'a, WindowEvent> {
    row![
        icon(Icon::Warning, 15.0, look.warning),
        text(said)
            .font(look.font)
            .size(look::TEXT_GROUP)
            .color(look.warning)
            .wrapping(text::Wrapping::Word),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .into()
}

/// "Delete theme", or the question whether to.
fn delete_row<'a>(page: &'a ThemeEditor, look: Look) -> Element<'a, WindowEvent> {
    let Some(stem) = &page.file else {
        return Space::new().into();
    };
    if !page.confirm_delete {
        return button(text("Delete theme").font(look.font).size(look::TEXT_STATUS))
            .padding([6, 12])
            .on_press(event(ThemeEditorEvent::Delete))
            .style(move |_, status| look.flat_button(status, 8.0, false, false))
            .into();
    }
    row![
        text(format!(
            "Delete {stem}.toml? {} applies again.",
            page.base_label
        ))
        .font(look.font)
        .size(look::TEXT_STATUS)
        .color(look.text)
        .width(Length::Fill),
        button(text("Keep").font(look.font).size(look::TEXT_STATUS))
            .padding([6, 12])
            .on_press(event(ThemeEditorEvent::ConfirmDelete(false)))
            .style(move |_, status| look.outline_button(status, 8.0)),
        button(
            text("Delete")
                .font(look.weight(Weight::Medium))
                .size(look::TEXT_STATUS)
        )
        .padding([6, 14])
        .on_press(event(ThemeEditorEvent::ConfirmDelete(true)))
        .style(move |_, status| look.accent_button(status, 8.0)),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

fn swatch_style(
    fill: strax_core::Color,
    status: button::Status,
    current: bool,
    radius: f32,
    look: Look,
) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    let (edge, width) = if current {
        (look.accent, 2.0)
    } else if hovered {
        (look.text_muted, 1.0)
    } else {
        (look.border, 1.0)
    };
    button::Style {
        background: Some(color(fill).into()),
        border: Border::default().rounded(radius).color(edge).width(width),
        ..button::Style::default()
    }
}

fn field_style(
    look: Look,
    invalid: bool,
) -> impl Fn(&iced::Theme, text_input::Status) -> text_input::Style {
    move |_, status| {
        let focused = matches!(status, text_input::Status::Focused { .. });
        let edge = if invalid {
            look.warning
        } else if focused {
            look.accent
        } else {
            look.border
        };
        text_input::Style {
            background: look.chrome.into(),
            border: Border::default()
                .rounded(8.0)
                .color(edge)
                .width(if focused || invalid { 1.5 } else { 1.0 }),
            icon: look.text_muted,
            placeholder: look.text_muted,
            value: if matches!(status, text_input::Status::Disabled) {
                look.text_muted
            } else {
                look.text
            },
            selection: look.accent_soft,
        }
    }
}

/// How a word of the preview is coloured.
#[derive(Clone, Copy)]
enum Ink {
    Text,
    Syntax(&'static str),
    Invisible,
}

/// What lies behind a word of the preview.
#[derive(Clone, Copy)]
enum Mark {
    None,
    Selected,
    Found,
    Bracket,
}

#[derive(Clone, Copy)]
struct Word {
    text: &'static str,
    ink: Ink,
    mark: Mark,
}

const fn word(text: &'static str, ink: Ink, mark: Mark) -> Word {
    Word { text, ink, mark }
}

const fn plain(text: &'static str) -> Word {
    word(text, Ink::Text, Mark::None)
}

const fn syntax(text: &'static str, category: &'static str) -> Word {
    word(text, Ink::Syntax(category), Mark::None)
}

/// Six lines that show every editor colour and syntax category; the cursor
/// stands in the fourth line after `say(`.
const SAMPLE: [&[Word]; 6] = [
    &[syntax("// Say hello to someone", "comment")],
    &[
        syntax("fn", "keyword"),
        plain(" "),
        syntax("greet", "function"),
        plain("("),
        word("name", Ink::Text, Mark::Found),
        plain(": &"),
        syntax("str", "type"),
        plain(") "),
        word("{", Ink::Text, Mark::Bracket),
    ],
    &[
        word("····", Ink::Invisible, Mark::None),
        syntax("const", "keyword"),
        plain(" "),
        word("LIMIT", Ink::Syntax("constant"), Mark::Selected),
        word(": ", Ink::Text, Mark::Selected),
        syntax("u8", "type"),
        plain(" = "),
        syntax("42", "number"),
        plain(";"),
    ],
    &[
        word("····", Ink::Invisible, Mark::None),
        syntax("say", "function"),
        plain("("),
        syntax("\"Hello\"", "string"),
        plain(", name)"),
    ],
    &[word("}", Ink::Text, Mark::Bracket)],
    &[
        plain("<"),
        syntax("p", "tag"),
        plain(" "),
        syntax("class", "attribute"),
        plain("="),
        syntax("\"note\"", "string"),
        plain(">Hi</"),
        syntax("p", "tag"),
        plain(">"),
    ],
];
const CURRENT_LINE: usize = 3;
/// The cursor stands after this many words of the current line.
const CURSOR_AFTER: usize = 3;

/// The editor colours on a few lines of code.
fn code_preview<'a>(theme: &Theme, font: Font, look: Look) -> Element<'a, WindowEvent> {
    let editor = &theme.editor;
    let spans = |words: &[Word]| -> Vec<Span<'a, (), Font>> {
        words
            .iter()
            .map(|word| {
                let (ink, styled) = match word.ink {
                    Ink::Text => (editor.foreground, font),
                    Ink::Invisible => (editor.whitespace, font),
                    Ink::Syntax(category) => {
                        let style = theme.syntax_style(category);
                        let styled = Font {
                            weight: if style.bold {
                                Weight::Bold
                            } else {
                                font.weight
                            },
                            style: if style.italic {
                                FontStyle::Italic
                            } else {
                                font.style
                            },
                            ..font
                        };
                        (style.color, styled)
                    }
                };
                let piece = span(word.text)
                    .font(styled)
                    .size(PREVIEW_TEXT)
                    .color(color(ink));
                match word.mark {
                    Mark::None => piece,
                    Mark::Selected => piece.background(color(editor.selection)),
                    Mark::Found => piece
                        .background(color(editor.find_match))
                        .border(Border::default().rounded(3)),
                    Mark::Bracket => piece
                        .background(color(editor.bracket_match))
                        .border(Border::default().rounded(3)),
                }
            })
            .collect()
    };
    let lines = SAMPLE.iter().enumerate().map(|(index, words)| {
        let current = index == CURRENT_LINE;
        let number = text((index + 1).to_string())
            .font(font)
            .size(PREVIEW_TEXT)
            .color(color(if current {
                editor.foreground
            } else {
                editor.line_number
            }));
        let mut line = row![
            container(number)
                .width(PREVIEW_NUMBER_WIDTH)
                .align_x(Alignment::End),
            Space::new().width(14),
        ]
        .align_y(Alignment::Center);
        if current {
            let (before, after) = words.split_at(CURSOR_AFTER.min(words.len()));
            let cursor = color(editor.cursor);
            line = line
                .push(rich_text(spans(before)))
                .push(
                    container(Space::new())
                        .width(2)
                        .height(PREVIEW_TEXT + 4.0)
                        .style(move |_| container::Style {
                            background: Some(cursor.into()),
                            ..container::Style::default()
                        }),
                )
                .push(rich_text(spans(after)));
        } else {
            line = line.push(rich_text(spans(words)));
        }
        let background = current.then(|| color(editor.current_line));
        container(line)
            .height(PREVIEW_LINE)
            .width(Length::Fill)
            .align_y(Alignment::Center)
            .style(move |_| container::Style {
                background: background.map(Into::into),
                ..container::Style::default()
            })
            .into()
    });
    preview_frame(Column::with_children(lines).into(), editor.background, look)
}

/// One side of a row of the comparison preview.
#[derive(Clone, Copy)]
enum Side {
    /// No line here: the placeholder.
    Gap,
    /// A line, the background of its kind, and the changed characters.
    Line(&'static str, Option<(usize, usize)>),
}

#[derive(Clone, Copy)]
enum Change {
    Same,
    Changed,
    Removed,
    Added,
}

const COMPARISON: [(Change, Side, Side); 4] = [
    (
        Change::Same,
        Side::Line("let total = 0;", None),
        Side::Line("let total = 0;", None),
    ),
    (
        Change::Changed,
        Side::Line("total += 4;", Some((9, 10))),
        Side::Line("total += 5;", Some((9, 10))),
    ),
    (Change::Removed, Side::Line("log(total);", None), Side::Gap),
    (Change::Added, Side::Gap, Side::Line("return total;", None)),
];

/// The comparison colours on two sides of a few lines.
fn compare_preview<'a>(theme: &Theme, font: Font, look: Look) -> Element<'a, WindowEvent> {
    let editor = &theme.editor;
    let diff = &theme.diff;
    let (chrome, border) = (color(theme.ui.chrome), color(theme.ui.border));
    let side = |change: Change, content: Side, left: bool| -> Element<'a, WindowEvent> {
        let Side::Line(line, changed) = content else {
            return container(Space::new())
                .width(Length::Fill)
                .height(PREVIEW_LINE)
                .style(move |_| container::Style {
                    background: Some(chrome.into()),
                    border: Border::default().color(border).width(1.0),
                    ..container::Style::default()
                })
                .into();
        };
        let (fill, sign, char_fill) = match (change, left) {
            (Change::Same, _) => (None, " ", diff.changed_char),
            (Change::Changed, _) => (
                Some(diff.changed_line),
                if left { "−" } else { "+" },
                diff.changed_char,
            ),
            (Change::Removed, _) => (Some(diff.removed_line), "−", diff.removed_char),
            (Change::Added, _) => (Some(diff.added_line), "+", diff.added_char),
        };
        let piece = |part: &'static str| {
            span(part)
                .font(font)
                .size(PREVIEW_TEXT)
                .color(color(editor.foreground))
        };
        let spans: Vec<Span<'a, (), Font>> = match changed {
            Some((start, end)) => vec![
                piece(&line[..start]),
                piece(&line[start..end])
                    .background(color(char_fill))
                    .border(Border::default().rounded(3)),
                piece(&line[end..]),
            ],
            None => vec![piece(line)],
        };
        container(
            row![
                container(
                    text(sign)
                        .font(font)
                        .size(PREVIEW_TEXT)
                        .color(color(editor.line_number))
                )
                .width(18)
                .align_x(Alignment::Center),
                rich_text(spans),
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .height(PREVIEW_LINE)
        .align_y(Alignment::Center)
        .style(move |_| container::Style {
            background: fill.map(|fill| color(fill).into()),
            ..container::Style::default()
        })
        .into()
    };
    let rows = COMPARISON.iter().map(|&(change, left, right)| {
        row![side(change, left, true), side(change, right, false)]
            .spacing(10)
            .into()
    });
    preview_frame(Column::with_children(rows).into(), editor.background, look)
}

fn preview_frame<'a>(
    content: Element<'a, WindowEvent>,
    background: strax_core::Color,
    look: Look,
) -> Element<'a, WindowEvent> {
    container(content)
        .width(Length::Fill)
        .padding([8, 10])
        .style(move |_| container::Style {
            background: Some(color(background).into()),
            border: Border::default().rounded(8.0).color(look.border).width(1.0),
            ..container::Style::default()
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_colors_may_be_typed_with_or_without_a_hash() {
        let expected = Some(strax_core::Color::rgb(0x2B303B));
        assert_eq!(parse_hex("#2b303b"), expected);
        assert_eq!(parse_hex(" 2B303B "), expected);
        assert_eq!(parse_hex("#2B303"), None);
        assert_eq!(parse_hex("#2B303B80").map(|color| color.a), Some(0x80));
    }

    #[test]
    fn tones_run_from_darker_to_lighter_around_the_color() {
        let value = strax_core::Color::rgb(0x4DA3FF);
        let tones = tones(value);
        assert_eq!(tones[3], value);
        let lightness: Vec<f64> = tones.iter().map(|tone| tone.relative_luminance()).collect();
        assert!(
            lightness.windows(2).all(|pair| pair[0] < pair[1]),
            "{lightness:?}"
        );
    }

    #[test]
    fn swatches_of_the_theme_leave_out_the_color_itself() {
        let theme = Theme::builtin("dark").expect("dark");
        let colors = theme_colors(&theme, theme.editor.foreground);
        assert_eq!(colors.len(), THEME_SWATCHES);
        assert!(!colors.contains(&theme.editor.foreground));
        assert_eq!(colors[0], theme.ui.accent);
    }

    #[test]
    fn an_added_theme_file_gets_a_free_name() {
        let source = tempfile::tempdir().expect("temporary directory");
        let themes = tempfile::tempdir().expect("temporary directory");
        let file = source.path().join("Paper.toml");
        fs::write(
            &file,
            "extends = \"light\"\n[editor]\nbackground = \"#FBF8EF\"\n",
        )
        .expect("write theme");
        assert_eq!(copy_theme_file(&file, themes.path()), Ok("paper".into()));
        assert_eq!(copy_theme_file(&file, themes.path()), Ok("paper-2".into()));
        let copied = fs::read_to_string(themes.path().join("paper-2.toml")).expect("copied");
        assert!(copied.contains("#FBF8EF"));
    }

    #[test]
    fn a_broken_theme_file_is_not_added() {
        let source = tempfile::tempdir().expect("temporary directory");
        let themes = tempfile::tempdir().expect("temporary directory");
        let file = source.path().join("broken.toml");
        fs::write(&file, "[editor\n").expect("write theme");
        let refused = copy_theme_file(&file, themes.path()).expect_err("refused");
        assert!(
            refused.contains("broken.toml") && refused.contains("line 1"),
            "{refused}"
        );
        assert_eq!(fs::read_dir(themes.path()).expect("themes").count(), 0);
    }

    #[test]
    fn every_editable_color_has_a_name_of_its_own() {
        let mut names: Vec<(&str, &str)> = ColorKey::ALL
            .iter()
            .map(|&key| (key.table, label(key)))
            .collect();
        assert!(names.iter().all(|(_, name)| !name.contains('_')));
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), ColorKey::ALL.len());
    }
}
