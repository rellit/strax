//! The header and the ribbon (docs/DESIGN.md, "Kopfzeile", "Menüband"):
//! the logo as the menu button, ribbon tabs, the active file and the
//! buttons on the right; below it the ribbon card with the groups of the chosen tab. Only
//! the chosen tab is built, and only in as many forms as it takes to fit
//! (see `ribbon`); tooltips are laid out when they open.

use std::time::Duration;

use iced::font::Weight;
use iced::widget::{
    Column, Row, Space, button, column, container, float, row, scrollable, stack, text, tooltip,
};
use iced::{Alignment, Element, Length, Padding, Vector};

use strax_app::icons::Icon;
use strax_app::key_bindings;
use strax_app::locale::{tr, trf};
use strax_app::ribbon::{
    Group, Item, ItemSize, MENU_KEY_TIP, RibbonTab, UiAction, groups_to_shorten,
};
use strax_app::update::Release;
use strax_core::{Document, Indentation, LineEnding};

use super::App;
use super::WindowEvent;
use super::chrome::{Origin, Popup, TipLevel, UiEvent};
use super::hex;
use super::look::{self, Look};
use super::menus::ending_name;
use super::update_dialog::header_tip;
use super::updates::UpdateEvent;
use super::window_frame::{self, SYSTEM_BUTTONS_WIDTH};
use super::workspace::{Tab, Window};
use crate::first_fit::FirstFit;
use crate::icon::icon;
use crate::logo_mark;
use crate::popover::{Placement, Popover};

/// DESIGN.md: tooltips after 600 ms.
const TOOLTIP_DELAY: Duration = Duration::from_millis(600);
/// The logo mark in the header: as high as a ribbon tab pill.
const LOGO_HEIGHT: f32 = 30.0;
/// The square buttons of the header (menu, find, light/dark, collapse).
const HEADER_BUTTON: f32 = 42.0;
const HEADER_ICON: f32 = 20.0;
const LARGE_ICON: f32 = 28.0;
/// Longer labels of large buttons break into a second line, as in Office,
/// so that "Compare with file …" does not make the button twice as wide.
const LARGE_LABEL_WIDTH: f32 = 112.0;
const SMALL_ICON: f32 = 19.0;
const SMALL_HEIGHT: f32 = 40.0;
const SPACING: f32 = 4.0;

/// Which buttons of a group show their labels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Labels {
    All,
    /// Small buttons show only their icon, unless their label shows a
    /// state such as "Width: 4"; the tooltip names them.
    LargeOnly,
}

/// What a ribbon button shows beyond its fixed data.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemState {
    pub enabled: bool,
    /// A switched-on toggle (DESIGN.md: `accent.soft` with `accent.strong`).
    pub on: bool,
    /// Replaces the fixed label (current character set, language, width).
    pub label: Option<String>,
}

pub(super) fn ui(event: UiEvent) -> WindowEvent {
    WindowEvent::Ui(event)
}

impl App {
    /// The state of a button for the active tab of `window`.
    pub(super) fn item_state(&self, window: &Window, action: UiAction) -> ItemState {
        // In a comparison the focused side's document.
        let document = self.focused_tab_in(window).and_then(Tab::document);
        let settings = &self.settings;
        let mut state = ItemState {
            enabled: true,
            on: false,
            label: None,
        };
        let needs_document = !matches!(
            action,
            UiAction::New
                | UiAction::Open
                | UiAction::OpenRecent
                | UiAction::OpenSession
                | UiAction::SaveSession
                | UiAction::OpenFolder
                | UiAction::QuickOpen
                | UiAction::FileTree
                | UiAction::Terminal
                | UiAction::Hex
                | UiAction::FindInFiles
                | UiAction::NewWindow
                | UiAction::Settings
                | UiAction::Updates
                | UiAction::About
                | UiAction::Exit
                | UiAction::Whitespace
                | UiAction::LineEndingMarks
                | UiAction::WordWrap
                | UiAction::DocumentMap
                | UiAction::ToggleRibbon
                | UiAction::SaveAll
                | UiAction::ZoomIn
                | UiAction::ZoomOut
                | UiAction::ZoomReset
        );
        // The hex view shows the text's bytes; nothing changes the text
        // while it is shown, only saving it does. Its bytes can be saved,
        // their edits undone, copied, pasted and searched, also those of a
        // file not shown as text.
        let hex = window.active().and_then(|tab| tab.hex.as_ref());
        let saves = matches!(action, UiAction::Save | UiAction::SaveAs);
        if let Some(editor) = hex.and_then(|hex| hex.editor.as_ref()) {
            state.enabled = match action {
                UiAction::Undo => editor.can_undo(),
                UiAction::Redo => editor.can_redo(),
                UiAction::Copy | UiAction::Cut => editor.selection().is_some(),
                UiAction::Paste | UiAction::Find => true,
                _ => saves || !needs_document,
            };
        } else if needs_document && (document.is_none() || hex.is_some() && !saves) {
            state.enabled = false;
        }
        match action {
            UiAction::Whitespace => {
                state.on = settings.show_invisibles == strax_core::Invisibles::All;
            }
            UiAction::LineEndingMarks => state.on = settings.show_line_endings,
            UiAction::WordWrap => state.on = settings.word_wrap,
            UiAction::DocumentMap => state.on = settings.document_map,
            UiAction::ReadOnly => state.on = document.is_some_and(Document::is_read_only),
            UiAction::SplitView => state.on = window.split.is_some(),
            UiAction::Follow => {
                let tab = self.focused_tab_in(window);
                state.on = tab.is_some_and(|tab| tab.follow.is_some());
                state.enabled &= tab.is_some_and(|tab| tab.path.is_some());
            }
            UiAction::FileTree => state.on = window.folder.is_some() && window.file_tree_open,
            UiAction::Terminal => {
                state.enabled = window.active().is_some();
                state.on = window.active().is_some_and(Tab::terminal_open);
            }
            UiAction::Hex => {
                state.enabled = window.active().is_some_and(hex::hex_offered);
                state.on = window.active().is_some_and(Tab::hex_shown);
            }
            UiAction::EncodingMenu => {
                state.label = document.map(|document| document.encoding().encoding.name().into());
            }
            UiAction::ReopenWithEncoding => {
                state.enabled &= document.is_some_and(|document| document.path().is_some());
            }
            UiAction::LineEndingMenu => {
                // As in the status bar: a file with several line endings says so.
                state.label = document.map(|document| {
                    document_eol(Some(document))
                        .map_or(tr("Mixed"), ending_name)
                        .into()
                });
            }
            UiAction::IndentSpaces => {
                state.on = document.is_some_and(|document| {
                    matches!(document.indentation(), Indentation::Spaces(_))
                });
            }
            UiAction::IndentTabs => {
                state.on = document
                    .is_some_and(|document| matches!(document.indentation(), Indentation::Tabs(_)));
            }
            UiAction::IndentWidth => {
                state.label =
                    document.map(|document| trf("Width: {}", &[&document.indentation().width()]));
            }
            UiAction::LanguageMenu => {
                state.label = document.map(|document| document.language().name().into());
            }
            UiAction::RecordMacro => {
                state.on = self.macros.is_recording();
                if state.on {
                    state.label = Some(tr("Stop").into());
                }
            }
            UiAction::PlayMacro => state.enabled &= self.recorded_macro.is_some(),
            UiAction::ZoomIn => state.enabled = self.theme.zoom < super::ZOOM_MAX,
            UiAction::ZoomOut => state.enabled = self.theme.zoom > super::ZOOM_MIN,
            UiAction::ZoomReset => state.enabled = self.theme.zoom != 100,
            UiAction::CompareWithFile
            | UiAction::CompareWithActiveTab
            | UiAction::CompareWithClipboard => {
                // A comparison is not compared again.
                state.enabled &= window.comparison().is_none();
            }
            UiAction::CompareWithSaved => {
                state.enabled &= window.comparison().is_none()
                    && document.is_some_and(|document| document.path().is_some());
            }
            UiAction::CompareWithCommit => {
                state.enabled &= window.comparison().is_none()
                    && window.active().is_some_and(|tab| tab.git.has_committed());
            }
            _ => {}
        }
        state
    }

    /// Header: the logo as the menu button, ribbon tabs, the file, the
    /// buttons on the right and the window buttons; free space in it is the
    /// title bar. With the ribbon collapsed and opened, the ribbon hangs
    /// below.
    pub(super) fn header<'a>(&'a self, window: &'a Window, look: Look) -> Element<'a, WindowEvent> {
        let chrome = &window.chrome;
        let tips = chrome
            .key_tips
            .as_ref()
            .filter(|tips| tips.level == TipLevel::Header);
        let mut left = Row::new()
            .spacing(6)
            .align_y(Alignment::Center)
            .push(self.menu_button(window, look, tips.is_some()));
        for tab in RibbonTab::ALL {
            let chosen =
                tab == chrome.ribbon_tab && (!self.session.ribbon_collapsed || chrome.peek);
            let label = text(tr(tab.name()))
                .font(look.weight(if chosen {
                    Weight::Semibold
                } else {
                    Weight::Medium
                }))
                .size(look::TEXT_UI)
                .color(if chosen { look.text } else { look.text_muted });
            let pill = button(label)
                .padding([8, 14])
                .on_press(ui(UiEvent::ChooseRibbonTab(tab)))
                .style(move |_, status| {
                    let mut style = look.flat_button(status, 10.0, false, false);
                    if chosen {
                        style.background = Some(look.ribbon.into());
                        style.border = iced::Border::default()
                            .rounded(10.0)
                            .color(look.border)
                            .width(1.0);
                    }
                    style.text_color = if chosen { look.text } else { look.text_muted };
                    style
                });
            left = left.push(key_tip(pill.into(), tips.map(|_| tab.key_tip()), look));
        }
        let title = window.active().map(|tab| {
            let folder = self
                .folder_label(tab, true)
                .map(|name| format!("  ·  {name}"))
                .unwrap_or_default();
            text(format!("{}{folder}", tab.label()))
                .font(look.font)
                .size(look::TEXT_UI)
                .color(look.text_muted)
                .wrapping(text::Wrapping::None)
        });
        let collapsed = self.session.ribbon_collapsed;
        let update = self
            .offered_release()
            .map(|release| update_button(release, look));
        let right = row![
            update,
            self.header_button(window, UiAction::Find, Icon::Search, tr("Find"), look),
            self.header_button(
                window,
                UiAction::ToggleRibbon,
                if collapsed {
                    Icon::ChevronDown
                } else {
                    Icon::ChevronUp
                },
                if collapsed {
                    tr("Show the ribbon (Ctrl+F1)")
                } else {
                    tr("Collapse the ribbon (Ctrl+F1)")
                },
                look,
            ),
        ]
        .spacing(2)
        .align_y(Alignment::Center);
        let window_buttons = window_frame::window_buttons(window, look);
        // The window buttons reach into the window's corner; on macOS the
        // system's sit left of the logo.
        let padding = Padding {
            left: 10.0 + SYSTEM_BUTTONS_WIDTH,
            right: if window_buttons.is_some() { 0.0 } else { 10.0 },
            ..Padding::ZERO
        };
        let bar = row![
            left,
            container(title.map_or_else(|| Element::from(Space::new()), Element::from))
                .width(Length::Fill)
                .padding([0, 16])
                .align_x(Alignment::Center)
                .clip(true),
            right,
        ]
        .push(window_buttons.map(|buttons| row![Space::new().width(8), buttons]))
        .align_y(Alignment::Center)
        .height(look::HEADER_HEIGHT)
        .padding(padding);
        let bar = window_frame::title_bar(bar);
        let peek = (collapsed && chrome.peek).then(|| {
            container(self.ribbon(window, look))
                .padding([0, look::RIBBON_MARGIN as u16])
                .width(Length::Fill)
                .into()
        });
        Popover::new(bar)
            .popup(peek)
            .placement(Placement::Below)
            .gap(0.0)
            .on_dismiss(ui(UiEvent::Dismiss))
            .into()
    }

    /// The menu button: the logo mark, flat like the buttons on the right,
    /// pressed while its menu is open (DESIGN.md, "Das Menü").
    fn menu_button<'a>(
        &'a self,
        window: &'a Window,
        look: Look,
        tip: bool,
    ) -> Element<'a, WindowEvent> {
        let popup = match &window.chrome.popup {
            Some(Popup::Picker(picker, Origin::Menu)) => {
                Some(self.picker(window, *picker, Origin::Menu, look))
            }
            Some(Popup::Menu { .. }) => Some(self.main_menu(window, look)),
            _ => None,
        };
        let open = popup.is_some();
        let press = button(
            container(logo_mark::mark(LOGO_HEIGHT, look.mark_colors())).center_y(Length::Fill),
        )
        .padding([0, 7])
        .height(HEADER_BUTTON)
        .on_press(ui(UiEvent::Toggle(Popup::Menu { recent: false })))
        .style(move |_, status| {
            let mut style = look.flat_button(status, 10.0, false, false);
            if open {
                style.background = Some(look.tab_hover.into());
            }
            style
        });
        let press = key_tip(press.into(), tip.then_some(MENU_KEY_TIP), look);
        // A tooltip below the open button would cover the menu.
        let press = if open {
            press
        } else {
            header_tooltip(press, tr("Menu"), look)
        };
        Popover::new(press)
            .popup(popup)
            .on_dismiss(ui(UiEvent::Dismiss))
            .into()
    }

    fn header_button<'a>(
        &'a self,
        window: &'a Window,
        action: UiAction,
        glyph: Icon,
        name: &'a str,
        look: Look,
    ) -> Element<'a, WindowEvent> {
        let state = self.item_state(window, action);
        let color = if state.enabled {
            look.text
        } else {
            look.disabled()
        };
        let mut press = button(container(icon(glyph, HEADER_ICON, color)).center(Length::Fill))
            .width(HEADER_BUTTON)
            .height(HEADER_BUTTON)
            .style(move |_, status| look.flat_button(status, 10.0, false, false));
        if state.enabled {
            press = press.on_press(ui(UiEvent::Action(action)));
        }
        header_tooltip(press, name, look)
    }

    /// The ribbon card of the chosen tab. When it is too narrow for every
    /// label, groups from the right show their small buttons as icons
    /// alone, one group after the other until the ribbon fits; if even
    /// that is too wide, it scrolls.
    pub(super) fn ribbon<'a>(&'a self, window: &'a Window, look: Look) -> Element<'a, WindowEvent> {
        let order = groups_to_shorten(window.chrome.ribbon_tab.groups());
        let choices = FirstFit::new(order.len() + 1, move |shortened| {
            if shortened < order.len() {
                return self.ribbon_groups(window, &order[..shortened], look).into();
            }
            scrollable(self.ribbon_groups(window, &order, look))
                .direction(scrollable::Direction::Horizontal(
                    scrollable::Scrollbar::new().width(4).scroller_width(4),
                ))
                .into()
        });
        container(choices)
            .width(Length::Fill)
            .height(look::RIBBON_HEIGHT)
            .style(move |_| look.card(look.ribbon, 14.0, look.faint_shadow()))
            .into()
    }

    /// The groups of the chosen tab in a row; those in `shortened` show
    /// their small buttons without labels.
    fn ribbon_groups<'a>(
        &'a self,
        window: &'a Window,
        shortened: &[usize],
        look: Look,
    ) -> Row<'a, WindowEvent> {
        let mut index = 0;
        let mut groups = Row::new().height(Length::Fill).align_y(Alignment::Start);
        for (number, group) in window.chrome.ribbon_tab.groups().iter().enumerate() {
            if number > 0 {
                groups = groups.push(
                    container(Space::new())
                        .width(1)
                        .height(Length::Fill)
                        .padding([10, 0])
                        .style(move |_| look.fill(look.border)),
                );
            }
            let labels = if shortened.contains(&number) {
                Labels::LargeOnly
            } else {
                Labels::All
            };
            groups = groups.push(self.group(window, group, labels, &mut index, look));
        }
        groups.padding([6, 6])
    }

    fn group<'a>(
        &'a self,
        window: &'a Window,
        group: &'a Group,
        labels: Labels,
        index: &mut usize,
        look: Look,
    ) -> Element<'a, WindowEvent> {
        let mut columns = Row::new().spacing(SPACING).height(Length::Fill);
        let mut stacked: Vec<Element<'a, WindowEvent>> = Vec::new();
        for item in group.items {
            let button = self.ribbon_button(window, item, *index, labels, look);
            *index += 1;
            match item.size {
                ItemSize::Large => columns = columns.push(button),
                ItemSize::Small => {
                    stacked.push(button);
                    if stacked.len() == 2 {
                        columns = columns.push(
                            Column::with_children(std::mem::take(&mut stacked)).spacing(SPACING),
                        );
                    }
                }
            }
        }
        if !stacked.is_empty() {
            columns = columns.push(Column::with_children(stacked).spacing(SPACING));
        }
        column![
            columns,
            text(tr(group.name))
                .font(look.font)
                .size(look::TEXT_GROUP)
                .color(look.text_muted)
                .wrapping(text::Wrapping::None),
        ]
        .align_x(Alignment::Center)
        .spacing(2)
        .padding([0, 6])
        .into()
    }

    fn ribbon_button<'a>(
        &'a self,
        window: &'a Window,
        item: &'a Item,
        index: usize,
        labels: Labels,
        look: Look,
    ) -> Element<'a, WindowEvent> {
        let state = self.item_state(window, item.action);
        let focused = window.chrome.focus == Some(index);
        let color = if !state.enabled {
            look.disabled()
        } else if state.on {
            look.accent_strong
        } else {
            look.text
        };
        let icon_alone = labels == Labels::LargeOnly && state.label.is_none();
        let label = state
            .label
            .clone()
            .unwrap_or_else(|| tr(item.label).to_string());
        let content: Element<'a, WindowEvent> = match item.size {
            ItemSize::Small if icon_alone => icon(item.icon, SMALL_ICON, color),
            ItemSize::Large => column![
                icon(item.icon, LARGE_ICON, color),
                container(
                    text(label)
                        .font(look.weight(Weight::Medium))
                        .size(look::TEXT_LARGE_BUTTON)
                        .color(color)
                        .align_x(iced::alignment::Horizontal::Center)
                        .wrapping(text::Wrapping::Word),
                )
                .max_width(LARGE_LABEL_WIDTH),
                // At least 76 pixels wide with the padding.
                Space::new().width(60),
            ]
            .spacing(4)
            .align_x(Alignment::Center)
            .into(),
            ItemSize::Small => row![
                icon(item.icon, SMALL_ICON, color),
                text(label)
                    .font(look.font)
                    .size(look::TEXT_SMALL_BUTTON)
                    .color(color)
                    .wrapping(text::Wrapping::None),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
            .into(),
        };
        let on = state.on;
        let mut press = match item.size {
            ItemSize::Large => button(container(content).center_y(Length::Fill))
                .padding([4, 8])
                .height(2.0 * SMALL_HEIGHT + SPACING),
            ItemSize::Small => button(container(content).center_y(Length::Fill))
                .padding([0, 10])
                .height(SMALL_HEIGHT),
        }
        .style(move |_, status| look.flat_button(status, 9.0, on, focused));
        if state.enabled {
            press = press.on_press(ui(UiEvent::Action(item.action)));
        }
        let tips = window
            .chrome
            .key_tips
            .as_ref()
            .filter(|tips| tips.level == TipLevel::Ribbon);
        let tip = tips
            .filter(|tips| item.key_tip.starts_with(tips.typed.as_str()))
            .map(|_| item.key_tip);
        let press = key_tip(press.into(), tip, look);
        let popup = match &window.chrome.popup {
            Some(Popup::Picker(picker, Origin::Ribbon(action))) if *action == item.action => {
                Some(self.picker(window, *picker, Origin::Ribbon(item.action), look))
            }
            _ => None,
        };
        if popup.is_some() {
            return Popover::new(press)
                .popup(popup)
                .on_dismiss(ui(UiEvent::Dismiss))
                .into();
        }
        if tips.is_some() {
            // No tooltips over key tips.
            return press;
        }
        tooltip(
            press,
            item_tooltip(item, &state, look),
            tooltip::Position::Bottom,
        )
        .delay(TOOLTIP_DELAY)
        .gap(6)
        .into()
    }
}

/// Name, shortcut, the sentence of explanation, and the state of toggles.
fn item_tooltip<'a>(item: &'a Item, state: &ItemState, look: Look) -> Element<'a, WindowEvent> {
    let mut heading = Row::new().spacing(12).push(
        text(tr(item.label))
            .font(look.weight(Weight::Semibold))
            .size(look::TEXT_STATUS)
            .color(look.text),
    );
    if let Some(shortcut) = key_bindings::shortcut_label(item.action, item.shortcut) {
        heading = heading.push(
            text(shortcut)
                .font(look.font)
                .size(look::TEXT_STATUS)
                .color(look.text_muted),
        );
    }
    let mut body = Column::new().spacing(4).push(heading).push(
        text(tr(item.explanation))
            .font(look.font)
            .size(look::TEXT_STATUS)
            .color(look.text),
    );
    if is_toggle(item.action) {
        body = body.push(
            text(if state.on {
                tr("Switched on.")
            } else {
                tr("Switched off.")
            })
            .font(look.font)
            .size(look::TEXT_STATUS)
            .color(look.text_muted),
        );
    }
    container(body)
        .padding([8, 12])
        .max_width(320)
        .style(move |_| look.menu())
        .into()
}

fn is_toggle(action: UiAction) -> bool {
    matches!(
        action,
        UiAction::FileTree
            | UiAction::Terminal
            | UiAction::Hex
            | UiAction::Whitespace
            | UiAction::LineEndingMarks
            | UiAction::WordWrap
            | UiAction::DocumentMap
            | UiAction::RecordMacro
            | UiAction::ReadOnly
            | UiAction::Follow
    )
}

/// `content` with its key tip below it, while key tips are shown.
pub(super) fn key_tip<'a>(
    content: Element<'a, WindowEvent>,
    tip: Option<&'a str>,
    look: Look,
) -> Element<'a, WindowEvent> {
    let Some(tip) = tip else {
        return content;
    };
    let badge = container(
        text(tip)
            .font(look.weight(Weight::Semibold))
            .size(look::TEXT_GROUP)
            .color(look.ribbon),
    )
    .padding([1, 5])
    .style(move |_| container::Style {
        background: Some(look.text.into()),
        border: iced::Border::default().rounded(4.0),
        ..container::Style::default()
    });
    // Floating below the lower edge, so the badge does not hide the label.
    let badge = float(badge).translate(|_, _| Vector::new(0.0, 10.0));
    stack![
        content,
        container(badge)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::End),
    ]
    .into()
}

fn document_eol(document: Option<&Document>) -> Option<LineEnding> {
    let document = document?;
    let stats = document.line_ending_stats();
    if stats.is_mixed() {
        return None;
    }
    Some(document.line_ending())
}

/// Text in the muted colour, for hints in menus.
pub(super) fn muted<'a>(content: impl text::IntoFragment<'a>, look: Look) -> text::Text<'a> {
    text(content)
        .font(look.font)
        .size(look::TEXT_STATUS)
        .color(look.text_muted)
        .wrapping(text::Wrapping::None)
}

/// The button that offers a newer release, in the accent colour, left of
/// the other header buttons; only there while one waits.
fn update_button<'a>(release: &Release, look: Look) -> Element<'a, WindowEvent> {
    let press = button(
        text(trf("Update to {}", &[&release.version]))
            .font(look.weight(Weight::Medium))
            .size(look::TEXT_STATUS)
            .wrapping(text::Wrapping::None),
    )
    .padding([6, 12])
    .on_press(WindowEvent::Update(UpdateEvent::Open))
    .style(move |_, status| look.accent_button(status, 10.0));
    let tip = header_tip(release);
    container(header_tooltip(press, tip, look))
        .padding(iced::Padding::default().right(6))
        .into()
}

/// A header button with its name below it after the tooltip delay.
pub(super) fn header_tooltip<'a>(
    content: impl Into<Element<'a, WindowEvent>>,
    name: impl text::IntoFragment<'a>,
    look: Look,
) -> Element<'a, WindowEvent> {
    let tip = container(
        text(name)
            .font(look.font)
            .size(look::TEXT_STATUS)
            .color(look.text),
    )
    .padding([6, 10])
    .style(move |_| look.menu());
    tooltip(content, tip, tooltip::Position::Bottom)
        .delay(TOOLTIP_DELAY)
        .gap(4)
        .into()
}
