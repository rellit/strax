//! The update dialog over the dimmed window: what the newest release
//! changed, how it will be installed here, and the answers. Styled like the
//! other dialogs (`dialog.rs`): a card in `ui.ribbon`, the main answer in
//! the accent colour.

use iced::font::Weight;
use iced::widget::{Column, Row, Space, button, center, container, opaque, row, scrollable, text};
use iced::{Alignment, Color, Element, Length};

use strax_app::locale::{tr, trf};
use strax_app::update::{Block, Changes, Plan, Release};

use super::look::{self, Look};
use super::updates::{Phase, UpdateEvent, running_version};
use super::{App, WindowEvent};

/// The changes scroll beyond this height.
const CHANGES_HEIGHT: f32 = 300.0;

/// A button of the dialog: its label, what it does and whether it is the
/// main answer.
type Answer = (String, UpdateEvent, bool);

impl App {
    pub(super) fn update_dialog(&self, look: Look) -> Element<'_, WindowEvent> {
        let updates = &self.updates;
        let running = running_version();
        let (title, body, answers): (String, Element<'_, WindowEvent>, Vec<Answer>) =
            match (updates.release.as_deref(), &updates.phase) {
                (Some(release), Phase::Replaced(_)) => (
                    trf("Strax {} is installed", &[&release.version]),
                    paragraph(
                        tr("Restart Strax to use it. Unsaved tabs come back after the restart."),
                        look,
                    ),
                    vec![
                        answer(tr("Restart now"), UpdateEvent::Restart, true),
                        answer(tr("Later"), UpdateEvent::Close, false),
                    ],
                ),
                (_, Phase::InTerminal { terminal, command }) => (
                    trf("The update runs in {}", &[terminal]),
                    paragraph(
                        trf(
                            "{} rebuilds the package. Restart Strax when it has finished.",
                            &[command],
                        ),
                        look,
                    ),
                    vec![answer("OK", UpdateEvent::Close, true)],
                ),
                (Some(release), phase) => {
                    return self.offer(release, phase, look);
                }
                (None, Phase::UpToDate(latest)) => (
                    tr("Strax is up to date").into(),
                    paragraph(
                        if *latest < running {
                            trf(
                                "You have {}; the latest release is {}.",
                                &[&running, latest],
                            )
                        } else {
                            trf("{} is the latest release.", &[&running])
                        },
                        look,
                    ),
                    vec![answer("OK", UpdateEvent::Close, true)],
                ),
                (None, Phase::Failed(message)) => (
                    tr("No answer about updates").into(),
                    Column::new()
                        .spacing(8)
                        .push(paragraph(
                            tr("Strax could not find out whether there is a newer release."),
                            look,
                        ))
                        .push(
                            text(message.as_str())
                                .font(look.font)
                                .size(look::TEXT_STATUS)
                                .color(look.text_muted),
                        )
                        .into(),
                    vec![answer("OK", UpdateEvent::Close, true)],
                ),
                (None, _) => (
                    tr("Looking for updates").into(),
                    paragraph(tr("Asking GitHub for the latest release …"), look),
                    vec![answer(tr("Close"), UpdateEvent::Close, false)],
                ),
            };
        card(title, body, None, answers, look)
    }

    /// A newer release: its changes, how it installs here, the answers.
    fn offer<'a>(
        &'a self,
        release: &'a Release,
        phase: &'a Phase,
        look: Look,
    ) -> Element<'a, WindowEvent> {
        let plan = self.updates.plan.as_ref();
        let mut body = Column::new()
            .spacing(14)
            .push(paragraph(
                trf("You have {}. What changed:", &[&running_version()]),
                look,
            ))
            .push(changes(&release.changes, look));
        let (status, failed) = match phase {
            Phase::Downloading => (Some(downloading(plan)), false),
            Phase::Failed(message) => (Some(message.clone()), true),
            _ => (plan.map(explain), false),
        };
        if let Some(status) = status {
            let color = if failed {
                look.warning
            } else {
                look.text_muted
            };
            body = body.push(
                text(status)
                    .font(look.font)
                    .size(look::TEXT_STATUS)
                    .color(color),
            );
        }
        let main = match (phase, plan) {
            (Phase::Downloading, _) => None,
            (Phase::Failed(_), _) | (_, None) => Some(answer(
                tr("Open download page"),
                UpdateEvent::OpenPage,
                true,
            )),
            (_, Some(plan)) => Some(answer(install_label(plan), UpdateEvent::Install, true)),
        };
        let mut answers: Vec<Answer> = main.into_iter().collect();
        if !matches!(phase, Phase::Downloading) {
            answers.push(answer(tr("Skip this version"), UpdateEvent::Skip, false));
        }
        answers.push(answer(tr("Later"), UpdateEvent::Close, false));
        // The page has the downloads for every system and the full notes.
        let page = !matches!(plan, Some(Plan::Page { .. } | Plan::Packaged { .. }) | None)
            && !matches!(phase, Phase::Failed(_));
        card(
            trf("Strax {} is available", &[&release.version]),
            body.into(),
            page.then(|| page_link(look)),
            answers,
            look,
        )
    }
}

fn answer(label: impl Into<String>, event: UpdateEvent, main: bool) -> Answer {
    (label.into(), event, main)
}

fn paragraph<'a>(content: impl text::IntoFragment<'a>, look: Look) -> Element<'a, WindowEvent> {
    text(content)
        .font(look.font)
        .size(look::TEXT_UI)
        .color(look.text)
        .into()
}

/// What the main button says for each way of installing.
fn install_label(plan: &Plan) -> &'static str {
    match plan {
        Plan::Installer { .. } | Plan::AppImage { .. } => tr("Install update"),
        Plan::DiskImage { .. } => tr("Download update"),
        Plan::Aur { .. } => tr("Update in terminal"),
        Plan::Page { .. } | Plan::Packaged { .. } => tr("Open download page"),
    }
}

/// What the main button will do, in a sentence.
fn explain(plan: &Plan) -> String {
    match plan {
        Plan::Installer { .. } => tr("Strax downloads the installer, closes and starts it. \
             Unsaved tabs come back at the next start.")
        .into(),
        Plan::DiskImage { .. } => tr("Strax downloads the disk image, closes and opens it. \
             Drag Strax to Applications to replace the old version.")
        .into(),
        Plan::AppImage { target, .. } => trf(
            "Strax puts the new AppImage at {} and offers to restart.",
            &[&target.display()],
        ),
        Plan::Aur { package } => trf("Your AUR helper rebuilds {} in a terminal.", &[package]),
        Plan::Packaged { .. } => tr("Update Strax with your package manager, \
             or download the new package from the release page.")
        .into(),
        Plan::Page { .. } => tr("Download the new version from the release page.").into(),
    }
}

fn downloading(plan: Option<&Plan>) -> String {
    let file = match plan {
        Some(
            Plan::Installer { file, .. }
            | Plan::DiskImage { file, .. }
            | Plan::AppImage { file, .. },
        ) => file.name.as_str(),
        _ => tr("the update"),
    };
    trf("Downloading {} …", &[&file])
}

/// The sections of the changelog: version and date, then headings, list
/// items and paragraphs, scrolling beyond `CHANGES_HEIGHT`.
fn changes<'a>(changes: &'a Changes, look: Look) -> Element<'a, WindowEvent> {
    if changes.is_empty() {
        return text(tr("The release page lists the changes."))
            .font(look.font)
            .size(look::TEXT_UI)
            .color(look.text_muted)
            .into();
    }
    let mut column = Column::new().spacing(5);
    for (index, section) in changes.sections.iter().enumerate() {
        if index > 0 {
            column = column.push(Space::new().height(8));
        }
        let date = section
            .date
            .as_deref()
            .map(|date| format!("  ·  {date}"))
            .unwrap_or_default();
        column = column.push(
            text(format!("{}{date}", section.version))
                .font(look.weight(Weight::Semibold))
                .size(15)
                .color(look.text),
        );
        for block in &section.blocks {
            column = column.push(block_view(block, look));
        }
    }
    container(
        scrollable(column.padding(iced::Padding::default().right(14))).direction(
            scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(4).scroller_width(4),
            ),
        ),
    )
    .max_height(CHANGES_HEIGHT)
    .into()
}

fn block_view(block: &Block, look: Look) -> Element<'_, WindowEvent> {
    let plain = |content: &str| {
        text(content.to_string())
            .font(look.font)
            .size(look::TEXT_UI)
            .color(look.text)
    };
    match block {
        Block::Heading(heading) => container(
            text(heading.as_str())
                .font(look.weight(Weight::Semibold))
                .size(look::TEXT_GROUP)
                .color(look.text_muted),
        )
        .padding(iced::Padding::default().top(4))
        .into(),
        Block::Item(item) => row![plain("•").width(14), plain(item).width(Length::Fill)].into(),
        Block::Paragraph(paragraph) => plain(paragraph).into(),
    }
}

/// A quiet button to the release page.
fn page_link<'a>(look: Look) -> Element<'a, WindowEvent> {
    button(
        text(tr("Release page"))
            .font(look.weight(Weight::Medium))
            .size(look::TEXT_UI)
            .color(look.accent),
    )
    .on_press(WindowEvent::Update(UpdateEvent::OpenPage))
    .padding([9, 4])
    .style(move |_, status| look.flat_button(status, 9.0, false, false))
    .into()
}

/// The dialog card: title, body, answers right-aligned, a link left.
fn card<'a>(
    title: String,
    body: Element<'a, WindowEvent>,
    link: Option<Element<'a, WindowEvent>>,
    answers: Vec<Answer>,
    look: Look,
) -> Element<'a, WindowEvent> {
    let answers = answers.into_iter().map(|(label, event, main)| {
        button(
            text(label)
                .font(look.weight(Weight::Medium))
                .size(look::TEXT_UI)
                .wrapping(text::Wrapping::None),
        )
        .on_press(WindowEvent::Update(event))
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
    let buttons = Row::new()
        .push(link)
        .push(Space::new().width(Length::Fill))
        .extend(answers)
        .spacing(8)
        .align_y(Alignment::Center);
    let card = container(
        Column::new()
            .spacing(14)
            .push(
                text(title)
                    .font(look.weight(Weight::Semibold))
                    .size(17)
                    .color(look.text),
            )
            .push(body)
            .push(Space::new().height(6))
            .push(buttons),
    )
    .padding(24)
    .max_width(600)
    .style(move |_| look.card(look.ribbon, 14.0, look.popup_shadow()));
    let dim = if look.has_shadow() { 0.25 } else { 0.5 };
    opaque(center(card).style(move |_| container::Style {
        background: Some(Color::from_rgba(0.0, 0.0, 0.0, dim).into()),
        ..container::Style::default()
    }))
}

/// The tooltip of the header button.
pub(super) fn header_tip(release: &Release) -> String {
    trf(
        "Strax {} is available. You have {}.",
        &[&release.version, &running_version()],
    )
}
