//! What a window shows (docs/DESIGN.md, "Fensteraufbau"): header, ribbon
//! and tab bar on one surface in `ui.chrome`, the text below, the status
//! bar at the bottom, and a dialog over everything when a question is open.
//! With the tabs left or right, a column beside the text replaces the bar.

use iced::widget::{Column, Row, Space, Stack, column, container, row, text};
use iced::{Element, Font, Length, window};

use strax_core::TabPosition;

use super::compare_view;
use super::find_in_files::FindView;
use super::folder_view::{Focus, FolderEvent};
use super::hex;
use super::look::{self, Look};
use super::split::Split;
use super::window_frame;
use super::workspace::{Content, Tab, Window};
use super::{App, Message, WindowEvent};
use crate::editor::{CompletionMarks, DocumentMap, Editor};
use crate::focus_area::FocusArea;
use crate::fonts;
use crate::search_bar::{self, SearchBar};

impl App {
    pub fn view(&self, id: window::Id) -> Element<'_, Message> {
        let Some(window) = self.window(id) else {
            return text("").into();
        };
        let look = self.look;
        let active = window.active();
        let unavailable = active.and_then(|tab| match &tab.content {
            Content::Unavailable(reason) => Some(reason.reason.as_str()),
            _ => None,
        });
        let notice = unavailable
            .or_else(|| active.and_then(|tab| tab.notice.as_deref()))
            .or(self.notice.as_deref())
            .or(self.settings_notice.as_deref());
        let view = active.map_or(&self.empty_view, |tab| &tab.view);
        let search = self.searches.get(&id);
        // The cursor line stays below the search bar or find in files.
        let card_bottom = search
            .map(SearchBar::bottom)
            .or_else(|| window.folder_view.find.as_ref().map(|_| FindView::bottom()));
        let inset = card_bottom.map_or(0.0, |bottom| {
            (bottom + 4.0 - self.theme.padding_top).max(0.0)
        });
        let interactive = window.prompt.is_none()
            && window.settings.is_none()
            && !window.update_dialog
            && window.about.is_none()
            && !window.chrome.takes_keys();
        let terminal_focused = window.folder_view.focus == Focus::Terminal;
        let editor = Editor::new(active.and_then(Tab::document), view, notice, &self.theme)
            .interactive(interactive)
            .focused(!terminal_focused)
            .probe(&window.probe)
            .invisibles(self.invisibles())
            .line_endings(self.settings.show_line_endings)
            .wrap(self.settings.word_wrap)
            .remote(self.remote())
            .shadow(look.popup_shadow())
            .find(search.and_then(SearchBar::find_marks))
            .highlights(active.and_then(|tab| tab.syntax.highlights.as_ref()))
            .line_changes(active.map_or(&[], |tab| tab.git.changes()))
            .completion(self.completion(id).map(|list| CompletionMarks {
                words: &list.words,
                selected: list.selected,
                prefix_len: list.prefix_len,
            }))
            .top_inset(inset);
        let others = active
            .and_then(|tab| tab.notice.as_deref())
            .or(self.notice.as_deref())
            .or(self.settings_notice.as_deref());
        let content = match active.map(|tab| (&tab.content, &tab.hex)) {
            Some((_, Some(hex))) => self.hex_view(hex, others, interactive, look),
            Some((Content::Unavailable(reason), None)) if reason.binary => {
                self.binary_notice(&reason.reason, others, look)
            }
            Some((Content::Compare(comparison), None)) => {
                self.compare_view(id, window, comparison, interactive, look)
            }
            _ => {
                let editor = Element::from(editor).map(WindowEvent::Editor);
                let text = match self.other_editor(window, search, interactive, inset, look) {
                    Some(other) => split_sides(editor, other, window, look),
                    None => editor,
                };
                self.with_map(window, text)
            }
        };
        // While the file tree or find in files has the keyboard, the text
        // gets no keys; a click into it takes the keyboard back.
        let folder_view = &window.folder_view;
        let content = FocusArea::new(content)
            .keys(folder_view.editor_takes_keys())
            .on_press(
                (folder_view.focus != Focus::Text)
                    .then_some(WindowEvent::Folder(FolderEvent::Focus(Focus::Text))),
            );
        // The editor stays the first child whether or not the bar is open,
        // so its state survives.
        let mut editor = Stack::new().push(content);
        // Cards sit below the header of a comparison or the hex editor,
        // which keeps its controls.
        let below = if window.comparison().is_some() {
            compare_view::HEADER_HEIGHT + 1.0
        } else if active.is_some_and(|tab| tab.hex.is_some()) {
            hex::HEADER_HEIGHT + 1.0
        } else {
            0.0
        };
        // Find in files is no group of fields: the arrows and Enter of its
        // field reach the application, which moves through the results.
        let (card, field_group) = match self.find_in_files_card(window, look) {
            Some(card) => (Some(card), false),
            None => {
                let bar = search.map(|bar| {
                    let bar_look = search_bar::Look {
                        ui: self.theme.source.ui,
                        font: look.font,
                        shadow: look.popup_shadow(),
                    };
                    // Over the hex editor the bar finds bytes.
                    let bytes = active
                        .and_then(|tab| tab.hex.as_ref())
                        .filter(|hex| hex.editor.is_some())
                        .map(|hex| hex.find.status());
                    bar.view(bar_look, bytes).map(WindowEvent::Search)
                });
                (bar, true)
            }
        };
        if let Some(card) = card {
            // Its fields get no keys while key tips, a menu or a dialog
            // have them, and never the application's shortcuts: those go
            // on to the editor below or to the application.
            let card = FocusArea::new(card)
                .keys(interactive)
                .shortcuts(false)
                .field_group(field_group);
            editor = editor.push(container(card).padding(iced::Padding::default().top(below)));
        }

        // Nothing to shape before the fonts are there: the chrome keeps its
        // size, the text appears with the first frame that has fonts.
        let shaped = self.fonts_ready;
        let mut page = Column::new();
        if shaped {
            page = page.push(self.header(window, look));
        } else {
            page = page.push(Space::new().height(look::HEADER_HEIGHT));
        }
        // Every slot stays in place whether it is shown or not, so the
        // editor keeps its place in the widget tree and its shaped lines.
        let ribbon: Element<'_, WindowEvent> = if self.session.ribbon_collapsed {
            Space::new().into()
        } else if shaped {
            container(self.ribbon(window, look))
                .padding(iced::Padding {
                    top: 0.0,
                    right: look::RIBBON_MARGIN,
                    bottom: look::RIBBON_MARGIN,
                    left: look::RIBBON_MARGIN,
                })
                .width(Length::Fill)
                .into()
        } else {
            Space::new()
                .height(look::RIBBON_HEIGHT + look::RIBBON_MARGIN)
                .into()
        };
        page = page.push(ribbon);
        let position = self.settings.tab_position;
        // The tab bar sits above the text only; the file tree beside it
        // runs from the ribbon down to the status bar.
        let tab_bar = match position {
            TabPosition::Top if shaped => self.tab_bar(window, look),
            TabPosition::Top => Space::new().height(look::TAB_BAR_HEIGHT).into(),
            _ => Space::new().into(),
        };
        let line = container(Space::new())
            .width(Length::Fill)
            .height(1)
            .style(move |_| look.fill(look.border));
        let mut text_column = column![tab_bar, line, editor]
            .width(Length::Fill)
            .height(Length::Fill);
        // Below the text, so the editor keeps its place in the tree.
        if let Some(panel) = self.terminal_panel(window, look, interactive) {
            text_column = text_column.push(panel);
        }
        let tab_column = |side: TabPosition| -> Element<'_, WindowEvent> {
            if position == side && shaped {
                self.tab_column(window, look)
            } else {
                Space::new().into()
            }
        };
        let middle = Row::new()
            .height(Length::Fill)
            .push(self.file_tree_column(window, TabPosition::Left, look))
            .push(tab_column(TabPosition::Left))
            .push(text_column)
            .push(tab_column(TabPosition::Right))
            .push(self.file_tree_column(window, TabPosition::Right, look));
        page = page.push(middle);
        page = page.push(if shaped {
            self.status_bar(window, look)
        } else {
            Space::new().height(look::STATUS_HEIGHT).into()
        });
        let page = container(page)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| look.fill(look.chrome));
        // The editor keeps its place in the tree whether or not a dialog is
        // open, so its shaped lines survive.
        let mut layers = Stack::new().push(page);
        if let Some(quick_open) = self.quick_open_layer(window, look) {
            // As the cards in the text: its field gets no keys while key
            // tips, a menu or a dialog have them, and never the
            // application's shortcuts. No group of fields: its arrows and
            // Enter reach the application, which moves through the list.
            let quick_open = FocusArea::new(quick_open)
                .keys(interactive)
                .shortcuts(false);
            layers = layers.push(quick_open);
        }
        if let Some(dialog) = &window.settings {
            layers = layers.push(self.settings_dialog(dialog, look));
        }
        if window.update_dialog {
            layers = layers.push(self.update_dialog(look));
        }
        if let Some(dialog) = &window.about {
            layers = layers.push(self.about_dialog(window, dialog, look));
        }
        // A question (a broken theme, say) comes above the settings.
        if let Some(prompt) = &window.prompt {
            layers = layers.push(super::dialog::dialog(prompt, look));
        }
        // The edges resize the window even with a dialog open.
        if let Some(edges) = window_frame::resize_edges(window, look) {
            layers = layers.push(edges);
        }
        Element::from(layers).map(move |event| Message::Window(id, event))
    }

    /// The interface font: the system's at its fixed path, else the editor
    /// font.
    pub(super) fn interface_font(&self) -> Font {
        Font::with_name(self.interface_family.unwrap_or(fonts::EDITOR_FAMILY))
    }

    /// The chrome look for the current theme.
    pub(super) fn chrome_look(&self) -> Look {
        let shadows = !self.remote() && !self.software;
        Look::new(&self.theme.source, self.interface_font(), shadows)
    }
}

impl App {
    /// The side of the split view without the keyboard (GOAL.md, M29):
    /// the same document at another place with its parked cursors, or
    /// another tab. `None` without a split, or when the other tab shows
    /// no text (a comparison, the hex editor).
    fn other_editor<'a>(
        &'a self,
        window: &'a Window,
        search: Option<&'a SearchBar>,
        interactive: bool,
        inset: f32,
        look: Look,
    ) -> Option<Element<'a, WindowEvent>> {
        let (tab, view) = window.other_side()?;
        if tab.hex.is_some() || matches!(tab.content, Content::Compare(_)) {
            return None;
        }
        let same = window.split.as_ref().is_some_and(Split::same);
        let notice = match &tab.content {
            Content::Unavailable(reason) => Some(reason.reason.as_str()),
            _ => tab.notice.as_deref(),
        };
        let editor = Editor::new(tab.document(), view, notice, &self.theme)
            .interactive(interactive)
            .focused(false)
            .follows(false)
            .parked(same)
            .invisibles(self.invisibles())
            .line_endings(self.settings.show_line_endings)
            .wrap(self.settings.word_wrap)
            .remote(self.remote())
            .shadow(look.popup_shadow())
            .highlights(tab.syntax.highlights.as_ref())
            .line_changes(tab.git.changes())
            .find(search.and_then(SearchBar::find_marks))
            .top_inset(inset);
        Some(Element::from(editor).map(WindowEvent::OtherEditor))
    }
}

impl App {
    /// The text area with the document map at its right edge, when it is
    /// turned on and the active tab shows text (GOAL.md, M30). With the
    /// split view it shows the side with the keyboard; it stays at the
    /// window's edge so the sides keep their widths when the keyboard
    /// moves.
    fn with_map<'a>(
        &'a self,
        window: &'a Window,
        text: Element<'a, WindowEvent>,
    ) -> Element<'a, WindowEvent> {
        let shown = window.tabs.active_id().and_then(|id| {
            let tab = window.tabs.get(id)?;
            Some((id, tab, tab.document()?))
        });
        let Some((id, tab, document)) = shown.filter(|_| self.settings.document_map) else {
            return text;
        };
        let map = DocumentMap::new(id, document, &tab.view, &self.theme, WindowEvent::MapLines)
            .highlights(tab.syntax.highlights.as_ref());
        row![text, map].into()
    }
}

/// Both sides of the split view with a line between them; the active tab
/// on its side.
fn split_sides<'a>(
    active: Element<'a, WindowEvent>,
    other: Element<'a, WindowEvent>,
    window: &Window,
    look: Look,
) -> Element<'a, WindowEvent> {
    let line = container(Space::new())
        .width(1)
        .height(Length::Fill)
        .style(move |_| look.fill(look.border));
    let active_right = window
        .split
        .as_ref()
        .is_some_and(|split| split.active_right);
    if active_right {
        row![other, line, active].into()
    } else {
        row![active, line, other].into()
    }
}
