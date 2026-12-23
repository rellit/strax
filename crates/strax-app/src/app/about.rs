//! The About dialog over the dimmed window (docs/DESIGN.md, "Über Strax"),
//! after the one of Franko: version, build and links at the top, below
//! them the license of Strax or the components it is made of, each with
//! its license text. Built only while open.

use iced::font::Weight;
use iced::widget::{
    Column, Row, Space, Stack, button, center, column, container, mouse_area, opaque, row,
    scrollable, text, text_input,
};
use iced::{Alignment, Color, Element, Font, Length, Task, window};

use strax_app::about::{self, Component, Components};
use strax_app::icons::Icon;
use strax_app::locale::{tr, trf};
use strax_app::update;

use super::look::{self, Look};
use super::theme_editor::field_style;
use super::workspace::Window;
use super::{App, Message, WindowEvent};
use crate::fonts;
use crate::icon::icon;

const CARD_WIDTH: f32 = 920.0;
const CARD_HEIGHT: f32 = 660.0;
const LIST_WIDTH: f32 = 330.0;
const LOGO_HEIGHT: f32 = 60.0;
const TEXT_LICENSE: f32 = 13.0;

/// The pages of the dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Info,
    Licenses,
}

/// The open dialog of a window.
#[derive(Debug, Default)]
pub struct AboutDialog {
    page: Page,
    query: String,
    /// Only components under this license (SPDX identifier).
    license: Option<&'static str>,
    /// The component whose license shows, a place in the embedded list.
    chosen: Option<usize>,
    copied: bool,
    /// Why a link did not open.
    error: Option<String>,
}

/// What the dialog reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AboutEvent {
    Page(Page),
    Query(String),
    License(Option<&'static str>),
    Choose(usize),
    /// Copies the text for bug reports.
    Copy,
    /// Opens an address in the browser.
    Open(&'static str),
    Close,
}

impl App {
    pub(super) fn open_about_dialog(&mut self, id: window::Id) -> Task<Message> {
        if let Some(window) = self.window_mut(id) {
            window.chrome.dismiss();
            window.about = Some(AboutDialog::default());
        }
        Task::none()
    }

    /// Closes the dialog of a window; returns whether it was open.
    pub(super) fn close_about_dialog(&mut self, id: window::Id) -> bool {
        self.window_mut(id)
            .is_some_and(|window| window.about.take().is_some())
    }

    pub(super) fn on_about_event(&mut self, id: window::Id, event: AboutEvent) -> Task<Message> {
        let Some(window) = self.window_mut(id) else {
            return Task::none();
        };
        let renderer = renderer(window);
        let Some(dialog) = &mut window.about else {
            return Task::none();
        };
        match event {
            AboutEvent::Page(page) => dialog.page = page,
            AboutEvent::Query(query) => dialog.query = query,
            AboutEvent::License(license) => dialog.license = license,
            AboutEvent::Choose(component) => dialog.chosen = Some(component),
            AboutEvent::Copy => {
                dialog.copied = true;
                return iced::clipboard::write(about::diagnostics(renderer));
            }
            AboutEvent::Open(address) => {
                dialog.error = update::spawn(&mut update::open_command(address.as_ref()))
                    .err()
                    .map(|error| error.to_string());
            }
            AboutEvent::Close => window.about = None,
        }
        Task::none()
    }

    /// The dialog over the dimmed window; a click beside it closes it.
    pub(super) fn about_dialog<'a>(
        &'a self,
        window: &'a Window,
        dialog: &'a AboutDialog,
        look: Look,
    ) -> Element<'a, WindowEvent> {
        let body = match dialog.page {
            Page::Info => info(look),
            Page::Licenses => licenses(dialog, look),
        };
        let card = container(
            column![
                header(renderer(window), dialog, look),
                pages(dialog.page, look),
                container(body).height(Length::Fill),
                footer(dialog, look),
            ]
            .spacing(16),
        )
        .padding(24)
        .max_width(CARD_WIDTH)
        .max_height(CARD_HEIGHT)
        .style(move |_| look.card(look.ribbon, 14.0, look.popup_shadow()));
        let dim = if look.has_shadow() { 0.25 } else { 0.5 };
        let backdrop = mouse_area(
            container(Space::new())
                .center(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(Color::from_rgba(0.0, 0.0, 0.0, dim).into()),
                    ..container::Style::default()
                }),
        )
        .on_press(event(AboutEvent::Close));
        opaque(
            Stack::new()
                .push(backdrop)
                .push(center(opaque(card)).padding(24)),
        )
    }
}

fn event(event: AboutEvent) -> WindowEvent {
    WindowEvent::About(event)
}

/// What draws the window, for bug reports.
fn renderer(window: &Window) -> &'static str {
    match window.probe.renderer.get() {
        Some("tiny-skia") => "tiny-skia (software)",
        Some("wgpu") => "wgpu (GPU)",
        other => other.unwrap_or("unknown"),
    }
}

/// Text in the interface font.
fn label<'a>(
    content: impl text::IntoFragment<'a>,
    size: f32,
    color: Color,
    look: Look,
) -> text::Text<'a> {
    text(content).font(look.font).size(size).color(color)
}

/// The logo, name, version and build, the links, and the button that
/// copies them for a bug report.
fn header<'a>(
    renderer: &'static str,
    dialog: &AboutDialog,
    look: Look,
) -> Element<'a, WindowEvent> {
    let build = format!(
        "{} · Commit {} · Build {}",
        trf("Version {}", &[&about::VERSION]),
        about::COMMIT,
        about::BUILD_DATE
    );
    let system = format!(
        "{} · {renderer} · {}",
        about::platform(),
        trf("License: {}", &[&"MIT"])
    );
    let links = row![
        link(tr("Website"), about::WEBSITE, look),
        link(tr("Source code"), about::SOURCE, look),
        link(tr("Report a problem"), about::ISSUES, look),
    ]
    .spacing(4);
    let (copy_icon, copy) = if dialog.copied {
        (Icon::Check, tr("Copied"))
    } else {
        (Icon::Copy, tr("Copy diagnostics"))
    };
    let copy = button(
        row![
            icon(copy_icon, 18.0, look.text_muted),
            label(copy, look::TEXT_UI, look.text, look).wrapping(text::Wrapping::None),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([9, 14])
    .on_press(event(AboutEvent::Copy))
    .style(move |_, status| look.outline_button(status, 9.0));
    let facts = column![
        text("Strax")
            .font(look.weight(Weight::Semibold))
            .size(24)
            .color(look.text),
        label(build, look::TEXT_UI, look.text_muted, look),
        label(system, look::TEXT_UI, look.text_muted, look),
        // The links' padding lines their text up with the lines above.
        container(links).padding(iced::Padding::default().top(2)),
    ]
    .spacing(3)
    .width(Length::Fill);
    row![
        crate::logo_mark::mark(LOGO_HEIGHT, look.mark_colors()),
        facts,
        copy
    ]
    .spacing(20)
    .into()
}

fn link<'a>(name: &'static str, address: &'static str, look: Look) -> Element<'a, WindowEvent> {
    button(
        text(name)
            .font(look.weight(Weight::Medium))
            .size(look::TEXT_UI)
            .color(look.accent),
    )
    .padding(iced::Padding::from([4, 0]).right(12))
    .on_press(event(AboutEvent::Open(address)))
    .style(|_, _| button::Style::default())
    .into()
}

/// The switch between the pages.
fn pages<'a>(current: Page, look: Look) -> Element<'a, WindowEvent> {
    let page = |name: &'static str, page: Page| {
        choice(
            name.to_string(),
            page == current,
            AboutEvent::Page(page),
            look,
        )
    };
    row![
        page(tr("Info"), Page::Info),
        page(tr("Licenses"), Page::Licenses)
    ]
    .spacing(6)
    .into()
}

/// A small flat button that shows whether it is chosen.
fn choice<'a>(name: String, on: bool, press: AboutEvent, look: Look) -> Element<'a, WindowEvent> {
    button(
        text(name)
            .font(look.weight(Weight::Medium))
            .size(look::TEXT_STATUS),
    )
    .padding([5, 12])
    .on_press(event(press))
    .style(move |_, status| look.flat_button(status, 8.0, on, false))
    .into()
}

fn info<'a>(look: Look) -> Element<'a, WindowEvent> {
    scrolled(
        column![
            label(
                tr("Strax is a lean text editor that starts in a moment."),
                look::TEXT_UI,
                look.text,
                look
            ),
            label(
                tr(
                    "Strax is under the MIT license and uses only components with permissive licenses. The syntax grammars are separate files; each has its license beside it."
                ),
                look::TEXT_UI,
                look.text,
                look
            ),
            license_text(about::LICENSE, look),
        ]
        .spacing(14),
    )
}

/// The components on the left, narrowed by name and license, and the
/// license of the chosen one on the right.
fn licenses<'a>(dialog: &'a AboutDialog, look: Look) -> Element<'a, WindowEvent> {
    let components = Components::embedded();
    let search = text_input(tr("Search components"), &dialog.query)
        .on_input(|query| event(AboutEvent::Query(query)))
        .font(look.font)
        .size(look::TEXT_UI)
        .padding([8, 10])
        .style(field_style(look, false));
    let everything = choice(
        format!("{} · {}", tr("All"), components.list.len()),
        dialog.license.is_none(),
        AboutEvent::License(None),
        look,
    );
    let filters = components.licenses().into_iter().map(|(id, count)| {
        choice(
            format!("{id} · {count}"),
            dialog.license == Some(id),
            AboutEvent::License(Some(id)),
            look,
        )
    });
    let filters = Row::new().push(everything).extend(filters).spacing(4);
    let rows = components
        .matching(&dialog.query, dialog.license)
        .into_iter()
        .map(|at| component_row(at, &components.list[at], dialog.chosen == Some(at), look));
    let list = column![
        search,
        filters.wrap(),
        scrolled(Column::new().extend(rows).spacing(1)),
    ]
    .spacing(10)
    .width(LIST_WIDTH);
    let detail = match dialog.chosen.and_then(|at| components.list.get(at)) {
        Some(component) => component_page(component, components, look),
        None => label(
            tr("Choose a component to read its license."),
            look::TEXT_UI,
            look.text_muted,
            look,
        )
        .into(),
    };
    row![list, container(detail).width(Length::Fill)]
        .spacing(24)
        .into()
}

fn component_row<'a>(
    at: usize,
    component: &'static Component,
    chosen: bool,
    look: Look,
) -> Element<'a, WindowEvent> {
    button(
        row![
            label(name(component), look::TEXT_UI, look.text, look).width(Length::Fill),
            label(
                component.license.as_str(),
                look::TEXT_GROUP,
                if chosen {
                    look.accent_strong
                } else {
                    look.text_muted
                },
                look
            ),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([6, 10])
    .on_press(event(AboutEvent::Choose(at)))
    .style(move |_, status| look.flat_button(status, 8.0, chosen, false))
    .into()
}

/// The name of a component; what is no package has one to translate.
fn name(component: &'static Component) -> &'static str {
    match component.name.as_str() {
        "Colour themes" => tr("Colour themes"),
        name => name,
    }
}

/// Name, version, license and address of a component, then its license.
fn component_page<'a>(
    component: &'static Component,
    components: &'static Components,
    look: Look,
) -> Element<'a, WindowEvent> {
    let address = component.repository.trim_start_matches("https://");
    let facts: Vec<&str> = [&*component.version, &*component.license, address]
        .into_iter()
        .filter(|fact| !fact.is_empty())
        .collect();
    let mut page = column![
        text(name(component))
            .font(look.weight(Weight::Semibold))
            .size(17)
            .color(look.text),
        label(facts.join(" · "), look::TEXT_STATUS, look.text_muted, look),
    ]
    .spacing(12);
    for text in &component.texts {
        page = page.push(components.texts.get(*text).map(|license| {
            column![
                text_heading(&license.name, look),
                license_text(&license.text, look)
            ]
            .spacing(6)
        }));
    }
    // A scroll position of its own for every component.
    iced::widget::keyed_column([(component_key(component), scrolled(page))])
        .height(Length::Fill)
        .into()
}

/// Tells components apart, also two versions of one.
fn component_key(component: &'static Component) -> usize {
    std::ptr::from_ref(component) as usize
}

fn text_heading<'a>(name: &'static str, look: Look) -> Element<'a, WindowEvent> {
    text(name)
        .font(look.weight(Weight::Semibold))
        .size(look::TEXT_STATUS)
        .color(look.text)
        .into()
}

fn license_text<'a>(content: &'static str, look: Look) -> Element<'a, WindowEvent> {
    text(content)
        .font(Font::with_name(fonts::EDITOR_FAMILY))
        .size(TEXT_LICENSE)
        .color(look.text)
        .into()
}

/// `content` scrolling in the height it gets.
fn scrolled<'a>(content: Column<'a, WindowEvent>) -> Element<'a, WindowEvent> {
    scrollable(content.padding(iced::Padding::default().right(14)))
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new().width(4).scroller_width(4),
        ))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Why a link did not open, and the button that closes the dialog.
fn footer<'a>(dialog: &'a AboutDialog, look: Look) -> Element<'a, WindowEvent> {
    let error = dialog.error.as_deref().unwrap_or_default();
    row![
        label(error, look::TEXT_STATUS, look.warning, look).width(Length::Fill),
        button(
            text(tr("Close"))
                .font(look.weight(Weight::Medium))
                .size(look::TEXT_UI)
        )
        .padding([9, 18])
        .on_press(event(AboutEvent::Close))
        .style(move |_, status| look.accent_button(status, 9.0)),
    ]
    .align_y(Alignment::Center)
    .into()
}
