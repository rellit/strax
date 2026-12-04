//! The settings dialog (DESIGN.md, "Einstellungen"): a card over the dimmed
//! window that shows the settings of settings.toml as choices. Every change
//! is written into the file at once with `set_setting`, which keeps its
//! comments, and applies like a saved file. What has no place here (settings
//! per language, a pair of own themes for light and dark) stays in the file,
//! which a button opens as a tab. Built only while open.
//!
//! A section is a list of lines with controls. The view draws them, and the
//! keyboard walks the same list, so every control is reachable without a
//! mouse in the order it is drawn (`strax_app::dialog_focus` has the rules).

use std::fmt;
use std::path::Path;

use iced::advanced::graphics::text::font_system;
use iced::advanced::widget::operation::scrollable::{AbsoluteOffset, RelativeOffset, Scrollable};
use iced::advanced::widget::operation::{self, Operation, Outcome};
use iced::advanced::widget::{Id, operate};
use iced::border::Radius;
use iced::font::Weight;
use iced::keyboard::{Key as KeyCode, key::Named};
use iced::widget::{
    Column, Row, Space, Stack, button, center, column, container, mouse_area, opaque, pick_list,
    row, scrollable, text, toggler,
};
use iced::{Alignment, Border, Color, Element, Length, Rectangle, Task, Vector, window};

use strax_app::dialog_focus::{self, Effect, Focus, Key, Stop, cycle};
use strax_core::{
    DefaultEol, Invisibles, RemoteMode, RendererChoice, Settings, TabPosition, Theme,
};

use super::keys::KeyInput;
use super::look::{self, Look};
use super::ribbon_view::muted;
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
/// 10 pixels between theme cards, of which the rings take twice their
/// padding.
const THEME_CARD_GAP: f32 = 10.0 - 2.0 * look::FOCUS_RING_PADDING;
/// Room kept above and below a control scrolled into view.
const REVEAL_MARGIN: f32 = 12.0;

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

    fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|section| *section == self)
            .unwrap_or(0)
    }

    /// The next section, or the previous one, around the ends.
    fn step(self, backward: bool) -> Self {
        Self::ALL[cycle(self.index(), Self::ALL.len(), backward)]
    }
}

/// The open dialog of a window.
#[derive(Debug)]
pub struct SettingsDialog {
    section: Section,
    /// Built-in themes, then the theme files, read when the dialog opened.
    themes: Vec<ThemeEntry>,
    /// Monospaced families of the system, without the bundled one.
    fonts: Vec<String>,
    /// The control with the keyboard focus. Stop 0 is the list of
    /// sections, then come the controls of the section in reading order,
    /// then "Edit settings.toml" and "Done".
    focus: Focus,
    /// The focus ring shows after a key and hides after a click, like
    /// `:focus-visible` in browsers.
    show_focus: bool,
    /// The scrollable content, scrolled to show the focused control.
    content_id: Id,
    /// The focused control, found in the layout to scroll to it.
    focused_id: Id,
}

impl SettingsDialog {
    fn new(themes: Vec<ThemeEntry>, fonts: Vec<String>) -> Self {
        Self {
            section: Section::default(),
            themes,
            fonts,
            focus: Focus::default(),
            show_focus: false,
            content_id: Id::unique(),
            focused_id: Id::unique(),
        }
    }

    /// A click hides the focus ring until the next key.
    pub(super) fn hide_focus(&mut self) {
        self.show_focus = false;
    }

    /// The lines of the chosen section.
    fn lines<'a>(&'a self, settings: &Settings) -> Vec<Line<'a>> {
        match self.section {
            Section::Appearance => appearance(self, settings),
            Section::Editor => editor_options(settings),
            Section::Start => start_options(settings),
        }
    }

    /// Every place the focus can be, in reading order.
    fn stops(&self, lines: &[Line<'_>]) -> Vec<Stop> {
        let mut stops = vec![Stop::Choice {
            count: Section::ALL.len(),
            current: self.section.index(),
        }];
        stops.extend(lines.iter().flat_map(Line::controls).map(Control::stop));
        stops.extend([Stop::Button, Stop::Button]);
        stops
    }

    /// What `key` does: the focus moves, a setting changes, or nothing.
    fn react(&self, settings: &Settings, key: Key) -> Reaction {
        let lines = self.lines(settings);
        let stops = self.stops(&lines);
        let effect = dialog_focus::effect(&stops, self.focus, key);
        if let Effect::Focus(focus) = effect {
            return Reaction::Focus(focus);
        }
        let controls: Vec<&Control<'_>> = lines.iter().flat_map(Line::controls).collect();
        let stop = self.focus.stop.min(stops.len() - 1);
        let event = if stop == 0 {
            match effect {
                Effect::Choose(index) => {
                    Section::ALL.get(index).copied().map(SettingsEvent::Section)
                }
                _ => None,
            }
        } else if let Some(control) = controls.get(stop - 1) {
            control.event(effect, self.focus.card)
        } else if effect != Effect::Press {
            None
        } else if stop == controls.len() + 1 {
            Some(SettingsEvent::EditFile)
        } else {
            Some(SettingsEvent::Close)
        };
        event.map_or(Reaction::Nothing, Reaction::Change)
    }
}

/// What a key in the dialog does.
#[derive(Debug, Clone, PartialEq)]
enum Reaction {
    Focus(Focus),
    Change(SettingsEvent),
    Nothing,
}

/// A key as the dialog reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DialogInput {
    Key(Key),
    /// Ctrl+PageDown and Ctrl+Tab, or Ctrl+PageUp and Ctrl+Shift+Tab.
    Section {
        backward: bool,
    },
}

fn dialog_input(input: &KeyInput) -> Option<DialogInput> {
    let modifiers = input.modifiers;
    // Ctrl on every system, as for the tabs of the window.
    if modifiers.control() {
        return match input.key {
            KeyCode::Named(Named::PageUp) => Some(DialogInput::Section { backward: true }),
            KeyCode::Named(Named::PageDown) => Some(DialogInput::Section { backward: false }),
            KeyCode::Named(Named::Tab) => Some(DialogInput::Section {
                backward: modifiers.shift(),
            }),
            _ => None,
        };
    }
    if modifiers.alt() || modifiers.logo() {
        return None;
    }
    let key = match &input.key {
        KeyCode::Named(Named::Tab) => Key::Tab {
            backward: modifiers.shift(),
        },
        KeyCode::Named(Named::ArrowLeft) => Key::Left,
        KeyCode::Named(Named::ArrowRight) => Key::Right,
        KeyCode::Named(Named::ArrowUp) => Key::Up,
        KeyCode::Named(Named::ArrowDown) => Key::Down,
        KeyCode::Named(Named::Home) => Key::Home,
        KeyCode::Named(Named::End) => Key::End,
        KeyCode::Named(Named::Enter | Named::Space) => Key::Press,
        KeyCode::Character(typed) if typed.as_str() == " " => Key::Press,
        KeyCode::Character(typed) => Key::Letter(typed.chars().next()?),
        _ => return None,
    };
    Some(DialogInput::Key(key))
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
#[derive(Debug, Clone, PartialEq)]
pub enum SettingsEvent {
    Section(Section),
    /// Settings to write: the key and its TOML value; `None` comments the
    /// key out, so the default applies.
    Change(Vec<(&'static str, Option<String>)>),
    /// Opens settings.toml as a tab and closes the dialog.
    EditFile,
    Close,
}

/// A line of a section, from top to bottom.
enum Line<'a> {
    Heading(&'static str),
    /// Extra room above a heading.
    Gap(f32),
    Note(&'static str),
    /// A setting: its name, maybe a sentence below it, and its controls
    /// side by side.
    Setting {
        name: &'static str,
        hint: Option<&'static str>,
        controls: Vec<Control<'a>>,
    },
    /// A control the whole width: theme cards.
    Wide(Control<'a>),
}

impl<'a> Line<'a> {
    fn controls(&self) -> &[Control<'a>] {
        match self {
            Line::Setting { controls, .. } => controls,
            Line::Wide(control) => std::slice::from_ref(control),
            Line::Heading(_) | Line::Gap(_) | Line::Note(_) => &[],
        }
    }
}

/// A control with the changes it makes.
enum Control<'a> {
    /// One of a few values side by side, with the change of each.
    Segments {
        choices: Vec<(&'static str, SettingsEvent)>,
        current: usize,
    },
    Switch {
        on: bool,
        toggle: SettingsEvent,
    },
    /// A number with minus and plus; a step without a change is greyed
    /// out at the end of the range.
    Stepper {
        value: String,
        smaller: Option<SettingsEvent>,
        larger: Option<SettingsEvent>,
    },
    /// The editor font in a drop-down list.
    Font {
        choices: Vec<FontChoice>,
        current: usize,
    },
    /// A small button beside another control.
    Button {
        label: &'static str,
        press: SettingsEvent,
    },
    /// Theme cards in rows.
    Themes(Vec<Card<'a>>),
}

impl Control<'_> {
    /// What the keys do to it.
    fn stop(&self) -> Stop {
        match self {
            Control::Segments { choices, current } => Stop::Choice {
                count: choices.len(),
                current: *current,
            },
            Control::Switch { .. } | Control::Button { .. } => Stop::Button,
            Control::Stepper { .. } => Stop::Stepper,
            Control::Font { choices, current } => Stop::List {
                labels: choices.iter().map(ToString::to_string).collect(),
                current: *current,
            },
            Control::Themes(cards) => Stop::Grid {
                count: cards.len(),
                columns: THEMES_PER_ROW,
                chosen: cards.iter().position(|card| card.chosen),
            },
        }
    }

    /// The change a key asks for; `card` is the focused card of a grid.
    fn event(&self, effect: Effect, card: usize) -> Option<SettingsEvent> {
        match (self, effect) {
            (Control::Segments { choices, .. }, Effect::Choose(index)) => {
                choices.get(index).map(|(_, change)| change.clone())
            }
            (Control::Font { choices, .. }, Effect::Choose(index)) => {
                choices.get(index).map(font_change)
            }
            (Control::Switch { toggle, .. }, Effect::Press) => Some(toggle.clone()),
            (Control::Button { press, .. }, Effect::Press) => Some(press.clone()),
            (Control::Stepper { larger, .. }, Effect::Step { larger: true }) => larger.clone(),
            (Control::Stepper { smaller, .. }, Effect::Step { larger: false }) => smaller.clone(),
            (Control::Themes(cards), Effect::Press) => {
                cards.get(card).map(|card| card.choose.clone())
            }
            _ => None,
        }
    }
}

/// A theme card: a small picture (two side by side for "Like the system")
/// and the name.
struct Card<'a> {
    label: &'a str,
    previews: Vec<Preview>,
    chosen: bool,
    choose: SettingsEvent,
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
        window.settings = Some(SettingsDialog::new(theme_entries(dir.as_deref()), fonts));
        Task::none()
    }

    pub(super) fn on_settings_event(
        &mut self,
        id: window::Id,
        event: SettingsEvent,
    ) -> Task<Message> {
        match event {
            SettingsEvent::Section(section) => {
                let Some(dialog) = self.window_mut(id).and_then(|w| w.settings.as_mut()) else {
                    return Task::none();
                };
                dialog.section = section;
                dialog.focus = Focus::default();
                // A section starts at its top, not where the last one was.
                iced::widget::operation::snap_to(dialog.content_id.clone(), RelativeOffset::START)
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
        }
    }

    /// A key while the dialog is open: Tab and Shift+Tab move the focus,
    /// the other keys act on the focused control (`dialog_focus`).
    pub(super) fn on_settings_key(&mut self, id: window::Id, input: &KeyInput) -> Task<Message> {
        if !input.pressed || input.captured {
            return Task::none();
        }
        let Some(dialog) = self.window(id).and_then(|window| window.settings.as_ref()) else {
            return Task::none();
        };
        let reaction = match dialog_input(input) {
            Some(DialogInput::Section { backward }) => {
                Reaction::Change(SettingsEvent::Section(dialog.section.step(backward)))
            }
            Some(DialogInput::Key(key)) => dialog.react(&self.settings, key),
            None => return Task::none(),
        };
        let Some(dialog) = self
            .window_mut(id)
            .and_then(|window| window.settings.as_mut())
        else {
            return Task::none();
        };
        dialog.show_focus = true;
        match reaction {
            Reaction::Focus(focus) => {
                dialog.focus = focus;
                operate(Reveal::new(dialog)).discard()
            }
            Reaction::Change(event) => self.on_settings_event(id, event),
            Reaction::Nothing => Task::none(),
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
        let lines = dialog.lines(&self.settings);
        let controls: usize = lines.iter().map(|line| line.controls().len()).sum();
        let focus = dialog
            .show_focus
            .then_some(dialog.focus)
            .map(|focus| Focus {
                stop: focus.stop.min(controls + 2),
                ..focus
            });
        let at = |stop: usize| focus.is_some_and(|focus| focus.stop == stop);
        let title = text("Settings")
            .font(look.weight(Weight::Semibold))
            .size(17)
            .color(look.text);
        let content = row![
            container(navigation(dialog.section, at(0), look)).width(NAV_WIDTH),
            scrollable(
                container(section_view(lines, focus, &dialog.focused_id, look))
                    .padding(iced::Padding::default().right(14))
            )
            .id(dialog.content_id.clone())
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(4).scroller_width(4),
            ))
            .width(Length::Fill)
            .height(Length::Fill),
        ]
        .spacing(20)
        .height(Length::Fill);
        let card = container(
            column![
                title,
                content,
                footer(at(controls + 1), at(controls + 2), look)
            ]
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

/// Scrolls the content as little as possible so that the focused control
/// shows whole: finds the content's viewport and the focused control in the
/// layout, then scrolls.
struct Reveal {
    content: Id,
    focused: Id,
    /// The content's viewport and how far it is scrolled.
    viewport: Option<(Rectangle, f32)>,
    offset: Option<f32>,
}

impl Reveal {
    fn new(dialog: &SettingsDialog) -> Self {
        Self {
            content: dialog.content_id.clone(),
            focused: dialog.focused_id.clone(),
            viewport: None,
            offset: None,
        }
    }
}

impl Operation for Reveal {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        _content_bounds: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        if id == Some(&self.content) {
            self.viewport = Some((bounds, translation.y));
        }
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        // Only controls inside the content carry the id; the viewport
        // comes first in the layout.
        if id == Some(&self.focused)
            && let Some((viewport, scrolled)) = self.viewport
        {
            self.offset = reveal_offset(viewport, scrolled, bounds);
        }
    }

    fn finish(&self) -> Outcome<()> {
        match self.offset {
            Some(y) => Outcome::Chain(Box::new(operation::scrollable::scroll_to(
                self.content.clone(),
                AbsoluteOffset {
                    x: None,
                    y: Some(y),
                },
            ))),
            None => Outcome::None,
        }
    }
}

/// How far to scroll content shown in `viewport` and scrolled by
/// `scrolled` so that `target` (laid out as if not scrolled) shows whole
/// with a margin; `None` if it already does. The top wins if it does not
/// fit.
fn reveal_offset(viewport: Rectangle, scrolled: f32, target: Rectangle) -> Option<f32> {
    let top = target.y - viewport.y - REVEAL_MARGIN;
    let bottom = target.y - viewport.y + target.height + REVEAL_MARGIN;
    if top < scrolled {
        Some(top.max(0.0))
    } else if bottom > scrolled + viewport.height {
        Some(bottom - viewport.height)
    } else {
        None
    }
}

fn event(event: SettingsEvent) -> WindowEvent {
    WindowEvent::Settings(event)
}

/// One change of one key.
fn change(key: &'static str, value: impl Into<String>) -> SettingsEvent {
    SettingsEvent::Change(vec![(key, Some(value.into()))])
}

/// A TOML string.
fn quoted(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Segments for the setting `key`: each value with its label and TOML
/// value.
fn segments<T: PartialEq>(
    key: &'static str,
    choices: &[(T, &'static str, String)],
    current: T,
) -> Control<'static> {
    Control::Segments {
        current: choices
            .iter()
            .position(|(value, ..)| *value == current)
            .unwrap_or(0),
        choices: choices
            .iter()
            .map(|(_, label, toml)| (*label, change(key, toml.as_str())))
            .collect(),
    }
}

fn switch(key: &'static str, on: bool) -> Control<'static> {
    Control::Switch {
        on,
        toggle: change(key, (!on).to_string()),
    }
}

fn navigation<'a>(chosen: Section, focused: bool, look: Look) -> Element<'a, WindowEvent> {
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
        .style(move |_, status| look.flat_button(status, 8.0, on, on && focused))
        .into()
    });
    Column::with_children(entries).spacing(2).into()
}

fn footer<'a>(edit_focused: bool, done_focused: bool, look: Look) -> Element<'a, WindowEvent> {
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
    row![
        muted("Saved to settings.toml at once.", look),
        Space::new().width(Length::Fill),
        ring(edit.into(), edit_focused, 9.0, None, look),
        ring(done.into(), done_focused, 9.0, None, look),
    ]
    .align_y(Alignment::Center)
    .into()
}

/// The focus ring around a control, transparent while it has no focus so
/// that nothing moves when the focus comes. With `id`, the focused control
/// can be found to scroll to it.
fn ring<'a>(
    control: Element<'a, WindowEvent>,
    focused: bool,
    radius: f32,
    id: Option<&Id>,
    look: Look,
) -> Element<'a, WindowEvent> {
    let ring = container(control)
        .padding(look::FOCUS_RING_PADDING)
        .style(move |_| look.focus_ring(focused, radius + look::FOCUS_RING_PADDING));
    match id {
        Some(id) if focused => ring.id(id.clone()).into(),
        _ => ring.into(),
    }
}

/// The lines of a section; `focus` counts the controls from 1, as the
/// stops of the dialog do.
fn section_view<'a>(
    lines: Vec<Line<'a>>,
    focus: Option<Focus>,
    focused_id: &Id,
    look: Look,
) -> Element<'a, WindowEvent> {
    let mut stop = 0;
    let mut next_focus = || {
        stop += 1;
        focus
            .filter(|focus| focus.stop == stop)
            .map(|focus| focus.card)
    };
    let mut column = Column::new().spacing(14);
    for line in lines {
        column = column.push(match line {
            Line::Heading(name) => heading(name, look),
            Line::Gap(height) => Space::new().height(height).into(),
            Line::Note(note) => muted(note, look).wrapping(text::Wrapping::Word).into(),
            Line::Setting {
                name,
                hint,
                controls,
            } => {
                let controls = controls
                    .into_iter()
                    .map(|control| control_view(control, next_focus(), focused_id, look));
                let controls = Row::with_children(controls)
                    .spacing(10.0 - 2.0 * look::FOCUS_RING_PADDING)
                    .align_y(Alignment::Center);
                setting(name, hint, controls.into(), look)
            }
            Line::Wide(control) => control_view(control, next_focus(), focused_id, look),
        });
    }
    column.into()
}

/// A control in its focus ring; `focus` holds the focused card of a grid
/// if the control has the focus.
fn control_view<'a>(
    control: Control<'a>,
    focus: Option<usize>,
    focused_id: &Id,
    look: Look,
) -> Element<'a, WindowEvent> {
    let (element, radius) = match control {
        Control::Themes(cards) => return theme_grid(cards, focus, focused_id, look),
        Control::Segments { choices, current } => (segmented(choices, current, look), 10.0),
        Control::Switch { on, toggle } => (toggle_switch(on, toggle, look), 11.0),
        Control::Stepper {
            value,
            smaller,
            larger,
        } => (stepper(value, smaller, larger, look), 8.0),
        Control::Font { choices, current } => (font_choice(choices, current, look), 8.0),
        Control::Button { label, press } => (small_button(label, press, look), 7.0),
    };
    ring(element, focus.is_some(), radius, Some(focused_id), look)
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
        .spacing(16.0 - look::FOCUS_RING_PADDING)
        .align_y(Alignment::Center)
        .into()
}

/// Choices side by side; the current one is filled like a switched-on
/// ribbon button.
fn segmented<'a>(
    choices: Vec<(&'static str, SettingsEvent)>,
    current: usize,
    look: Look,
) -> Element<'a, WindowEvent> {
    let buttons = choices
        .into_iter()
        .enumerate()
        .map(|(index, (name, change))| {
            let on = index == current;
            button(
                text(name)
                    .font(look.weight(if on { Weight::Semibold } else { Weight::Normal }))
                    .size(look::TEXT_SMALL_BUTTON)
                    .wrapping(text::Wrapping::None),
            )
            .padding([7, 12])
            .on_press(event(change))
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

fn toggle_switch<'a>(on: bool, toggle: SettingsEvent, look: Look) -> Element<'a, WindowEvent> {
    toggler(on)
        .on_toggle(move |_| event(toggle.clone()))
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

fn small_button<'a>(
    label: &'static str,
    press: SettingsEvent,
    look: Look,
) -> Element<'a, WindowEvent> {
    button(text(label).font(look.font).size(look::TEXT_STATUS))
        .padding([6, 10])
        .on_press(event(press))
        .style(move |_, status| look.flat_button(status, 7.0, false, false))
        .into()
}

fn appearance<'a>(dialog: &'a SettingsDialog, settings: &Settings) -> Vec<Line<'a>> {
    let mut lines = vec![
        Line::Heading("Theme"),
        Line::Wide(Control::Themes(own_theme_cards(dialog, settings))),
        Line::Note("Like the system: light or dark as the system is set."),
        Line::Gap(6.0),
        Line::Setting {
            name: "Tabs",
            hint: None,
            controls: vec![segments(
                "tab_position",
                &[
                    (TabPosition::Top, "Top", quoted("top")),
                    (TabPosition::Left, "Left", quoted("left")),
                    (TabPosition::Right, "Right", quoted("right")),
                ],
                settings.tab_position,
            )],
        },
        Line::Setting {
            name: "Font",
            hint: None,
            controls: vec![font_control(dialog, settings)],
        },
        Line::Setting {
            name: "Font size",
            hint: Some("At 100 % zoom."),
            controls: font_size(settings),
        },
        Line::Setting {
            name: "Zoom step",
            hint: Some("Ctrl+Plus and Ctrl+Minus."),
            controls: vec![zoom_step(settings)],
        },
        Line::Gap(4.0),
        Line::Heading("More themes"),
        Line::Wide(Control::Themes(theme_cards(
            dialog,
            settings,
            ThemeOrigin::Ported,
        ))),
    ];
    // "Your themes" only when the themes folder has theme files.
    let files = theme_cards(dialog, settings, ThemeOrigin::File);
    if !files.is_empty() {
        lines.extend([
            Line::Gap(4.0),
            Line::Heading("Your themes"),
            Line::Wide(Control::Themes(files)),
        ]);
    }
    lines
}

/// Strax's own themes and "Like the system".
fn own_theme_cards<'a>(dialog: &'a SettingsDialog, settings: &Settings) -> Vec<Card<'a>> {
    let mut cards = theme_cards(dialog, settings, ThemeOrigin::Strax);
    let entry = |name: &str| dialog.themes.iter().find(|theme| theme.name == name);
    if let (Some(light), Some(dark)) = (entry("light"), entry("dark")) {
        cards.push(Card {
            label: "Like the system",
            previews: vec![light.preview, dark.preview],
            chosen: follows_system(settings),
            choose: SettingsEvent::Change(vec![
                ("theme_light", Some(quoted("light"))),
                ("theme_dark", Some(quoted("dark"))),
            ]),
        });
    }
    cards
}

/// The cards of the themes from `origin`.
fn theme_cards<'a>(
    dialog: &'a SettingsDialog,
    settings: &Settings,
    origin: ThemeOrigin,
) -> Vec<Card<'a>> {
    let system = follows_system(settings);
    dialog
        .themes
        .iter()
        .filter(|theme| theme.origin == origin)
        .map(|theme| Card {
            label: &theme.label,
            previews: vec![theme.preview],
            chosen: !system && settings.theme == theme.name,
            choose: theme_change(&theme.name),
        })
        .collect()
}

/// The cards in rows; `focus` is the focused card, if the grid has the
/// focus.
fn theme_grid<'a>(
    cards: Vec<Card<'a>>,
    focus: Option<usize>,
    focused_id: &Id,
    look: Look,
) -> Element<'a, WindowEvent> {
    let cards: Vec<Element<'a, WindowEvent>> = cards
        .into_iter()
        .enumerate()
        .map(|(index, card)| {
            let focused = focus == Some(index);
            ring(
                theme_card(card, look),
                focused,
                10.0,
                Some(focused_id),
                look,
            )
        })
        .collect();
    let mut rows = Column::new().spacing(THEME_CARD_GAP);
    let mut cards = cards.into_iter().peekable();
    while cards.peek().is_some() {
        let line: Vec<_> = cards.by_ref().take(THEMES_PER_ROW).collect();
        rows = rows.push(Row::with_children(line).spacing(THEME_CARD_GAP));
    }
    rows.into()
}

/// Whether `name` comes with Strax; a file of that name changes it.
fn is_builtin(name: &str) -> bool {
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
fn theme_card<'a>(card: Card<'a>, look: Look) -> Element<'a, WindowEvent> {
    let count = card.previews.len();
    let pictures = card.previews.iter().enumerate().map(|(index, &preview)| {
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
    let chosen = card.chosen;
    button(
        column![
            picture,
            text(card.label)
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
    .on_press(event(card.choose))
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

fn font_change(choice: &FontChoice) -> SettingsEvent {
    SettingsEvent::Change(vec![("font_family", choice.0.as_deref().map(quoted))])
}

/// The bundled font, the system's monospaced families, and the font of the
/// settings if the system does not list it.
fn font_control<'a>(dialog: &SettingsDialog, settings: &Settings) -> Control<'a> {
    let mut choices = vec![FontChoice(None)];
    choices.extend(dialog.fonts.iter().cloned().map(Some).map(FontChoice));
    if let Some(current) = &settings.font_family
        && !dialog.fonts.contains(current)
    {
        choices.push(FontChoice(Some(current.clone())));
    }
    let current = choices
        .iter()
        .position(|choice| choice.0 == settings.font_family)
        .unwrap_or(0);
    Control::Font { choices, current }
}

fn font_choice<'a>(
    choices: Vec<FontChoice>,
    current: usize,
    look: Look,
) -> Element<'a, WindowEvent> {
    let selected = choices.get(current).cloned();
    pick_list(choices, selected, |choice: FontChoice| {
        event(font_change(&choice))
    })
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

/// Minus and plus, and "Default" while the settings set a size.
fn font_size(settings: &Settings) -> Vec<Control<'static>> {
    let size = settings.font_size.unwrap_or(DEFAULT_FONT_SIZE);
    let to = |size: f32| change("font_size", format!("{size:.1}"));
    let mut controls = vec![Control::Stepper {
        value: format!("{size:.1} px"),
        smaller: (size - FONT_SIZE_STEP >= *FONT_SIZES.start()).then(|| to(size - FONT_SIZE_STEP)),
        larger: (size + FONT_SIZE_STEP <= *FONT_SIZES.end()).then(|| to(size + FONT_SIZE_STEP)),
    }];
    if settings.font_size.is_some() {
        controls.push(Control::Button {
            label: "Default",
            press: SettingsEvent::Change(vec![("font_size", None)]),
        });
    }
    controls
}

const ZOOM_STEP_STEP: u16 = 5;
const ZOOM_STEPS: std::ops::RangeInclusive<u16> = 1..=100;

fn zoom_step(settings: &Settings) -> Control<'static> {
    let step = settings.zoom_step;
    let to = |step: u16| change("zoom_step", step.to_string());
    Control::Stepper {
        value: format!("{step} %"),
        smaller: (step > *ZOOM_STEPS.start())
            .then(|| to(step.saturating_sub(ZOOM_STEP_STEP).max(*ZOOM_STEPS.start()))),
        larger: (step < *ZOOM_STEPS.end())
            .then(|| to((step + ZOOM_STEP_STEP).min(*ZOOM_STEPS.end()))),
    }
}

const TAB_WIDTHS: std::ops::RangeInclusive<usize> = 1..=16;

fn editor_options(settings: &Settings) -> Vec<Line<'static>> {
    let width = settings.tab_width;
    let to_width = |width: usize| change("tab_width", width.to_string());
    vec![
        Line::Heading("Show"),
        Line::Setting {
            name: "Whitespace",
            hint: Some("Spaces and tabs as · and →."),
            controls: vec![segments(
                "show_invisibles",
                &[
                    (Invisibles::None, "Never", quoted("none")),
                    (Invisibles::Selection, "Selected", quoted("selection")),
                    (Invisibles::Trailing, "Line ends", quoted("trailing")),
                    (Invisibles::All, "Always", quoted("all")),
                ],
                settings.show_invisibles,
            )],
        },
        Line::Setting {
            name: "Line endings",
            hint: Some("LF, CRLF or CR at the end of every line."),
            controls: vec![switch("show_line_endings", settings.show_line_endings)],
        },
        Line::Gap(4.0),
        Line::Heading("Typing"),
        Line::Setting {
            name: "Close brackets",
            hint: Some("Brackets and quotes."),
            controls: vec![switch("auto_close", settings.auto_close)],
        },
        Line::Setting {
            name: "Close tags",
            hint: Some("In HTML and XML."),
            controls: vec![switch("auto_close_tags", settings.auto_close_tags)],
        },
        Line::Gap(4.0),
        Line::Heading("Indentation"),
        Line::Setting {
            name: "Indent with",
            hint: None,
            controls: vec![segments(
                "insert_spaces",
                &[
                    (true, "Spaces", true.to_string()),
                    (false, "Tabs", false.to_string()),
                ],
                settings.insert_spaces,
            )],
        },
        Line::Setting {
            name: "Tab width",
            hint: None,
            controls: vec![Control::Stepper {
                value: format!("{width}"),
                smaller: (width > *TAB_WIDTHS.start()).then(|| to_width(width - 1)),
                larger: (width < *TAB_WIDTHS.end()).then(|| to_width(width + 1)),
            }],
        },
        Line::Setting {
            name: "Detect indentation",
            hint: Some("Use what a file already has."),
            controls: vec![switch("detect_indentation", settings.detect_indentation)],
        },
        Line::Setting {
            name: "New files end lines with",
            hint: Some("Auto: CRLF on Windows, LF elsewhere."),
            controls: vec![segments(
                "default_eol",
                &[
                    (DefaultEol::Auto, "Auto", quoted("auto")),
                    (DefaultEol::Lf, "LF", quoted("lf")),
                    (DefaultEol::CrLf, "CRLF", quoted("crlf")),
                    (DefaultEol::Cr, "CR", quoted("cr")),
                ],
                settings.default_eol,
            )],
        },
    ]
}

fn start_options(settings: &Settings) -> Vec<Line<'static>> {
    vec![
        Line::Heading("Start"),
        Line::Setting {
            name: "Reopen the last tabs",
            hint: None,
            controls: vec![switch("restore_session", settings.restore_session)],
        },
        Line::Setting {
            name: "One running Strax",
            hint: Some("Another start hands its files to the open window."),
            controls: vec![switch("single_instance", settings.single_instance)],
        },
        Line::Gap(4.0),
        Line::Heading("Display"),
        Line::Setting {
            name: "Drawing",
            hint: Some("At the next start. Auto: software on Linux and in remote sessions."),
            controls: vec![segments(
                "renderer",
                &[
                    (RendererChoice::Auto, "Auto", quoted("auto")),
                    (RendererChoice::Gpu, "GPU", quoted("gpu")),
                    (RendererChoice::Software, "Software", quoted("software")),
                ],
                settings.renderer,
            )],
        },
        Line::Setting {
            name: "Remote mode",
            hint: Some("No animations, shadows or blinking. Auto: on in remote sessions and VMs."),
            controls: vec![segments(
                "remote_mode",
                &[
                    (RemoteMode::Auto, "Auto", quoted("auto")),
                    (RemoteMode::On, "On", quoted("on")),
                    (RemoteMode::Off, "Off", quoted("off")),
                ],
                settings.remote_mode,
            )],
        },
    ]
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
            label: name.clone(),
            origin: ThemeOrigin::File,
            name,
        });
    }
    entries
}

fn builtin_label(name: &str) -> &str {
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

#[cfg(test)]
mod tests {
    use iced::keyboard::Modifiers;

    use super::*;

    const TAB: Key = Key::Tab { backward: false };

    fn dialog(section: Section) -> SettingsDialog {
        let mut dialog = SettingsDialog::new(
            theme_entries(None),
            vec!["Cascadia Code".into(), "Fira Code".into()],
        );
        dialog.section = section;
        dialog
    }

    fn controls(dialog: &SettingsDialog, settings: &Settings) -> usize {
        dialog
            .lines(settings)
            .iter()
            .map(|line| line.controls().len())
            .sum()
    }

    /// The dialog with the focus on the first control of setting `name`.
    fn focused_on(section: Section, settings: &Settings, name: &str) -> SettingsDialog {
        let mut dialog = dialog(section);
        let mut stop = 1;
        for line in dialog.lines(settings) {
            if matches!(line, Line::Setting { name: found, .. } if found == name) {
                dialog.focus = Focus { stop, card: 0 };
                return dialog;
            }
            stop += line.controls().len();
        }
        panic!("no setting {name}");
    }

    fn writes(key: &'static str, value: &str) -> Reaction {
        Reaction::Change(change(key, value))
    }

    fn pressed(key: KeyCode, modifiers: Modifiers) -> KeyInput {
        KeyInput {
            key,
            latin: None,
            modifiers,
            pressed: true,
            captured: false,
        }
    }

    #[test]
    fn every_setting_of_each_section_has_a_control() {
        let settings = Settings::default();
        let counts = Section::ALL.map(|section| controls(&dialog(section), &settings));
        // Appearance: own themes, tabs, font, font size, zoom step, more
        // themes; Editor: eight settings; Start and system: four.
        assert_eq!(counts, [6, 8, 4]);
    }

    #[test]
    fn tab_visits_the_sections_every_control_and_the_buttons_then_wraps() {
        let settings = Settings::default();
        for section in Section::ALL {
            let mut dialog = dialog(section);
            let last = controls(&dialog, &settings) + 2;
            let mut visited = Vec::new();
            for _ in 0..=last {
                let Reaction::Focus(focus) = dialog.react(&settings, TAB) else {
                    panic!("Tab does not move the focus in {section:?}");
                };
                dialog.focus = focus;
                visited.push(focus.stop);
            }
            let expected: Vec<usize> = (1..=last).chain([0]).collect();
            assert_eq!(visited, expected, "{section:?}");
        }
    }

    #[test]
    fn arrows_in_the_section_list_switch_sections_around_the_ends() {
        let settings = Settings::default();
        let dialog = dialog(Section::Appearance);
        assert_eq!(
            dialog.react(&settings, Key::Down),
            Reaction::Change(SettingsEvent::Section(Section::Editor))
        );
        assert_eq!(
            dialog.react(&settings, Key::Up),
            Reaction::Change(SettingsEvent::Section(Section::Start))
        );
    }

    #[test]
    fn space_on_a_switch_writes_the_opposite_value() {
        let settings = Settings::default();
        let dialog = focused_on(Section::Editor, &settings, "Line endings");
        assert_eq!(
            dialog.react(&settings, Key::Press),
            writes("show_line_endings", "true")
        );
    }

    #[test]
    fn arrows_on_segments_write_the_neighbouring_value() {
        let settings = Settings::default();
        let dialog = focused_on(Section::Appearance, &settings, "Tabs");
        assert_eq!(
            dialog.react(&settings, Key::Right),
            writes("tab_position", "\"left\"")
        );
        assert_eq!(
            dialog.react(&settings, Key::Left),
            writes("tab_position", "\"right\""),
            "around the start"
        );
    }

    #[test]
    fn arrows_step_a_number_until_the_end_of_its_range() {
        let settings = Settings {
            tab_width: 16,
            ..Settings::default()
        };
        let dialog = focused_on(Section::Editor, &settings, "Tab width");
        assert_eq!(dialog.react(&settings, Key::Right), Reaction::Nothing);
        assert_eq!(
            dialog.react(&settings, Key::Left),
            writes("tab_width", "15")
        );
    }

    #[test]
    fn a_letter_chooses_the_next_font_starting_with_it() {
        let settings = Settings::default();
        let dialog = focused_on(Section::Appearance, &settings, "Font");
        assert_eq!(
            dialog.react(&settings, Key::Letter('f')),
            writes("font_family", "\"Fira Code\"")
        );
    }

    #[test]
    fn home_in_the_font_list_goes_back_to_the_bundled_font() {
        let settings = Settings {
            font_family: Some("Fira Code".into()),
            ..Settings::default()
        };
        let dialog = focused_on(Section::Appearance, &settings, "Font");
        assert_eq!(
            dialog.react(&settings, Key::Home),
            Reaction::Change(SettingsEvent::Change(vec![("font_family", None)]))
        );
    }

    #[test]
    fn the_default_button_follows_a_set_font_size() {
        let settings = Settings {
            font_size: Some(18.0),
            ..Settings::default()
        };
        let mut dialog = focused_on(Section::Appearance, &settings, "Font size");
        dialog.focus.stop += 1;
        assert_eq!(
            dialog.react(&settings, Key::Press),
            Reaction::Change(SettingsEvent::Change(vec![("font_size", None)]))
        );
    }

    #[test]
    fn enter_on_a_theme_card_chooses_its_theme() {
        let settings = Settings::default();
        let mut dialog = dialog(Section::Appearance);
        // The first control: light, dark, high contrast, like the system.
        dialog.focus = Focus { stop: 1, card: 2 };
        assert_eq!(
            dialog.react(&settings, Key::Press),
            Reaction::Change(theme_change("high-contrast"))
        );
    }

    #[test]
    fn tab_into_the_theme_cards_lands_on_the_chosen_theme() {
        let settings = Settings::default();
        let dialog = dialog(Section::Appearance);
        assert_eq!(
            dialog.react(&settings, TAB),
            Reaction::Focus(Focus { stop: 1, card: 1 }),
            "dark"
        );
    }

    #[test]
    fn enter_on_the_buttons_opens_the_file_or_closes() {
        let settings = Settings::default();
        let mut dialog = dialog(Section::Start);
        let last = controls(&dialog, &settings) + 2;
        dialog.focus.stop = last - 1;
        assert_eq!(
            dialog.react(&settings, Key::Press),
            Reaction::Change(SettingsEvent::EditFile)
        );
        dialog.focus.stop = last;
        assert_eq!(
            dialog.react(&settings, Key::Press),
            Reaction::Change(SettingsEvent::Close)
        );
    }

    #[test]
    fn ctrl_page_keys_and_ctrl_tab_switch_sections() {
        let ctrl = Modifiers::CTRL;
        let page_down = pressed(KeyCode::Named(Named::PageDown), ctrl);
        let page_up = pressed(KeyCode::Named(Named::PageUp), ctrl);
        let back_tab = pressed(KeyCode::Named(Named::Tab), ctrl | Modifiers::SHIFT);
        assert_eq!(
            dialog_input(&page_down),
            Some(DialogInput::Section { backward: false })
        );
        assert_eq!(
            dialog_input(&page_up),
            Some(DialogInput::Section { backward: true })
        );
        assert_eq!(
            dialog_input(&back_tab),
            Some(DialogInput::Section { backward: true })
        );
    }

    #[test]
    fn space_and_enter_press() {
        let plain = Modifiers::empty();
        for key in [
            KeyCode::Named(Named::Space),
            KeyCode::Named(Named::Enter),
            KeyCode::Character(" ".into()),
        ] {
            assert_eq!(
                dialog_input(&pressed(key, plain)),
                Some(DialogInput::Key(Key::Press))
            );
        }
    }

    #[test]
    fn shortcuts_with_alt_are_not_for_the_dialog() {
        let input = pressed(KeyCode::Character("f".into()), Modifiers::ALT);
        assert_eq!(dialog_input(&input), None);
    }

    fn rectangle(y: f32, height: f32) -> Rectangle {
        Rectangle {
            x: 0.0,
            y,
            width: 100.0,
            height,
        }
    }

    #[test]
    fn a_control_below_the_viewport_scrolls_up_to_its_bottom() {
        let viewport = rectangle(100.0, 300.0);
        assert_eq!(
            reveal_offset(viewport, 0.0, rectangle(450.0, 40.0)),
            Some(450.0 - 100.0 + 40.0 + REVEAL_MARGIN - 300.0)
        );
    }

    #[test]
    fn a_control_above_the_viewport_scrolls_down_to_its_top() {
        let viewport = rectangle(100.0, 300.0);
        assert_eq!(
            reveal_offset(viewport, 200.0, rectangle(150.0, 40.0)),
            Some(150.0 - 100.0 - REVEAL_MARGIN)
        );
    }

    #[test]
    fn a_control_in_view_does_not_scroll() {
        let viewport = rectangle(100.0, 300.0);
        assert_eq!(reveal_offset(viewport, 0.0, rectangle(200.0, 40.0)), None);
    }

    #[test]
    fn a_control_at_the_top_scrolls_no_further_than_the_start() {
        let viewport = rectangle(100.0, 300.0);
        assert_eq!(
            reveal_offset(viewport, 20.0, rectangle(105.0, 40.0)),
            Some(0.0)
        );
    }
}
