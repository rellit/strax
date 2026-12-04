//! The settings dialog (DESIGN.md, "Einstellungen"): a card over the dimmed
//! window that shows the settings of settings.toml as choices. Every change
//! is written into the file at once with `set_setting`, which keeps its
//! comments, and applies like a saved file. What has no place here (settings
//! per language, a pair of own themes for light and dark) stays in the file,
//! which a button opens as a tab. Appearance turns into the theme editor
//! (`theme_editor`) on request. Built only while open.

use std::fmt;
use std::path::Path;

use iced::advanced::graphics::text::font_system;
use iced::border::Radius;
use iced::font::Weight;
use iced::widget::{
    Column, Row, Space, Stack, button, center, column, container, mouse_area, opaque, pick_list,
    row, scrollable, text, toggler,
};
use iced::{Alignment, Border, Color, Element, Length, Task, window};

use strax_core::{
    DefaultEol, Invisibles, RemoteMode, RendererChoice, Settings, TabPosition, Theme,
};

use super::look::{self, Look};
use super::ribbon_view::muted;
use super::theme_editor::{self, ThemeEditor, ThemeEditorEvent};
use super::themes::follows_system;
use super::themes::themes_dir;
use super::{App, Message, WindowEvent};
use crate::fonts;
use crate::theme::color;

const CARD_WIDTH: f32 = 820.0;
const CARD_HEIGHT: f32 = 600.0;
const NAV_WIDTH: f32 = 180.0;
const LABEL_WIDTH: f32 = 190.0;
const THEME_CARD_WIDTH: f32 = 122.0;
const THEMES_PER_ROW: usize = 4;

/// The parts of the dialog, listed on its left.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Section {
    #[default]
    Appearance,
    Editor,
    Start,
}

impl Section {
    const ALL: [Section; 3] = [Section::Appearance, Section::Editor, Section::Start];

    fn name(self) -> &'static str {
        match self {
            Section::Appearance => "Appearance",
            Section::Editor => "Editor",
            Section::Start => "Start and system",
        }
    }
}

/// The open dialog of a window.
#[derive(Debug, Default)]
pub struct SettingsDialog {
    section: Section,
    /// Built-in themes, then the theme files, read when the dialog opened.
    themes: Vec<ThemeEntry>,
    /// Monospaced families of the system, without the bundled one.
    fonts: Vec<String>,
    /// The theme editor, shown in place of Appearance while open.
    pub(super) theme_editor: Option<ThemeEditor>,
    /// What the last action said (an error, a file exported), in the
    /// footer.
    pub(super) message: Option<String>,
}

impl SettingsDialog {
    /// Reads the theme files again, after one was made, changed or added.
    pub(super) fn reload_themes(&mut self, dir: Option<&Path>) {
        self.themes = theme_entries(dir);
    }
}

/// A theme to choose, with the colours of its preview.
#[derive(Debug)]
struct ThemeEntry {
    name: String,
    label: String,
    origin: ThemeOrigin,
    preview: Preview,
}

/// Where a theme comes from; the dialog shows each kind under its own
/// heading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ThemeOrigin {
    /// Light, dark and high contrast.
    Strax,
    /// A popular free theme that comes with Strax.
    Ported,
    /// A file in the themes folder.
    File,
}

#[derive(Debug, Clone, Copy)]
struct Preview {
    chrome: Color,
    background: Color,
    text: Color,
    muted: Color,
    accent: Color,
    border: Color,
}

impl Preview {
    fn of(theme: &Theme) -> Self {
        Self {
            chrome: color(theme.ui.chrome),
            background: color(theme.editor.background),
            text: color(theme.editor.foreground),
            muted: color(theme.ui.text_muted),
            accent: color(theme.ui.accent),
            border: color(theme.ui.border),
        }
    }
}

/// What the dialog reports.
#[derive(Debug, Clone)]
pub enum SettingsEvent {
    Section(Section),
    /// Settings to write: the key and its TOML value; `None` comments the
    /// key out, so the default applies.
    Change(Vec<(&'static str, Option<String>)>),
    /// Opens settings.toml as a tab and closes the dialog.
    EditFile,
    Close,
    /// The theme editor and "Add theme file …".
    Theme(ThemeEditorEvent),
}

impl App {
    /// Menu › Settings and Ctrl+Comma: opens the dialog of the window.
    pub(super) fn open_settings_dialog(&mut self, id: window::Id) -> Task<Message> {
        let dir = themes_dir(self.folders.as_ref());
        let fonts = if self.themes.system_fonts {
            monospaced_families()
        } else {
            Vec::new()
        };
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        window.chrome.dismiss();
        window.settings = Some(SettingsDialog {
            section: Section::default(),
            themes: theme_entries(dir.as_deref()),
            fonts,
            theme_editor: None,
            message: None,
        });
        Task::none()
    }

    pub(super) fn on_settings_event(
        &mut self,
        id: window::Id,
        event: SettingsEvent,
    ) -> Task<Message> {
        match event {
            SettingsEvent::Section(section) => {
                if let Some(dialog) = self.window_mut(id).and_then(|w| w.settings.as_mut()) {
                    dialog.section = section;
                }
                Task::none()
            }
            SettingsEvent::Change(changes) => {
                let changes: Vec<(&str, Option<&str>)> = changes
                    .iter()
                    .map(|(key, value)| (*key, value.as_deref()))
                    .collect();
                self.set_settings(&changes)
            }
            SettingsEvent::EditFile => {
                self.close_settings_dialog(id);
                self.open_settings(id)
            }
            SettingsEvent::Close => {
                self.close_settings_dialog(id);
                Task::none()
            }
            SettingsEvent::Theme(event) => self.on_theme_editor_event(id, event),
        }
    }

    /// Closes the dialog; returns whether it was open.
    pub(super) fn close_settings_dialog(&mut self, id: window::Id) -> bool {
        self.window_mut(id)
            .is_some_and(|window| window.settings.take().is_some())
    }

    /// The dialog over the dimmed window; a click beside it closes it.
    pub(super) fn settings_dialog<'a>(
        &'a self,
        dialog: &'a SettingsDialog,
        look: Look,
    ) -> Element<'a, WindowEvent> {
        let settings = &self.settings;
        let current = settings.theme_for(self.themes.system_dark);
        let body = match (dialog.section, &dialog.theme_editor) {
            // The editor page scrolls its colours below a fixed head.
            (Section::Appearance, Some(page)) => self.theme_editor_page(page, look),
            (section, _) => scrolled(match section {
                Section::Appearance => appearance(dialog, settings, current, look),
                Section::Editor => editor_options(settings, look),
                Section::Start => start_options(settings, look),
            }),
        };
        let title = text("Settings")
            .font(look.weight(Weight::Semibold))
            .size(17)
            .color(look.text);
        let content = row![
            container(navigation(dialog.section, look)).width(NAV_WIDTH),
            container(body).width(Length::Fill).height(Length::Fill),
        ]
        .spacing(20)
        .height(Length::Fill);
        let card = container(
            column![title, content, footer(dialog, look)]
                .spacing(18)
                .height(Length::Fill),
        )
        .padding(24)
        .width(Length::Fill)
        .height(Length::Fill)
        .max_width(CARD_WIDTH)
        .max_height(CARD_HEIGHT)
        .style(move |_| look.card(look.ribbon, 14.0, look.popup_shadow()));
        let dim = if look.has_shadow() { 0.25 } else { 0.5 };
        let backdrop = mouse_area(
            container(Space::new())
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(Color::from_rgba(0.0, 0.0, 0.0, dim).into()),
                    ..container::Style::default()
                }),
        )
        .on_press(event(SettingsEvent::Close));
        opaque(
            Stack::new()
                .push(backdrop)
                .push(center(opaque(card)).padding(24)),
        )
    }
}

fn event(event: SettingsEvent) -> WindowEvent {
    WindowEvent::Settings(event)
}

/// A section that scrolls as a whole.
fn scrolled(body: Element<'_, WindowEvent>) -> Element<'_, WindowEvent> {
    scrollable(container(body).padding(iced::Padding::default().right(14)))
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new().width(4).scroller_width(4),
        ))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// One change of one key.
fn change(key: &'static str, value: impl Into<String>) -> SettingsEvent {
    SettingsEvent::Change(vec![(key, Some(value.into()))])
}

/// A TOML string.
pub(super) fn quoted(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

fn navigation<'a>(chosen: Section, look: Look) -> Element<'a, WindowEvent> {
    let entries = Section::ALL.iter().map(|&section| {
        let on = section == chosen;
        button(
            text(section.name())
                .font(look.weight(if on { Weight::Semibold } else { Weight::Normal }))
                .size(look::TEXT_UI),
        )
        .width(Length::Fill)
        .padding([9, 12])
        .on_press(event(SettingsEvent::Section(section)))
        .style(move |_, status| look.flat_button(status, 8.0, on, false))
        .into()
    });
    Column::with_children(entries).spacing(2).into()
}

/// What the last action said, else where changes go.
fn footer<'a>(dialog: &'a SettingsDialog, look: Look) -> Element<'a, WindowEvent> {
    let edit = button(
        text("Edit settings.toml")
            .font(look.font)
            .size(look::TEXT_UI),
    )
    .padding([9, 16])
    .on_press(event(SettingsEvent::EditFile))
    .style(move |_, status| look.outline_button(status, 9.0));
    let done = button(
        text("Done")
            .font(look.weight(Weight::Medium))
            .size(look::TEXT_UI),
    )
    .padding([9, 18])
    .on_press(event(SettingsEvent::Close))
    .style(move |_, status| look.accent_button(status, 9.0));
    let note: Element<'a, WindowEvent> = match &dialog.message {
        Some(said) => text(said)
            .font(look.font)
            .size(look::TEXT_STATUS)
            .color(look.text)
            .wrapping(text::Wrapping::Word)
            .into(),
        None if dialog.theme_editor.is_some() && dialog.section == Section::Appearance => {
            muted("Saved to the theme file at once.", look).into()
        }
        None => muted("Saved to settings.toml at once.", look).into(),
    };
    row![container(note).width(Length::Fill), edit, done]
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
}

fn heading<'a>(name: &'a str, look: Look) -> Element<'a, WindowEvent> {
    text(name)
        .font(look.weight(Weight::Semibold))
        .size(look::TEXT_UI)
        .color(look.text)
        .into()
}

/// A setting: its name, maybe a sentence below it, and its control.
fn setting<'a>(
    name: &'a str,
    hint: Option<&'a str>,
    control: Element<'a, WindowEvent>,
    look: Look,
) -> Element<'a, WindowEvent> {
    let mut label = Column::new().spacing(3).push(
        text(name)
            .font(look.font)
            .size(look::TEXT_UI)
            .color(look.text),
    );
    if let Some(hint) = hint {
        label = label.push(
            text(hint)
                .font(look.font)
                .size(look::TEXT_GROUP)
                .color(look.text_muted),
        );
    }
    row![container(label).width(LABEL_WIDTH), control]
        .spacing(16)
        .align_y(Alignment::Center)
        .into()
}

/// Choices side by side; the current one is filled like a switched-on
/// ribbon button.
fn segmented<'a, T: Copy + PartialEq>(
    choices: &[(T, &'a str)],
    current: T,
    to_event: impl Fn(T) -> SettingsEvent,
    look: Look,
) -> Element<'a, WindowEvent> {
    let buttons = choices.iter().map(|&(value, name)| {
        let on = value == current;
        button(
            text(name)
                .font(look.weight(if on { Weight::Semibold } else { Weight::Normal }))
                .size(look::TEXT_SMALL_BUTTON)
                .wrapping(text::Wrapping::None),
        )
        .padding([7, 12])
        .on_press(event(to_event(value)))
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

fn switch<'a>(
    on: bool,
    to_event: impl Fn(bool) -> SettingsEvent + 'a,
    look: Look,
) -> Element<'a, WindowEvent> {
    toggler(on)
        .on_toggle(move |value| event(to_event(value)))
        .size(22)
        .style(move |_, status| {
            let (toggled, hovered) = match status {
                toggler::Status::Active { is_toggled } => (is_toggled, false),
                toggler::Status::Hovered { is_toggled } => (is_toggled, true),
                toggler::Status::Disabled { is_toggled } => (is_toggled, false),
            };
            let track = if toggled { look.accent } else { look.border };
            toggler::Style {
                background: track.into(),
                background_border_width: if toggled { 0.0 } else { 1.0 },
                background_border_color: if hovered {
                    look.text_muted
                } else {
                    look.border
                },
                foreground: if toggled {
                    look.accent_on
                } else {
                    look.text_muted
                }
                .into(),
                foreground_border_width: 0.0,
                foreground_border_color: Color::TRANSPARENT,
                text_color: None,
                border_radius: None,
                padding_ratio: 0.18,
            }
        })
        .into()
}

/// A number with buttons to make it smaller and larger; a button without
/// an event is greyed out at the end of the range.
fn stepper<'a>(
    value: String,
    smaller: Option<SettingsEvent>,
    larger: Option<SettingsEvent>,
    look: Look,
) -> Element<'a, WindowEvent> {
    let step = |label: &'a str, change: Option<SettingsEvent>| {
        let mut press = button(
            container(text(label).font(look.font).size(17).color(look.text)).center(Length::Fill),
        )
        .width(36)
        .height(36)
        .style(move |_, status| look.outline_button(status, 8.0));
        if let Some(change) = change {
            press = press.on_press(event(change));
        }
        press
    };
    row![
        step("−", smaller),
        container(
            text(value)
                .font(look.font)
                .size(look::TEXT_UI)
                .color(look.text)
        )
        .width(64)
        .align_x(Alignment::Center),
        step("+", larger),
    ]
    .align_y(Alignment::Center)
    .into()
}

fn appearance<'a>(
    dialog: &'a SettingsDialog,
    settings: &'a Settings,
    current: &str,
    look: Look,
) -> Element<'a, WindowEvent> {
    let customize: Element<'a, WindowEvent> =
        match dialog.themes.iter().find(|theme| theme.name == current) {
            Some(theme) => theme_editor::customize_button(
                &theme.label,
                theme.origin != ThemeOrigin::File,
                look,
            ),
            None => Space::new().into(),
        };
    column![
        row![
            heading("Theme", look),
            Space::new().width(Length::Fill),
            customize
        ]
        .align_y(Alignment::Center),
        theme_cards(dialog, settings, look),
        muted("Like the system: light or dark as the system is set.", look)
            .wrapping(text::Wrapping::Word),
        Space::new().height(6),
        setting(
            "Tabs",
            None,
            segmented(
                &[
                    (TabPosition::Top, "Top"),
                    (TabPosition::Left, "Left"),
                    (TabPosition::Right, "Right"),
                ],
                settings.tab_position,
                |position| change(
                    "tab_position",
                    quoted(match position {
                        TabPosition::Top => "top",
                        TabPosition::Left => "left",
                        TabPosition::Right => "right",
                    })
                ),
                look,
            ),
            look,
        ),
        setting("Font", None, font_choice(dialog, settings, look), look),
        setting(
            "Font size",
            Some("At 100 % zoom."),
            font_size(settings, look),
            look
        ),
        setting(
            "Zoom step",
            Some("Ctrl+Plus and Ctrl+Minus."),
            zoom_step(settings, look),
            look
        ),
        Space::new().height(4),
        heading("More themes", look),
        theme_grid(dialog, settings, ThemeOrigin::Ported, Vec::new(), look),
        your_themes(dialog, settings, look),
    ]
    .spacing(14)
    .into()
}

/// The theme files of the themes folder, and "Add theme file …".
fn your_themes<'a>(
    dialog: &'a SettingsDialog,
    settings: &'a Settings,
    look: Look,
) -> Element<'a, WindowEvent> {
    let files: Element<'a, WindowEvent> = if dialog
        .themes
        .iter()
        .any(|theme| theme.origin == ThemeOrigin::File)
    {
        theme_grid(dialog, settings, ThemeOrigin::File, Vec::new(), look)
    } else {
        muted(
            "Themes you customize or add are files of their own and appear here.",
            look,
        )
        .wrapping(text::Wrapping::Word)
        .into()
    };
    column![
        Space::new().height(4),
        row![
            heading("Your themes", look),
            Space::new().width(Length::Fill),
            theme_editor::add_file_button(look),
        ]
        .align_y(Alignment::Center),
        files,
    ]
    .spacing(14)
    .into()
}

/// Strax's own themes and "Like the system".
fn theme_cards<'a>(
    dialog: &'a SettingsDialog,
    settings: &'a Settings,
    look: Look,
) -> Element<'a, WindowEvent> {
    let entry = |name: &str| dialog.themes.iter().find(|theme| theme.name == name);
    let mut system = Vec::new();
    if let (Some(light), Some(dark)) = (entry("light"), entry("dark")) {
        system.push(theme_card(
            "Like the system",
            &[light.preview, dark.preview],
            follows_system(settings),
            SettingsEvent::Change(vec![
                ("theme_light", Some(quoted("light"))),
                ("theme_dark", Some(quoted("dark"))),
            ]),
            look,
        ));
    }
    theme_grid(dialog, settings, ThemeOrigin::Strax, system, look)
}

/// The cards of the themes from `origin`, then `extra` cards, in rows.
fn theme_grid<'a>(
    dialog: &'a SettingsDialog,
    settings: &'a Settings,
    origin: ThemeOrigin,
    extra: Vec<Element<'a, WindowEvent>>,
    look: Look,
) -> Element<'a, WindowEvent> {
    let system = follows_system(settings);
    let mut cards: Vec<Element<'a, WindowEvent>> = dialog
        .themes
        .iter()
        .filter(|theme| theme.origin == origin)
        .map(|theme| {
            theme_card(
                &theme.label,
                &[theme.preview],
                !system && settings.theme == theme.name,
                theme_change(&theme.name),
                look,
            )
        })
        .collect();
    cards.extend(extra);
    let mut rows = Column::new().spacing(10);
    let mut cards = cards.into_iter().peekable();
    while cards.peek().is_some() {
        let line: Vec<_> = cards.by_ref().take(THEMES_PER_ROW).collect();
        rows = rows.push(Row::with_children(line).spacing(10));
    }
    rows.into()
}

/// Whether `name` comes with Strax; a file of that name changes it.
pub(super) fn is_builtin(name: &str) -> bool {
    Theme::BUILTIN.contains(&name) || Theme::PORTED.iter().any(|ported| ported.name == name)
}

/// The theme as the only one: the system's appearance no longer chooses.
fn theme_change(name: &str) -> SettingsEvent {
    SettingsEvent::Change(vec![
        ("theme", Some(quoted(name))),
        ("theme_light", None),
        ("theme_dark", None),
    ])
}

/// A small picture of a theme (title strip, text lines in its colours)
/// with its name; two pictures side by side for "Like the system".
fn theme_card<'a>(
    label: &'a str,
    previews: &[Preview],
    chosen: bool,
    on_press: SettingsEvent,
    look: Look,
) -> Element<'a, WindowEvent> {
    let count = previews.len();
    let pictures = previews.iter().enumerate().map(|(index, &preview)| {
        let first = index == 0;
        let last = index + 1 == count;
        preview_picture(preview, first, last)
    });
    let picture = container(Row::with_children(pictures))
        .width(Length::Fill)
        .height(62)
        .style(move |_| container::Style {
            border: Border::default().rounded(7.0).color(look.border).width(1.0),
            ..container::Style::default()
        });
    button(
        column![
            picture,
            text(label)
                .font(look.weight(if chosen {
                    Weight::Semibold
                } else {
                    Weight::Normal
                }))
                .size(look::TEXT_STATUS)
                .color(look.text)
                .align_x(iced::alignment::Horizontal::Center)
                .wrapping(text::Wrapping::Word),
        ]
        .spacing(6)
        .align_x(Alignment::Center),
    )
    .width(THEME_CARD_WIDTH)
    .padding(6)
    .on_press(event(on_press))
    .style(move |_, status| {
        let mut style = look.flat_button(status, 10.0, false, false);
        if chosen {
            style.background = Some(look.accent_soft.into());
            style.border = Border::default()
                .rounded(10.0)
                .color(look.accent)
                .width(2.0);
        }
        style
    })
    .into()
}

/// One theme's picture: a title strip in its chrome colour over its
/// editor background with three lines of text.
fn preview_picture<'a>(preview: Preview, first: bool, last: bool) -> Element<'a, WindowEvent> {
    let radius = move |top: bool| Radius {
        top_left: if first && top { 6.0 } else { 0.0 },
        top_right: if last && top { 6.0 } else { 0.0 },
        bottom_right: if last && !top { 6.0 } else { 0.0 },
        bottom_left: if first && !top { 6.0 } else { 0.0 },
    };
    let line = |color: Color, width: f32| {
        container(Space::new())
            .width(width)
            .height(5)
            .style(move |_| container::Style {
                background: Some(color.into()),
                border: Border::default().rounded(2.5),
                ..container::Style::default()
            })
    };
    let strip = container(row![line(preview.accent, 10.0), line(preview.muted, 18.0),].spacing(4))
        .padding([5, 7])
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(preview.chrome.into()),
            border: Border::default().rounded(radius(true)),
            ..container::Style::default()
        });
    let text_area = container(
        column![
            line(preview.accent, 34.0),
            line(preview.text, 52.0),
            line(preview.muted, 40.0),
        ]
        .spacing(5),
    )
    .padding([7, 9])
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_| container::Style {
        background: Some(preview.background.into()),
        border: Border::default()
            .rounded(radius(false))
            .color(preview.border),
        ..container::Style::default()
    });
    column![strip, text_area].width(Length::Fill).into()
}

/// The editor font: the bundled one or a monospaced family of the system.
#[derive(Debug, Clone, PartialEq)]
struct FontChoice(Option<String>);

impl fmt::Display for FontChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            None => write!(f, "{} (built in)", fonts::EDITOR_FAMILY),
            Some(family) => f.write_str(family),
        }
    }
}

fn font_choice<'a>(
    dialog: &'a SettingsDialog,
    settings: &'a Settings,
    look: Look,
) -> Element<'a, WindowEvent> {
    let mut choices = vec![FontChoice(None)];
    choices.extend(dialog.fonts.iter().cloned().map(Some).map(FontChoice));
    if let Some(current) = &settings.font_family
        && !dialog.fonts.contains(current)
    {
        choices.push(FontChoice(Some(current.clone())));
    }
    pick_list(
        choices,
        Some(FontChoice(settings.font_family.clone())),
        |choice: FontChoice| {
            event(SettingsEvent::Change(vec![(
                "font_family",
                choice.0.as_deref().map(quoted),
            )]))
        },
    )
    .font(look.font)
    .text_size(look::TEXT_UI)
    .padding([8, 12])
    .width(280)
    .menu_height(260)
    .style(move |_, _| pick_list::Style {
        text_color: look.text,
        placeholder_color: look.text_muted,
        handle_color: look.text_muted,
        background: look.chrome.into(),
        border: Border::default().rounded(8.0).color(look.border).width(1.0),
    })
    .menu_style(move |_| iced::overlay::menu::Style {
        background: look.ribbon.into(),
        border: Border::default().rounded(8.0).color(look.border).width(1.0),
        text_color: look.text,
        selected_text_color: look.accent_strong,
        selected_background: look.accent_soft.into(),
        shadow: look.popup_shadow(),
    })
    .into()
}

const FONT_SIZE_STEP: f32 = 0.5;
const FONT_SIZES: std::ops::RangeInclusive<f32> = 6.0..=72.0;
/// The theme's editor font size when the settings set none.
const DEFAULT_FONT_SIZE: f32 = 15.5;

fn font_size<'a>(settings: &Settings, look: Look) -> Element<'a, WindowEvent> {
    let size = settings.font_size.unwrap_or(DEFAULT_FONT_SIZE);
    let to = |size: f32| change("font_size", format!("{size:.1}"));
    let smaller = (size - FONT_SIZE_STEP >= *FONT_SIZES.start()).then(|| to(size - FONT_SIZE_STEP));
    let larger = (size + FONT_SIZE_STEP <= *FONT_SIZES.end()).then(|| to(size + FONT_SIZE_STEP));
    let mut line = Row::new()
        .spacing(10)
        .align_y(Alignment::Center)
        .push(stepper(format!("{size:.1} px"), smaller, larger, look));
    if settings.font_size.is_some() {
        line = line.push(
            button(text("Default").font(look.font).size(look::TEXT_STATUS))
                .padding([6, 10])
                .on_press(event(SettingsEvent::Change(vec![("font_size", None)])))
                .style(move |_, status| look.flat_button(status, 7.0, false, false)),
        );
    }
    line.into()
}

const ZOOM_STEP_STEP: u16 = 5;
const ZOOM_STEPS: std::ops::RangeInclusive<u16> = 1..=100;

fn zoom_step<'a>(settings: &Settings, look: Look) -> Element<'a, WindowEvent> {
    let step = settings.zoom_step;
    let to = |step: u16| change("zoom_step", step.to_string());
    let smaller = (step > *ZOOM_STEPS.start())
        .then(|| to(step.saturating_sub(ZOOM_STEP_STEP).max(*ZOOM_STEPS.start())));
    let larger =
        (step < *ZOOM_STEPS.end()).then(|| to((step + ZOOM_STEP_STEP).min(*ZOOM_STEPS.end())));
    stepper(format!("{step} %"), smaller, larger, look)
}

const TAB_WIDTHS: std::ops::RangeInclusive<usize> = 1..=16;

fn editor_options<'a>(settings: &'a Settings, look: Look) -> Element<'a, WindowEvent> {
    let width = settings.tab_width;
    let to_width = |width: usize| change("tab_width", width.to_string());
    column![
        heading("Show", look),
        setting(
            "Whitespace",
            Some("Spaces and tabs as · and →."),
            segmented(
                &[
                    (Invisibles::None, "Never"),
                    (Invisibles::Selection, "Selected"),
                    (Invisibles::Trailing, "Line ends"),
                    (Invisibles::All, "Always"),
                ],
                settings.show_invisibles,
                |invisibles| change(
                    "show_invisibles",
                    quoted(match invisibles {
                        Invisibles::None => "none",
                        Invisibles::Selection => "selection",
                        Invisibles::Trailing => "trailing",
                        Invisibles::All => "all",
                    })
                ),
                look,
            ),
            look,
        ),
        setting(
            "Line endings",
            Some("LF, CRLF or CR at the end of every line."),
            switch(
                settings.show_line_endings,
                |on| change("show_line_endings", on.to_string()),
                look
            ),
            look,
        ),
        Space::new().height(4),
        heading("Typing", look),
        setting(
            "Close brackets",
            Some("Brackets and quotes."),
            switch(
                settings.auto_close,
                |on| change("auto_close", on.to_string()),
                look
            ),
            look,
        ),
        setting(
            "Close tags",
            Some("In HTML and XML."),
            switch(
                settings.auto_close_tags,
                |on| change("auto_close_tags", on.to_string()),
                look
            ),
            look,
        ),
        Space::new().height(4),
        heading("Indentation", look),
        setting(
            "Indent with",
            None,
            segmented(
                &[(true, "Spaces"), (false, "Tabs")],
                settings.insert_spaces,
                |spaces| change("insert_spaces", spaces.to_string()),
                look,
            ),
            look,
        ),
        setting(
            "Tab width",
            None,
            stepper(
                format!("{width}"),
                (width > *TAB_WIDTHS.start()).then(|| to_width(width - 1)),
                (width < *TAB_WIDTHS.end()).then(|| to_width(width + 1)),
                look,
            ),
            look,
        ),
        setting(
            "Detect indentation",
            Some("Use what a file already has."),
            switch(
                settings.detect_indentation,
                |on| change("detect_indentation", on.to_string()),
                look
            ),
            look,
        ),
        setting(
            "New files end lines with",
            Some("Auto: CRLF on Windows, LF elsewhere."),
            segmented(
                &[
                    (DefaultEol::Auto, "Auto"),
                    (DefaultEol::Lf, "LF"),
                    (DefaultEol::CrLf, "CRLF"),
                    (DefaultEol::Cr, "CR"),
                ],
                settings.default_eol,
                |eol| change(
                    "default_eol",
                    quoted(match eol {
                        DefaultEol::Auto => "auto",
                        DefaultEol::Lf => "lf",
                        DefaultEol::CrLf => "crlf",
                        DefaultEol::Cr => "cr",
                    })
                ),
                look,
            ),
            look,
        ),
    ]
    .spacing(14)
    .into()
}

fn start_options<'a>(settings: &'a Settings, look: Look) -> Element<'a, WindowEvent> {
    column![
        heading("Start", look),
        setting(
            "Reopen the last tabs",
            None,
            switch(
                settings.restore_session,
                |on| change("restore_session", on.to_string()),
                look
            ),
            look,
        ),
        setting(
            "One running Strax",
            Some("Another start hands its files to the open window."),
            switch(
                settings.single_instance,
                |on| change("single_instance", on.to_string()),
                look
            ),
            look,
        ),
        Space::new().height(4),
        heading("Display", look),
        setting(
            "Drawing",
            Some("At the next start. Auto: software on Linux and in remote sessions."),
            segmented(
                &[
                    (RendererChoice::Auto, "Auto"),
                    (RendererChoice::Gpu, "GPU"),
                    (RendererChoice::Software, "Software"),
                ],
                settings.renderer,
                |renderer| change(
                    "renderer",
                    quoted(match renderer {
                        RendererChoice::Auto => "auto",
                        RendererChoice::Gpu => "gpu",
                        RendererChoice::Software => "software",
                    })
                ),
                look,
            ),
            look,
        ),
        setting(
            "Remote mode",
            Some("No animations, shadows or blinking. Auto: on in remote sessions and VMs."),
            segmented(
                &[
                    (RemoteMode::Auto, "Auto"),
                    (RemoteMode::On, "On"),
                    (RemoteMode::Off, "Off"),
                ],
                settings.remote_mode,
                |mode| change(
                    "remote_mode",
                    quoted(match mode {
                        RemoteMode::Auto => "auto",
                        RemoteMode::On => "on",
                        RemoteMode::Off => "off",
                    })
                ),
                look,
            ),
            look,
        ),
    ]
    .spacing(14)
    .into()
}

/// Strax's own themes, the ported ones, then the theme files of `dir` by
/// name.
fn theme_entries(dir: Option<&Path>) -> Vec<ThemeEntry> {
    let own = Theme::BUILTIN
        .iter()
        .map(|&name| (name, builtin_label(name), ThemeOrigin::Strax));
    let ported = Theme::PORTED
        .iter()
        .map(|ported| (ported.name, ported.label, ThemeOrigin::Ported));
    let mut entries: Vec<ThemeEntry> = own
        .chain(ported)
        .filter_map(|(name, label, origin)| {
            let theme = Theme::builtin(name)?;
            Some(ThemeEntry {
                name: name.to_string(),
                label: label.to_string(),
                origin,
                preview: Preview::of(&theme),
            })
        })
        .collect();
    let mut files: Vec<String> = dir
        .and_then(|dir| std::fs::read_dir(dir).ok())
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if path.extension()? != "toml" {
                return None;
            }
            path.file_stem()?.to_str().map(str::to_string)
        })
        .filter(|name| !is_builtin(name))
        .collect();
    files.sort();
    for name in files {
        let loaded = Theme::load(&name, dir);
        entries.push(ThemeEntry {
            preview: Preview::of(&loaded.theme),
            // The `name` in the file, else the file name.
            label: loaded.theme.name.clone(),
            origin: ThemeOrigin::File,
            name,
        });
    }
    entries
}

/// The name of one of Strax's own themes in the dialog.
pub(super) fn builtin_label(name: &str) -> &str {
    match name {
        "light" => "Light",
        "dark" => "Dark",
        "high-contrast" => "High contrast",
        other => other,
    }
}

/// The monospaced families the system has, sorted, without the bundled
/// editor font.
fn monospaced_families() -> Vec<String> {
    let Ok(mut system) = font_system().write() else {
        return Vec::new();
    };
    let mut families: Vec<String> = system
        .raw()
        .db()
        .faces()
        .filter(|face| face.monospaced)
        .filter_map(|face| face.families.first().map(|(name, _)| name.clone()))
        .filter(|name| name != fonts::EDITOR_FAMILY)
        .collect();
    families.sort();
    families.dedup();
    families
}
