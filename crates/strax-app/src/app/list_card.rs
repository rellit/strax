//! What the file tree, quick open and find in files have in common
//! (docs/DESIGN.md, "Ordner"): rows of 32 pixels that are flat until
//! hovered, the selected row in `accent.soft`, matched characters in
//! `accent.strong` and underlined, a thin marker of where the shown rows
//! are in the list, and the card of the search bar for quick open and find
//! in files.

use iced::widget::text::Span;
use iced::widget::{Column, Space, button, container, mouse_area, rich_text, span, text};
use iced::{Border, Color, Element, Font, Length, mouse};

use super::look::{self, Look};
use crate::search_bar;

/// The height of a row in all three lists.
pub const ROW_HEIGHT: f32 = 32.0;
/// Distance of the cards from the edges of the editor, as the search bar.
pub const MARGIN: f32 = 12.0;
pub const CARD_PADDING: f32 = 8.0;
const CARD_RADIUS: f32 = 14.0;
const ROW_RADIUS: f32 = 8.0;
/// The width of the marker of the shown rows.
const MARKER_WIDTH: f32 = 3.0;

/// How a row is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowLook {
    Plain,
    /// The selected row of the list with the keyboard focus.
    Selected,
    /// The selected row of a list without the focus.
    SelectedQuiet,
}

/// The card of quick open and find in files: the colours, border and
/// shadow of the search bar.
pub fn card_style(look: Look) -> container::Style {
    look.card(look.chrome, CARD_RADIUS, look.popup_shadow())
}

/// The look of the search bar's field and buttons for these cards.
pub fn field_look(look: Look, ui: strax_core::UiColors) -> search_bar::Look {
    search_bar::Look {
        ui,
        font: look.font,
        shadow: look.popup_shadow(),
    }
}

/// A row of a list: the whole width is the click area.
pub fn row<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    row_look: RowLook,
    on_press: Message,
    look: Look,
) -> Element<'a, Message> {
    button(
        container(content)
            .height(Length::Fill)
            .align_y(iced::Alignment::Center)
            .clip(true),
    )
    .width(Length::Fill)
    .height(ROW_HEIGHT)
    .padding([0, 8])
    .on_press(on_press)
    .style(move |_, status| {
        let mut style = look.flat_button(status, ROW_RADIUS, false, false);
        style.text_color = look.text;
        match row_look {
            RowLook::Selected => style.background = Some(look.accent_soft.into()),
            RowLook::SelectedQuiet => style.background = Some(look.tab_hover.into()),
            RowLook::Plain => {}
        }
        style
    })
    .into()
}

/// `text` with the characters at `marks` (character indices) in
/// `accent.strong` and underlined.
pub fn marked<'a, Message: 'a>(
    text: &'a str,
    marks: &[usize],
    font: Font,
    size: f32,
    color: Color,
    look: Look,
) -> Element<'a, Message> {
    let spans: Vec<Span<'a, (), Font>> = strax_app::quick_open::marked_runs(text, marks)
        .into_iter()
        .map(|(part, marked)| {
            if marked {
                // Colour and underline, not weight: cosmic-text 0.15 shapes
                // an ASCII word in one run with the font of its first
                // letter, so a bold letter inside a word would make the
                // rest of the word bold, or none of it.
                span(part)
                    .font(font)
                    .color(look.accent_strong)
                    .underline(true)
            } else {
                span(part).font(font).color(color)
            }
        })
        .collect();
    rich_text(spans)
        .size(size)
        .wrapping(text::Wrapping::None)
        .into()
}

/// A muted line of text, for "Reading …", "No matches" and the like.
pub fn note<'a, Message: 'a>(
    content: impl text::IntoFragment<'a>,
    look: Look,
) -> Element<'a, Message> {
    container(
        text(content)
            .font(look.font)
            .size(look::TEXT_STATUS)
            .color(look.text_muted),
    )
    .padding([6, 8])
    .into()
}

/// `content`, scrolled by the mouse wheel in whole rows.
pub fn wheel<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    on_scroll: impl Fn(isize) -> Message + 'a,
) -> Element<'a, Message> {
    mouse_area(content)
        .on_scroll(move |delta| on_scroll(wheel_rows(delta)))
        .into()
}

/// Rows to scroll for a turn of the wheel: three per notch, as the editor.
fn wheel_rows(delta: mouse::ScrollDelta) -> isize {
    let rows = match delta {
        mouse::ScrollDelta::Lines { y, .. } => -y * 3.0,
        mouse::ScrollDelta::Pixels { y, .. } => -y / ROW_HEIGHT,
    };
    if rows.abs() < 1.0 {
        rows.signum() as isize
    } else {
        rows.round() as isize
    }
}

/// A thin bar beside a list that shows where the shown rows are; nothing
/// when the whole list is shown.
pub fn position_marker<'a, Message: 'a>(
    shown: std::ops::Range<usize>,
    total: usize,
    look: Look,
) -> Element<'a, Message> {
    if shown.len() >= total || total == 0 {
        return Space::new().width(MARKER_WIDTH).into();
    }
    // Portions are 16-bit; long lists are scaled down.
    let scale = |rows: usize| ((rows as f64 / total as f64) * 1000.0).round().max(1.0) as u16;
    let thumb = container(Space::new())
        .width(MARKER_WIDTH)
        .height(Length::FillPortion(scale(shown.len())))
        .style(move |_| container::Style {
            background: Some(look.border.into()),
            border: Border::default().rounded(MARKER_WIDTH / 2.0),
            ..container::Style::default()
        });
    let mut marker = Column::new().width(MARKER_WIDTH).height(Length::Fill);
    if shown.start > 0 {
        marker = marker.push(Space::new().height(Length::FillPortion(scale(shown.start))));
    }
    marker = marker.push(thumb);
    if shown.end < total {
        marker = marker.push(Space::new().height(Length::FillPortion(scale(total - shown.end))));
    }
    marker.into()
}
