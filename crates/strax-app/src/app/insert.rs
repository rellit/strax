//! Tools › Insert and Tools › Convert › Checksum (GOAL.md, M23): date and
//! time, a number sequence at every cursor, and checksums, which are
//! computed on a thread of their own so that a large file does not hold
//! up the window.

use std::thread;

use iced::futures::channel::oneshot;
use iced::widget::{Column, Row, button, column, container, row, text, text_input};
use iced::{Alignment, Element, Length, Task, window};

use strax_app::local_time;
use strax_app::locale::{tr, trf};
use strax_app::tabs::TabId;
use strax_core::{
    Checksum, Command, DateFormat, Document, NumberBase, NumberPadding, NumberSequence,
    SaveSnapshot,
};

use super::chrome::UiEvent;
use super::look::{self, Look};
use super::ribbon_view::ui;
use super::theme_editor::field_style;
use super::{App, Message, WindowEvent};

/// The fields of the number form, as typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberForm {
    pub start: String,
    pub step: String,
    pub repeat: String,
    pub base: NumberBase,
    pub padding: NumberPadding,
}

impl Default for NumberForm {
    fn default() -> Self {
        Self {
            start: "1".into(),
            step: "1".into(),
            repeat: "1".into(),
            base: NumberBase::Decimal,
            padding: NumberPadding::None,
        }
    }
}

impl NumberForm {
    /// The sequence the fields describe, if every field is a number
    /// (repeat at least 1).
    pub fn sequence(&self) -> Option<NumberSequence> {
        let repeat: usize = self.repeat.trim().parse().ok()?;
        (repeat >= 1).then_some(())?;
        Some(NumberSequence {
            start: self.start.trim().parse().ok()?,
            step: self.step.trim().parse().ok()?,
            repeat,
            base: self.base,
            padding: self.padding,
        })
    }
}

/// A text field of the number form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberField {
    Start,
    Step,
    Repeat,
}

/// What the insert tools report.
#[derive(Debug, Clone)]
pub enum InsertEvent {
    Date(DateFormat),
    Checksum(Checksum),
    /// A checksum computed on its thread, for the tab it was asked for.
    ChecksumReady {
        tab: TabId,
        result: Result<ChecksumResult, String>,
    },
    NumberField(NumberField, String),
    NumberBase(NumberBase),
    NumberPadding(NumberPadding),
    InsertNumbers,
}

impl App {
    pub(super) fn on_insert(&mut self, id: window::Id, event: InsertEvent) -> Task<Message> {
        match event {
            InsertEvent::Date(format) => {
                self.dismiss(id);
                let text = format.write(local_time::now());
                self.command(id, Command::InsertText(text))
            }
            InsertEvent::Checksum(kind) => {
                self.dismiss(id);
                self.start_checksum(id, kind)
            }
            InsertEvent::ChecksumReady { tab, result } => {
                let Some(tab) = self.tab_mut(id, tab) else {
                    return Task::none();
                };
                match result {
                    Ok(ChecksumResult { of, digest }) => {
                        tab.notice = Some(trf("{}: {} (copied)", &[&of, &digest]));
                        iced::clipboard::write(digest)
                    }
                    Err(reason) => {
                        self.problem(id, tr("No checksum"), reason);
                        Task::none()
                    }
                }
            }
            InsertEvent::NumberField(field, value) => {
                let form = &mut self.number_form;
                match field {
                    NumberField::Start => form.start = value,
                    NumberField::Step => form.step = value,
                    NumberField::Repeat => form.repeat = value,
                }
                Task::none()
            }
            InsertEvent::NumberBase(base) => {
                self.number_form.base = base;
                Task::none()
            }
            InsertEvent::NumberPadding(padding) => {
                self.number_form.padding = padding;
                Task::none()
            }
            InsertEvent::InsertNumbers => {
                let Some(sequence) = self.number_form.sequence() else {
                    return Task::none();
                };
                self.dismiss(id);
                self.command(id, Command::InsertNumbers(sequence))
            }
        }
    }

    /// Takes what the checksum is of (the selection as Copy would copy it,
    /// else what saving would write) and computes it on a thread.
    fn start_checksum(&mut self, id: window::Id, kind: Checksum) -> Task<Message> {
        let Some((_, tab)) = self.focused_tab_id(id) else {
            return Task::none();
        };
        let Some(document) = self.active_document(id) else {
            return Task::none();
        };
        let input = ChecksumInput::of(document);
        let (sender, receiver) = oneshot::channel();
        let spawned = thread::Builder::new()
            .name("checksum".into())
            .spawn(move || {
                // The receiver is gone only if the window closed meanwhile.
                let _ = sender.send(input.compute(kind));
            });
        if let Err(error) = spawned {
            self.problem(id, tr("No checksum"), error.to_string());
            return Task::none();
        }
        Task::perform(receiver, move |result| {
            let result = result.unwrap_or_else(|_| Err(tr("The computation stopped.").into()));
            Message::Window(
                id,
                WindowEvent::Ui(UiEvent::Insert(InsertEvent::ChecksumReady { tab, result })),
            )
        })
    }

    /// The form of Tools › Insert › Numbers, in place of a picker's list.
    pub(super) fn number_form<'a>(&'a self, look: Look) -> Element<'a, WindowEvent> {
        let form = &self.number_form;
        let valid = form.sequence().is_some();
        let field = |label: &'static str, value: &str, which: NumberField| {
            let invalid = match which {
                NumberField::Repeat => form.repeat.trim().parse::<usize>().map_or(true, |n| n == 0),
                NumberField::Start => form.start.trim().parse::<i64>().is_err(),
                NumberField::Step => form.step.trim().parse::<i64>().is_err(),
            };
            let input = text_input(label, value)
                .on_input(move |value| ui(UiEvent::Insert(InsertEvent::NumberField(which, value))))
                .on_submit(ui(UiEvent::Insert(InsertEvent::InsertNumbers)))
                .font(look.font)
                .size(look::TEXT_UI)
                .padding([6, 8])
                .width(Length::Fill)
                .style(field_style(look, invalid));
            row![
                text(label)
                    .font(look.font)
                    .size(look::TEXT_SMALL_BUTTON)
                    .color(look.text)
                    .width(70),
                input,
            ]
            .spacing(8)
            .align_y(Alignment::Center)
        };
        let bases = [
            (NumberBase::Decimal, "Dec"),
            (NumberBase::Hexadecimal, "Hex"),
            (NumberBase::Octal, "Oct"),
            (NumberBase::Binary, "Bin"),
        ];
        let paddings = [
            (NumberPadding::None, tr("None")),
            (NumberPadding::Zeros, tr("Zeros")),
            (NumberPadding::Spaces, tr("Spaces")),
        ];
        let base_row = choices(
            tr("Base"),
            &bases,
            form.base,
            |base| ui(UiEvent::Insert(InsertEvent::NumberBase(base))),
            look,
        );
        let padding_row = choices(
            tr("Padding"),
            &paddings,
            form.padding,
            |padding| ui(UiEvent::Insert(InsertEvent::NumberPadding(padding))),
            look,
        );
        let mut insert = button(
            text(tr("Insert at every cursor"))
                .font(look.font)
                .size(look::TEXT_SMALL_BUTTON),
        )
        .padding([7, 12])
        .style(move |_, status| look.accent_button(status, 8.0));
        if valid {
            insert = insert.on_press(ui(UiEvent::Insert(InsertEvent::InsertNumbers)));
        }
        let body: Column<'a, WindowEvent> = column![
            field(tr("Start"), &form.start, NumberField::Start),
            field(tr("Step"), &form.step, NumberField::Step),
            field(tr("Repeat"), &form.repeat, NumberField::Repeat),
            base_row,
            padding_row,
            row![iced::widget::Space::new().width(Length::Fill), insert],
        ]
        .spacing(8);
        container(body)
            .padding(12)
            .width(320)
            .style(move |_| look.menu())
            .into()
    }
}

/// A row of toggle buttons of which one is chosen.
fn choices<'a, T: Copy + PartialEq + 'a>(
    label: &'static str,
    options: &[(T, &'static str)],
    chosen: T,
    event: impl Fn(T) -> WindowEvent,
    look: Look,
) -> Element<'a, WindowEvent> {
    let mut buttons = Row::new().spacing(4);
    for &(value, name) in options {
        let on = value == chosen;
        buttons = buttons.push(
            button(
                text(name)
                    .font(look.font)
                    .size(look::TEXT_SMALL_BUTTON)
                    .color(if on { look.accent_strong } else { look.text }),
            )
            .padding([5, 9])
            .style(move |_, status| look.flat_button(status, 7.0, on, false))
            .on_press(event(value)),
        );
    }
    row![
        text(label)
            .font(look.font)
            .size(look::TEXT_SMALL_BUTTON)
            .color(look.text)
            .width(70),
        buttons,
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

/// A computed checksum and what it is of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChecksumResult {
    /// `SHA-256 of the selection (UTF-8)`.
    pub of: String,
    /// Lowercase hex digits.
    pub digest: String,
}

/// What a checksum is computed of, taken from the document at once;
/// the file's bytes are encoded on the checksum's thread.
enum ChecksumInput {
    Selection(String),
    File(SaveSnapshot),
}

impl ChecksumInput {
    fn of(document: &Document) -> Self {
        if document
            .selections()
            .iter()
            .any(|selection| !selection.is_empty())
        {
            return ChecksumInput::Selection(document.copy().text);
        }
        ChecksumInput::File(document.save_snapshot())
    }

    /// The checksum, or why there is none (a character the encoding
    /// cannot write).
    fn compute(self, kind: Checksum) -> Result<ChecksumResult, String> {
        let name = kind.name();
        match self {
            ChecksumInput::Selection(text) => Ok(ChecksumResult {
                of: trf("{} of the selection (UTF-8)", &[&name]),
                digest: kind.hex(text.as_bytes()),
            }),
            ChecksumInput::File(snapshot) => {
                let bytes = snapshot.to_bytes().map_err(|error| error.to_string())?;
                Ok(ChecksumResult {
                    of: trf("{} of the text as saving writes it", &[&name]),
                    digest: kind.hex(&bytes),
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use strax_core::{Loaded, Selection};

    use super::*;

    fn document(bytes: &[u8]) -> Document {
        match Document::from_bytes(bytes) {
            Loaded::Text(document) => document,
            Loaded::Binary { .. } => panic!("binary"),
        }
    }

    #[test]
    fn the_number_form_describes_a_sequence_of_whole_numbers() {
        let form = NumberForm {
            start: " -5 ".into(),
            step: "10".into(),
            repeat: "2".into(),
            ..NumberForm::default()
        };
        let sequence = form.sequence().expect("valid");
        assert_eq!(
            (sequence.start, sequence.step, sequence.repeat),
            (-5, 10, 2)
        );
    }

    #[test]
    fn a_number_form_with_text_or_no_repeat_inserts_nothing() {
        let with = |start: &str, repeat: &str| NumberForm {
            start: start.into(),
            repeat: repeat.into(),
            ..NumberForm::default()
        };
        assert_eq!(with("one", "1").sequence(), None);
        assert_eq!(with("1", "0").sequence(), None);
    }

    #[test]
    fn without_a_selection_the_checksum_is_of_the_bytes_saving_writes() {
        // windows-1252 with CRLF: the bytes differ from the UTF-8 text.
        let bytes = b"caf\xe9\r\nna\xefve\r\n";
        let document = document(bytes);
        let result = ChecksumInput::of(&document)
            .compute(Checksum::Sha256)
            .expect("computed");
        assert_eq!(result.digest, Checksum::Sha256.hex(bytes));
        assert!(result.of.contains("saving"));
    }

    #[test]
    fn a_selection_is_hashed_as_utf8() {
        let mut document = document(b"caf\xe9 au lait");
        document.set_selections(vec![Selection {
            anchor: 0,
            head: 4,
            goal_column: None,
        }]);
        let result = ChecksumInput::of(&document)
            .compute(Checksum::Md5)
            .expect("computed");
        assert_eq!(result.digest, Checksum::Md5.hex("café".as_bytes()));
    }
}
