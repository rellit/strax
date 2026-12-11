//! The tabs (docs/DESIGN.md, "Tabs"): pills in a bar below the ribbon, or
//! in a column left or right of the text. Middle click closes, dragging
//! moves a tab along the bar, the right button opens its menu, and a double
//! click on the empty bar opens a new tab.

use iced::font::Weight;
use iced::widget::{
    Column, Row, Space, button, column, container, hover, mouse_area, row, scrollable, text,
};
use iced::{Alignment, Border, Element, Length};

use strax_app::icons::Icon;
use strax_app::locale::tr;
use strax_app::tabs::{TabId, folder_hints};
use strax_core::TabPosition;

use super::chrome::{Popup, UiEvent};
use super::look::{self, Look};
use super::ribbon_view::ui;
use super::workspace::{Tab, Window};
use super::{App, WindowEvent};
use crate::icon::icon;
use crate::popover::{Placement, Popover};

const PILL_HEIGHT: f32 = 42.0;
const ROW_HEIGHT: f32 = 46.0;
pub const COLUMN_WIDTH: f32 = 236.0;
const CLOSE_SIZE: f32 = 24.0;

impl App {
    /// The bar above the text (tabs at the top).
    pub(super) fn tab_bar<'a>(
        &'a self,
        window: &'a Window,
        look: Look,
    ) -> Element<'a, WindowEvent> {
        let tabs = self.tab_pills(window, false, look);
        let strip = Row::with_children(tabs)
            .spacing(6)
            .align_y(Alignment::Center)
            .push(new_tab_button(look));
        let strip = scrollable(strip).direction(scrollable::Direction::Horizontal(
            scrollable::Scrollbar::new().width(3).scroller_width(3),
        ));
        let empty = mouse_area(
            container(strip)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_y(Alignment::Center),
        )
        .on_double_click(ui(UiEvent::NewTab));
        let list = self.tab_list_button(window, look);
        container(row![empty, list].spacing(6).align_y(Alignment::Center))
            .width(Length::Fill)
            .height(look::TAB_BAR_HEIGHT)
            .padding([0, 10])
            .style(move |_| look.fill(look.chrome))
            .into()
    }

    /// The column left or right of the text.
    pub(super) fn tab_column<'a>(
        &'a self,
        window: &'a Window,
        look: Look,
    ) -> Element<'a, WindowEvent> {
        let tabs = self.tab_pills(window, true, look);
        let new_tab = button(
            row![
                icon(Icon::Plus, 19.0, look.text_muted),
                text(tr("New tab"))
                    .font(look.weight(Weight::Medium))
                    .size(look::TEXT_UI)
                    .color(look.text_muted),
            ]
            .spacing(8)
            .height(Length::Fill)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .height(ROW_HEIGHT)
        .padding([0, 16])
        .on_press(ui(UiEvent::NewTab))
        .style(move |_, status| {
            let mut style = look.flat_button(status, 11.0, false, false);
            // iced draws no dashed borders; a muted solid line stands in.
            style.border = Border::default()
                .rounded(11.0)
                .color(look.border)
                .width(1.0);
            style
        });
        let list = Column::with_children(tabs).spacing(4).push(new_tab);
        let list = scrollable(list.padding([0, 2])).direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new().width(3).scroller_width(3),
        ));
        let empty = mouse_area(container(list).width(Length::Fill).height(Length::Fill))
            .on_double_click(ui(UiEvent::NewTab));
        let line = container(Space::new())
            .width(1)
            .height(Length::Fill)
            .style(move |_| look.fill(look.border));
        let column = container(empty)
            .width(COLUMN_WIDTH)
            .height(Length::Fill)
            .padding([10, 8])
            .style(move |_| look.fill(look.chrome));
        if self.settings.tab_position == TabPosition::Left {
            row![column, line].into()
        } else {
            row![line, column].into()
        }
    }

    fn tab_pills<'a>(
        &'a self,
        window: &'a Window,
        vertical: bool,
        look: Look,
    ) -> Vec<Element<'a, WindowEvent>> {
        let active = window.tabs.active_id();
        let paths: Vec<_> = window
            .tabs
            .iter()
            .map(|(_, tab)| tab.path.as_deref())
            .collect();
        let hints = folder_hints(&paths);
        window
            .tabs
            .iter()
            .zip(hints)
            .map(|((id, tab), hint)| {
                let pill = tab_pill(id, tab, Some(id) == active, hint, vertical, look);
                let menu = match &window.chrome.popup {
                    Some(Popup::TabMenu(menu)) if *menu == id => {
                        Some(self.tab_menu(window, id, look))
                    }
                    _ => None,
                };
                Popover::new(pill)
                    .popup(menu)
                    .placement(Placement::AtRightClick)
                    .gap(0.0)
                    .on_dismiss(ui(UiEvent::Dismiss))
                    .into()
            })
            .collect()
    }

    fn tab_list_button<'a>(&'a self, window: &'a Window, look: Look) -> Element<'a, WindowEvent> {
        let open = window.chrome.popup == Some(Popup::TabList);
        let list =
            button(container(icon(Icon::ChevronDown, 19.0, look.text_muted)).center(Length::Fill))
                .width(36)
                .height(36)
                .on_press(ui(UiEvent::Toggle(Popup::TabList)))
                .style(move |_, status| look.flat_button(status, 9.0, open, false));
        Popover::new(list)
            .popup(open.then(|| self.tab_list(window, look)))
            .placement(Placement::BelowEnd)
            .on_dismiss(ui(UiEvent::Dismiss))
            .into()
    }
}

fn new_tab_button<'a>(look: Look) -> Element<'a, WindowEvent> {
    button(container(icon(Icon::Plus, 19.0, look.text_muted)).center(Length::Fill))
        .width(36)
        .height(36)
        .on_press(ui(UiEvent::NewTab))
        .style(move |_, status| look.flat_button(status, 9.0, false, false))
        .into()
}

/// One tab: name, the folder for equal names, and ● or × on the right.
fn tab_pill<'a>(
    id: TabId,
    tab: &'a Tab,
    active: bool,
    hint: Option<String>,
    vertical: bool,
    look: Look,
) -> Element<'a, WindowEvent> {
    let color = if active { look.text } else { look.text_muted };
    let name = text(tab.label())
        .font(look.weight(if active {
            Weight::Semibold
        } else {
            Weight::Medium
        }))
        .size(look::TEXT_UI)
        .color(color)
        .wrapping(text::Wrapping::None);
    let hint = hint.map(|hint| {
        text(if vertical { hint } else { format!("· {hint}") })
            .font(look.font)
            .size(look::TEXT_GROUP)
            .color(look.text_muted)
            .wrapping(text::Wrapping::None)
    });
    let label: Element<'a, WindowEvent> = match (vertical, hint) {
        (true, Some(hint)) => column![name, hint].spacing(0).into(),
        (false, Some(hint)) => row![name, hint]
            .spacing(6)
            .align_y(Alignment::Center)
            .into(),
        (_, None) => name.into(),
    };
    let label = container(label).clip(true);
    let label: Element<'a, WindowEvent> = if vertical {
        container(label).width(Length::Fill).into()
    } else {
        label.into()
    };
    let content = row![label, close_area(id, tab.is_dirty(), look)]
        .spacing(8)
        .align_y(Alignment::Center);
    let area = mouse_area(
        container(content)
            .padding(iced::Padding {
                top: 0.0,
                right: 8.0,
                bottom: 0.0,
                left: 16.0,
            })
            .height(Length::Fill)
            .align_y(Alignment::Center),
    )
    .on_press(ui(UiEvent::TabPressed(id)))
    .on_middle_press(ui(UiEvent::TabMiddleClicked(id)))
    .on_right_press(ui(UiEvent::Toggle(Popup::TabMenu(id))))
    .on_enter(ui(UiEvent::TabEntered(id)));
    // The button only gives the hover surface; the mouse area inside takes
    // the presses, so the tab can be dragged as soon as the button is down.
    let pill = button(area)
        .padding(0)
        .height(if vertical { ROW_HEIGHT } else { PILL_HEIGHT })
        .on_press(WindowEvent::SelectTab(id))
        .style(move |_, status| tab_style(look, status, active));
    if vertical {
        pill.width(Length::Fill).into()
    } else {
        pill.into()
    }
}

/// `●` for unsaved changes, which turns into `×` under the mouse, else `×`.
fn close_area<'a>(id: TabId, dirty: bool, look: Look) -> Element<'a, WindowEvent> {
    let close = button(
        container(text("×").font(look.font).size(18).color(look.text_muted)).center(Length::Fill),
    )
    .width(CLOSE_SIZE)
    .height(CLOSE_SIZE)
    .padding(0)
    .on_press(WindowEvent::CloseTab(id))
    .style(move |_, status| look.flat_button(status, 6.0, false, false));
    if !dirty {
        return close.into();
    }
    let dot = container(text("●").font(look.font).size(12).color(look.accent))
        .center(Length::Fixed(CLOSE_SIZE));
    hover(dot, close)
}

fn tab_style(look: Look, status: button::Status, active: bool) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    let mut style = look.flat_button(status, 11.0, false, false);
    style.text_color = look.text;
    if active {
        style.background = Some(look.tab_active.into());
        style.border = Border::default()
            .rounded(11.0)
            .color(look.border)
            .width(1.0);
        style.shadow = look.faint_shadow();
    } else if hovered {
        style.background = Some(look.tab_hover.into());
    } else {
        style.background = None;
    }
    style
}
