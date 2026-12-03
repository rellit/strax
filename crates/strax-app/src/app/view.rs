//! What a window shows: a plain tab strip (the designed tab bar follows in
//! M10), the editor, and a question over it when one is open.

use iced::widget::{Row, Stack, button, center, column, container, opaque, row, scrollable, text};
use iced::{Background, Border, Color, Element, Font, Length, Theme, alignment, window};

use strax_app::tabs::TabId;

use super::workspace::{Content, Prompt, Tab, Window};
use super::{App, Message, WindowEvent};
use crate::editor::Editor;
use crate::search_bar::{self, SearchBar};
use crate::theme::EditorTheme;

const STRIP_HEIGHT: f32 = 34.0;
const STRIP_TEXT: f32 = 13.0;

/// Colours and font of the window chrome, taken from the editor theme.
#[derive(Debug, Clone, Copy)]
struct Look {
    font: Font,
    strip: Color,
    active: Color,
    text: Color,
    quiet: Color,
    accent: Color,
    hover: Color,
}

impl Look {
    fn new(theme: &EditorTheme, font: Font) -> Self {
        Self {
            font,
            strip: theme.current_line,
            active: theme.background,
            text: theme.foreground,
            quiet: theme.line_number,
            accent: theme.cursor,
            hover: theme.selection,
        }
    }
}

impl App {
    pub fn view(&self, id: window::Id) -> Element<'_, Message> {
        let Some(window) = self.window(id) else {
            return text("").into();
        };
        let look = Look::new(
            &self.theme,
            Font::with_name(self.interface_family.unwrap_or(crate::fonts::EDITOR_FAMILY)),
        );
        let active = window.active();
        let unavailable = active.and_then(|tab| match &tab.content {
            Content::Unavailable(reason) => Some(reason.as_str()),
            _ => None,
        });
        let notice = unavailable
            .or_else(|| active.and_then(|tab| tab.notice.as_deref()))
            .or(self.notice.as_deref())
            .or(self.settings_notice.as_deref());
        let view = active.map_or(&self.empty_view, |tab| &tab.view);
        let search = self.searches.get(&id);
        // The cursor line stays below the search bar.
        let inset = search.map_or(0.0, |bar| {
            (bar.bottom() + 4.0 - self.theme.padding_top).max(0.0)
        });
        let editor = Editor::new(active.and_then(Tab::document), view, notice, &self.theme)
            .interactive(window.prompt.is_none())
            .probe(&window.probe)
            .invisibles(self.invisibles())
            .remote(self.remote())
            .find(search.and_then(SearchBar::find_marks))
            .highlights(active.and_then(|tab| tab.syntax.highlights.as_ref()))
            .top_inset(inset);
        // The editor stays the first child whether or not the bar is open,
        // so its state survives.
        let mut editor = Stack::new().push(Element::from(editor).map(WindowEvent::Editor));
        if let Some(bar) = search {
            let bar_look = search_bar::Look {
                ui: self.theme.source.ui,
                font: look.font,
                remote: self.remote(),
            };
            editor = editor.push(bar.view(bar_look).map(WindowEvent::Search));
        }
        let strip = if self.fonts_ready {
            tab_strip(window, look)
        } else {
            // Nothing to shape before the fonts are there.
            strip_container(Row::new().into(), look)
        };
        // The editor keeps its place in the tree whether or not a question
        // is open, so its shaped lines survive.
        let mut layers = Stack::new().push(column![strip, editor]);
        if let Some(prompt) = &window.prompt {
            layers = layers.push(question(prompt, look));
        }
        Element::from(layers).map(move |event| Message::Window(id, event))
    }
}

fn tab_strip(window: &Window, look: Look) -> Element<'_, WindowEvent> {
    let active = window.tabs.active_id();
    let tabs = window
        .tabs
        .iter()
        .map(|(id, tab)| tab_button(id, tab, Some(id) == active, look));
    let strip = scrollable(Row::with_children(tabs).height(Length::Fill)).direction(
        scrollable::Direction::Horizontal(scrollable::Scrollbar::new().width(2).scroller_width(2)),
    );
    strip_container(strip.into(), look)
}

fn strip_container(content: Element<'_, WindowEvent>, look: Look) -> Element<'_, WindowEvent> {
    container(content)
        .width(Length::Fill)
        .height(STRIP_HEIGHT)
        .style(move |_| container::Style {
            background: Some(Background::Color(look.strip)),
            ..container::Style::default()
        })
        .into()
}

/// One tab: its name, a dot for unsaved changes, and a close button.
fn tab_button(id: TabId, tab: &Tab, active: bool, look: Look) -> Element<'_, WindowEvent> {
    let color = if active { look.text } else { look.quiet };
    let mut label = row![
        text(tab.label())
            .font(look.font)
            .size(STRIP_TEXT)
            .color(color)
            .wrapping(text::Wrapping::None)
    ]
    .spacing(6)
    .align_y(alignment::Vertical::Center);
    if tab.is_dirty() {
        label = label.push(
            text("●")
                .font(look.font)
                .size(STRIP_TEXT)
                .color(look.accent),
        );
    }
    let select = button(centered(label.into()))
        .on_press(WindowEvent::SelectTab(id))
        .padding([0, 12])
        .height(Length::Fill)
        .style(move |_, status| plain_button(look, status, Color::TRANSPARENT));
    let close = button(centered(
        text("×")
            .font(look.font)
            .size(STRIP_TEXT + 2.0)
            .color(look.quiet)
            .into(),
    ))
    .on_press(WindowEvent::CloseTab(id))
    .padding([0, 8])
    .height(Length::Fill)
    .style(move |_, status| plain_button(look, status, Color::TRANSPARENT));
    let background = if active { look.active } else { look.strip };
    container(row![select, close].height(Length::Fill))
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(background)),
            ..container::Style::default()
        })
        .into()
}

/// Content in the vertical middle of the strip.
fn centered(content: Element<'_, WindowEvent>) -> Element<'_, WindowEvent> {
    container(content)
        .height(Length::Fill)
        .align_y(alignment::Vertical::Center)
        .into()
}

fn plain_button(look: Look, status: button::Status, resting: Color) -> button::Style {
    let background = match status {
        button::Status::Hovered | button::Status::Pressed => look.hover,
        button::Status::Active | button::Status::Disabled => resting,
    };
    button::Style {
        background: Some(Background::Color(background)),
        text_color: look.text,
        border: Border::default(),
        ..button::Style::default()
    }
}

/// A question over the dimmed editor; the first answer is the main one.
fn question(prompt: &Prompt, look: Look) -> Element<'_, WindowEvent> {
    let answers = prompt
        .answers()
        .iter()
        .enumerate()
        .map(|(index, &(label, answer))| {
            let main = index == 0;
            let resting = if main { look.accent } else { look.hover };
            let color = if main { look.active } else { look.text };
            button(text(label).font(look.font).size(14).color(color))
                .on_press(WindowEvent::Answer(answer))
                .padding([8, 16])
                .style(move |_: &Theme, status| {
                    let mut style = plain_button(look, status, resting);
                    if matches!(status, button::Status::Hovered | button::Status::Pressed) {
                        style.background =
                            Some(Background::Color(if main { look.text } else { look.quiet }));
                    }
                    style.border = Border::default().rounded(6);
                    style
                })
                .into()
        });
    let card = container(
        column![
            text(prompt.text.as_str())
                .font(look.font)
                .size(15)
                .color(look.text),
            Row::with_children(answers).spacing(8),
        ]
        .spacing(20),
    )
    .padding(24)
    .max_width(560)
    .style(move |_| container::Style {
        background: Some(Background::Color(look.strip)),
        border: Border::default().rounded(10).color(look.hover).width(1),
        ..container::Style::default()
    });
    opaque(center(card).style(|_| container::Style {
        background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.45))),
        ..container::Style::default()
    }))
}
