//! The status bar (docs/DESIGN.md, "Statusleiste"): folder and file on the
//! left; position, language, indentation, character set, line ending and
//! zoom on the right. Every field is a flat button that opens its picker.

use iced::font::Weight;
use iced::widget::{Row, Space, button, container, row, text};
use iced::{Alignment, Border, Color, Element, Length};

use strax_app::locale::{tr, trf};
use strax_app::ribbon::UiAction;
use strax_core::{Document, Indentation};

use super::chrome::{Origin, Picker, Popup, UiEvent};
use super::look::{self, Look};
use super::menus::ending_name;
use super::ribbon_view::ui;
use super::workspace::{Tab, Window};
use super::{App, WindowEvent};
use crate::popover::{Placement, Popover};

/// The text of each field, independent of the window toolkit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fields {
    /// `Line 15, Column 9` or `3 selections`.
    pub position: String,
    pub language: String,
    /// `Spaces: 4` or `Tabs: 4`.
    pub indentation: String,
    /// `UTF-8`, `UTF-8 with BOM`, `windows-1252 (guessed)`.
    pub encoding: String,
    /// `LF`, `CRLF`, `CR` or `Mixed`.
    pub line_ending: String,
    pub mixed_line_endings: bool,
}

impl Fields {
    /// The fields for a document.
    pub fn of(document: &Document) -> Self {
        let selections = document.selections().len();
        let position = if selections > 1 {
            trf("{} selections", &[&selections])
        } else {
            let (line, column) = document.cursor_line_col();
            trf("Line {}, Column {}", &[&(line + 1), &(column + 1)])
        };
        let indentation = match document.indentation() {
            Indentation::Spaces(width) => trf("Spaces: {}", &[&width]),
            Indentation::Tabs(width) => trf("Tabs: {}", &[&width]),
        };
        let info = document.encoding();
        let mut encoding = info.encoding.name().to_string();
        if info.bom {
            encoding.push_str(tr(" with BOM"));
        }
        if info.origin.is_guess() {
            encoding.push_str(tr(" (guessed)"));
        }
        let mixed = document.line_ending_stats().is_mixed();
        Self {
            position,
            language: document.language().name().to_string(),
            indentation,
            encoding,
            line_ending: if mixed {
                tr("Mixed").into()
            } else {
                ending_name(document.line_ending()).into()
            },
            mixed_line_endings: mixed,
        }
    }
}

impl App {
    pub(super) fn status_bar<'a>(
        &'a self,
        window: &'a Window,
        look: Look,
    ) -> Element<'a, WindowEvent> {
        // In a comparison the focused side.
        let tab = self.focused_tab_in(window);
        let file = tab.map(|tab| {
            let folder = self
                .folder_label(tab, false)
                .map(|name| format!("{name} / "))
                .unwrap_or_default();
            row![
                text(folder)
                    .font(look.font)
                    .size(look::TEXT_STATUS)
                    .color(look.text_muted)
                    .wrapping(text::Wrapping::None),
                text(tab.label())
                    .font(look.weight(Weight::Semibold))
                    .size(look::TEXT_STATUS)
                    .color(look.text)
                    .wrapping(text::Wrapping::None),
            ]
        });
        let mut right = Row::new().spacing(2).align_y(Alignment::Center);
        if tab.is_some_and(|tab| tab.follow.is_some()) {
            let stop = ui(UiEvent::Action(UiAction::Follow));
            right = right.push(field(tr("Following").into(), Some(stop), look, Style::Chip));
        } else if tab
            .and_then(Tab::document)
            .is_some_and(Document::is_read_only)
        {
            // A click switches it off again.
            let toggle = ui(UiEvent::Action(UiAction::ReadOnly));
            right = right.push(field(
                tr("Read-only").into(),
                Some(toggle),
                look,
                Style::Warning,
            ));
        }
        if let Some(fields) = tab.and_then(Tab::document).map(Fields::of) {
            right = right
                .push(field(fields.position, None, look, Style::Plain))
                .push(self.status_field(
                    window,
                    fields.language,
                    Picker::Language,
                    look,
                    Style::Chip,
                ))
                .push(self.status_field(
                    window,
                    fields.indentation,
                    Picker::Indentation,
                    look,
                    Style::Plain,
                ))
                .push(self.status_field(
                    window,
                    fields.encoding,
                    Picker::EncodingChoice,
                    look,
                    Style::Plain,
                ))
                .push(self.status_field(
                    window,
                    fields.line_ending,
                    Picker::LineEnding,
                    look,
                    if fields.mixed_line_endings {
                        Style::Warning
                    } else {
                        Style::Plain
                    },
                ));
            if self.session.zoom_percent != 100 {
                right = right.push(self.status_field(
                    window,
                    format!("{} %", self.session.zoom_percent),
                    Picker::Zoom,
                    look,
                    Style::Plain,
                ));
            }
        }
        let bar = row![
            container(file.map_or_else(|| Element::from(Space::new()), Element::from))
                .width(Length::Fill)
                .clip(true),
            right,
        ]
        .align_y(Alignment::Center)
        .padding([0, 12]);
        let top_line = container(Space::new())
            .width(Length::Fill)
            .height(1)
            .style(move |_| look.fill(look.border));
        iced::widget::column![
            top_line,
            container(bar)
                .width(Length::Fill)
                .height(look::STATUS_HEIGHT - 1.0)
                .align_y(Alignment::Center)
                .style(move |_| look.fill(look.chrome)),
        ]
        .into()
    }

    fn status_field<'a>(
        &'a self,
        window: &'a Window,
        label: String,
        picker: Picker,
        look: Look,
        style: Style,
    ) -> Element<'a, WindowEvent> {
        let popup = Popup::Picker(picker, Origin::StatusBar);
        let open = window.chrome.popup.as_ref().is_some_and(|open| match open {
            // The character set choice leads on to the lists.
            Popup::Picker(Picker::Encoding(_), Origin::StatusBar) => {
                picker == Picker::EncodingChoice
            }
            other => *other == popup,
        });
        let content = open.then(|| match &window.chrome.popup {
            Some(Popup::Picker(shown, _)) => self.picker(window, *shown, Origin::StatusBar, look),
            _ => self.picker(window, picker, Origin::StatusBar, look),
        });
        Popover::new(field(label, Some(ui(UiEvent::Toggle(popup))), look, style))
            .popup(content)
            .placement(Placement::AboveEnd)
            .on_dismiss(ui(UiEvent::Dismiss))
            .into()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Style {
    Plain,
    /// The language stands out (DESIGN.md: `accent.soft` / `accent.strong`).
    Chip,
    /// Mixed line endings, in the orange of numbers.
    Warning,
}

fn field<'a>(
    label: String,
    event: Option<WindowEvent>,
    look: Look,
    style: Style,
) -> Element<'a, WindowEvent> {
    let color = match style {
        Style::Plain => look.text_muted,
        Style::Chip => look.accent_strong,
        Style::Warning => look.warning,
    };
    let mut button = button(
        text(label)
            .font(look.weight(if style == Style::Chip {
                Weight::Medium
            } else {
                Weight::Normal
            }))
            .size(look::TEXT_STATUS)
            .color(color)
            .wrapping(text::Wrapping::None),
    )
    .height(32)
    .padding([6, 10])
    .style(move |_, status| {
        let mut button = look.flat_button(status, 8.0, style == Style::Chip, false);
        button.text_color = color;
        if style == Style::Chip
            && matches!(status, button::Status::Hovered | button::Status::Pressed)
        {
            button.border = Border::default().rounded(8.0).color(look.accent).width(1.0);
        }
        if status == button::Status::Disabled {
            button.background = Some(Color::TRANSPARENT.into());
        }
        button
    });
    if let Some(event) = event {
        button = button.on_press(event);
    }
    button.into()
}
