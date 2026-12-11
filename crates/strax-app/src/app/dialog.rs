//! Dialogs over the dimmed window: unsaved changes, saving that would lose
//! characters, and error messages (a broken theme, a character set that
//! cannot hold the text). Styled like the menus: a card in `ui.ribbon` with
//! the popup shadow, the main answer filled in the accent colour.

use iced::font::Weight;
use iced::widget::{Column, Row, Space, button, center, container, opaque, text};
use iced::{Alignment, Color, Element, Length};

use strax_app::locale::tr;

use super::WindowEvent;
use super::look::{self, Look};
use super::workspace::{Prompt, Question};

/// The dialog of a prompt; Enter gives the first answer, Esc cancels.
pub(super) fn dialog<'a>(prompt: &'a Prompt, look: Look) -> Element<'a, WindowEvent> {
    let title = match &prompt.question {
        Question::SaveBeforeClose => tr("Unsaved changes"),
        Question::SaveLossy { .. } => tr("Characters would be lost"),
        Question::SaveHex { .. } => tr("Unsaved bytes"),
        Question::ChangedOnDisk | Question::OverwriteChanged { .. } => tr("Changed on disk"),
        Question::Problem { title } => title.as_str(),
    };
    let answers = prompt
        .answers()
        .into_iter()
        .enumerate()
        .map(|(index, (label, answer))| {
            let main = index == 0;
            button(
                text(label)
                    .font(look.weight(Weight::Medium))
                    .size(look::TEXT_UI)
                    .wrapping(text::Wrapping::None),
            )
            .on_press(WindowEvent::Answer(answer))
            .padding([9, 18])
            .style(move |_, status| {
                if main {
                    look.accent_button(status, 9.0)
                } else {
                    look.outline_button(status, 9.0)
                }
            })
            .into()
        });
    let card = container(
        Column::new()
            .spacing(14)
            .push(
                text(title)
                    .font(look.weight(Weight::Semibold))
                    .size(17)
                    .color(look.text),
            )
            .push(
                text(prompt.text.as_str())
                    .font(look.font)
                    .size(look::TEXT_UI)
                    .color(look.text),
            )
            .push(Space::new().height(6))
            .push(
                Row::new()
                    .push(Space::new().width(Length::Fill))
                    .extend(answers)
                    .spacing(8)
                    .align_y(Alignment::Center),
            ),
    )
    .padding(24)
    .max_width(520)
    .style(move |_| look.card(look.ribbon, 14.0, look.popup_shadow()));
    let dim = if look.has_shadow() { 0.25 } else { 0.5 };
    opaque(center(card).style(move |_| container::Style {
        background: Some(Color::from_rgba(0.0, 0.0, 0.0, dim).into()),
        ..container::Style::default()
    }))
}
