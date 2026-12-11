//! Menus and pickers: the menu with its recent files, the small
//! choices of the ribbon and the status bar (character set, language, line
//! ending, indentation …), the context menu of a tab and the list of all
//! tabs. They are built only while open.

use iced::font::Weight;
use iced::widget::{Column, Space, button, column, container, row, scrollable, text};
use iced::{Alignment, Element, Length};

use strax_app::icons::Icon;
use strax_app::key_bindings;
use strax_app::locale::{tr, trf};
use strax_app::paths;
use strax_app::ribbon::{Item, MENU, Shortcut, UiAction};
use strax_app::tabs::{TabId, folder_hints};
use strax_core::{
    Case, Checksum, DateFormat, Indentation, Language, LineEnding, TextEncoding, Transform,
};

use super::bookmarks::BookmarkEvent;
use super::chrome::{EncodingUse, Origin, Picker, Popup, TabCommand, TipLevel, UiEvent};
use super::compare::CompareEvent;
use super::insert::InsertEvent;
use super::look::{self, Look};
use super::ribbon_view::{key_tip, muted, ui};
use super::workspace::{Content, Tab, Window};
use super::{App, WindowEvent};
use crate::icon::icon;

const MENU_WIDTH: f32 = 330.0;
const PICKER_WIDTH: f32 = 250.0;
const LIST_HEIGHT: f32 = 380.0;
/// The bookmarks picker: ten entries and two headings.
const BOOKMARKS_HEIGHT: f32 = 420.0;
/// The height of one entry with the space after it.
const ENTRY_HEIGHT: f32 = 34.0;

/// One entry of a menu.
struct Entry<'a> {
    icon: Option<Icon>,
    label: String,
    /// Shortcut or a hint, right-aligned and muted.
    hint: Option<String>,
    /// `None` draws the entry disabled.
    event: Option<WindowEvent>,
    checked: bool,
    key_tip: Option<&'a str>,
}

impl<'a> Entry<'a> {
    fn new(label: impl Into<String>, event: WindowEvent) -> Self {
        Self {
            icon: None,
            label: label.into(),
            hint: None,
            event: Some(event),
            checked: false,
            key_tip: None,
        }
    }

    fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Draws the entry disabled unless `enabled`.
    fn enabled(mut self, enabled: bool) -> Self {
        if !enabled {
            self.event = None;
        }
        self
    }

    fn view(self, look: Look) -> Element<'a, WindowEvent> {
        let enabled = self.event.is_some();
        let color = if enabled { look.text } else { look.disabled() };
        let checked = self.checked;
        let mark: Element<'a, WindowEvent> = match self.icon {
            Some(glyph) => icon(glyph, 19.0, color),
            None if checked => text("✓")
                .font(look.font)
                .size(look::TEXT_UI)
                .color(look.accent)
                .width(19)
                .into(),
            None => Space::new().width(19).into(),
        };
        let mut line = row![
            mark,
            text(self.label)
                .font(look.weight(if checked {
                    Weight::Semibold
                } else {
                    Weight::Normal
                }))
                .size(look::TEXT_SMALL_BUTTON)
                .color(color)
                .wrapping(text::Wrapping::None),
            Space::new().width(Length::Fill),
        ]
        .spacing(10)
        .align_y(Alignment::Center);
        if let Some(hint) = self.hint {
            line = line.push(muted(hint, look));
        }
        let mut entry = button(line)
            .width(Length::Fill)
            .padding([7, 10])
            .style(move |_, status| look.flat_button(status, 7.0, false, false));
        if let Some(event) = self.event {
            entry = entry.on_press(event);
        }
        key_tip(entry.into(), self.key_tip, look)
    }
}

fn separator<'a>(look: Look) -> Element<'a, WindowEvent> {
    container(
        container(Space::new())
            .width(Length::Fill)
            .height(1)
            .style(move |_| look.fill(look.border)),
    )
    .padding([4, 8])
    .into()
}

fn heading<'a>(content: impl text::IntoFragment<'a>, look: Look) -> Element<'a, WindowEvent> {
    container(muted(content, look)).padding([6, 10]).into()
}

/// A menu card of `width` with `entries`; long lists scroll.
fn card<'a>(
    entries: Vec<Element<'a, WindowEvent>>,
    width: f32,
    look: Look,
) -> Element<'a, WindowEvent> {
    card_up_to(entries, width, LIST_HEIGHT, look)
}

/// A menu card that grows up to `max_height` before it scrolls.
fn card_up_to<'a>(
    entries: Vec<Element<'a, WindowEvent>>,
    width: f32,
    max_height: f32,
    look: Look,
) -> Element<'a, WindowEvent> {
    let list = Column::with_children(entries).spacing(1).padding(6);
    container(
        scrollable(list)
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(4).scroller_width(4),
            ))
            .height(Length::Shrink),
    )
    .width(width)
    .max_height(max_height)
    .style(move |_| look.menu())
    .into()
}

impl App {
    /// The menu (DESIGN.md, "Das Datei-Menü").
    pub(super) fn main_menu<'a>(
        &'a self,
        window: &'a Window,
        look: Look,
    ) -> Element<'a, WindowEvent> {
        let recent_open = matches!(window.chrome.popup, Some(Popup::Menu { recent: true }));
        let tips = window
            .chrome
            .key_tips
            .as_ref()
            .filter(|tips| tips.level == TipLevel::Menu);
        let entries = MENU
            .iter()
            .map(|entry| match entry {
                None => separator(look),
                Some(item) => {
                    let tip = tips
                        .filter(|tips| item.key_tip.starts_with(tips.typed.as_str()))
                        .map(|_| item.key_tip);
                    self.menu_entry(window, item, tip, look)
                }
            })
            .collect();
        // The menu is short enough to show whole; only the window
        // limits it.
        let menu = card_up_to(entries, MENU_WIDTH, f32::INFINITY, look);
        if !recent_open {
            return menu;
        }
        // The recent files sit beside the menu in the same popup, level with
        // their entry. As a popup of their own they would be an overlay in
        // an overlay, and iced then takes the cursor position only from the
        // inner one: the menu would let clicks and hovering through.
        let recent_entry = MENU
            .iter()
            .position(|entry| entry.is_some_and(|item| item.action == UiAction::OpenRecent))
            .unwrap_or(0);
        let offset = recent_entry as f32 * ENTRY_HEIGHT;
        row![
            menu,
            column![Space::new().height(offset), self.recent_files(look)],
        ]
        .spacing(6)
        .into()
    }

    fn menu_entry<'a>(
        &'a self,
        window: &'a Window,
        item: &'a Item,
        tip: Option<&'a str>,
        look: Look,
    ) -> Element<'a, WindowEvent> {
        let state = self.item_state(window, item.action);
        let event = match item.action {
            UiAction::OpenRecent => Some(ui(UiEvent::Toggle(Popup::Menu { recent: true }))),
            _ => state.enabled.then(|| ui(UiEvent::Action(item.action))),
        };
        let hint = match item.action {
            UiAction::OpenRecent => Some("▸".to_string()),
            // A switched-on toggle says so.
            _ if state.on => Some(tr("On").to_string()),
            _ => key_bindings::shortcut_label(item.action, item.shortcut),
        };
        // A release that waits is named in the menu too.
        let label = match (item.action, self.offered_release()) {
            (UiAction::Updates, Some(release)) => trf("Update to {} …", &[&release.version]),
            _ => tr(item.label).to_string(),
        };
        Entry {
            icon: Some(item.icon),
            label,
            hint,
            event,
            checked: state.on,
            key_tip: tip,
        }
        .view(look)
    }

    fn recent_files<'a>(&'a self, look: Look) -> Element<'a, WindowEvent> {
        let files = &self.session.recent_files;
        if files.is_empty() {
            return card(vec![heading(tr("No recent files"), look)], MENU_WIDTH, look);
        }
        let entries = files
            .iter()
            .map(|path| {
                // A copy of a server file is named by server and folder.
                let server = self
                    .remote_folders
                    .as_ref()
                    .and_then(|folders| folders.file_of(path));
                let folder = match server {
                    Some(file) => file.short_folder_label(),
                    None => path
                        .parent()
                        .map(|folder| paths::label(folder).to_string())
                        .unwrap_or_default(),
                };
                Entry::new(paths::label(path), ui(UiEvent::OpenRecent(path.clone())))
                    .hint(folder)
                    .view(look)
            })
            .collect();
        card(entries, 420.0, look)
    }

    /// A picker of the ribbon, the status bar or the menu.
    pub(super) fn picker<'a>(
        &'a self,
        window: &'a Window,
        picker: Picker,
        origin: Origin,
        look: Look,
    ) -> Element<'a, WindowEvent> {
        let document = self.focused_tab_in(window).and_then(Tab::document);
        let choose = |event: UiEvent| ui(event);
        let entries: Vec<Element<'a, WindowEvent>> = match picker {
            Picker::Numbers => return self.number_form(look),
            Picker::Bookmarks => self.bookmark_entries(window, document, look),
            Picker::DateTime => {
                let now = strax_app::local_time::now();
                DateFormat::ALL
                    .iter()
                    .map(|&format| {
                        Entry::new(
                            format.write(now),
                            choose(UiEvent::Insert(InsertEvent::Date(format))),
                        )
                        .view(look)
                    })
                    .collect()
            }
            Picker::Checksum => {
                let selected = document.is_some_and(|document| {
                    document
                        .selections()
                        .iter()
                        .any(|selection| !selection.is_empty())
                });
                let mut entries = vec![heading(
                    if selected {
                        tr("Of the selection (UTF-8)")
                    } else {
                        tr("Of the text as saving writes it")
                    },
                    look,
                )];
                entries.extend(Checksum::ALL.iter().map(|&kind| {
                    Entry::new(
                        kind.name(),
                        choose(UiEvent::Insert(InsertEvent::Checksum(kind))),
                    )
                    .view(look)
                }));
                entries
            }
            Picker::EncodingChoice => vec![
                Entry::new(
                    tr("Reopen with character set …"),
                    choose(UiEvent::Toggle(Popup::Picker(
                        Picker::Encoding(EncodingUse::Reopen),
                        origin,
                    ))),
                )
                // Only a file on disk can be read again.
                .enabled(document.is_some_and(|document| document.path().is_some()))
                .view(look),
                Entry::new(
                    tr("Save with character set …"),
                    choose(UiEvent::Toggle(Popup::Picker(
                        Picker::Encoding(EncodingUse::Save),
                        origin,
                    ))),
                )
                .view(look),
            ],
            Picker::Encoding(use_) => self.encoding_entries(document, use_, look),
            Picker::Language => {
                let current = document.map(strax_core::Document::language);
                let mut entries = vec![
                    Entry::new(tr("Detect automatically"), choose(UiEvent::Language(None)))
                        .view(look),
                    separator(look),
                ];
                let mut languages: Vec<Language> = Language::ALL.to_vec();
                languages.extend(Language::custom_languages());
                languages.sort_by_key(|language| language.name().to_lowercase());
                entries.extend(languages.into_iter().map(|language| {
                    Entry::new(language.name(), choose(UiEvent::Language(Some(language))))
                        .checked(current == Some(language))
                        .view(look)
                }));
                entries.push(separator(look));
                entries.push(
                    Entry::new(tr("Define a language …"), choose(UiEvent::DefineLanguage))
                        .view(look),
                );
                entries
            }
            Picker::LineEnding => {
                let mut entries = Vec::new();
                if let Some(document) = document {
                    let stats = document.line_ending_stats();
                    if stats.is_mixed() {
                        let counts = [LineEnding::Lf, LineEnding::CrLf, LineEnding::Cr]
                            .into_iter()
                            .filter(|ending| stats.count(*ending) > 0)
                            .map(|ending| {
                                format!("{} {}", stats.count(ending), ending_name(ending))
                            })
                            .collect::<Vec<_>>()
                            .join(", ");
                        entries.push(heading(trf("Mixed: {}", &[&counts]), look));
                        if let Some(line) = document.first_deviating_line() {
                            entries.push(heading(
                                trf("First different line: {}", &[&(line + 1)]),
                                look,
                            ));
                        }
                        entries.push(separator(look));
                    }
                }
                let current = document
                    .filter(|document| !document.line_ending_stats().is_mixed())
                    .map(strax_core::Document::line_ending);
                entries.extend(
                    [
                        (LineEnding::Lf, tr("Linux and macOS")),
                        (LineEnding::CrLf, "Windows"),
                        (LineEnding::Cr, tr("Classic Mac OS")),
                    ]
                    .into_iter()
                    .map(|(ending, hint)| {
                        Entry::new(
                            trf("Convert to {}", &[&ending_name(ending)]),
                            choose(UiEvent::LineEnding(ending)),
                        )
                        .hint(hint)
                        .checked(current == Some(ending))
                        .view(look)
                    }),
                );
                entries
            }
            Picker::Indentation => {
                let current = document.map(strax_core::Document::indentation);
                let width = current.map_or(4, Indentation::width);
                let mut entries = vec![
                    Entry::new(
                        trf("Indent with spaces ({})", &[&width]),
                        choose(UiEvent::Indentation(Indentation::Spaces(width))),
                    )
                    .checked(matches!(current, Some(Indentation::Spaces(_))))
                    .view(look),
                    Entry::new(
                        trf("Indent with tabs ({})", &[&width]),
                        choose(UiEvent::Indentation(Indentation::Tabs(width))),
                    )
                    .checked(matches!(current, Some(Indentation::Tabs(_))))
                    .view(look),
                    separator(look),
                ];
                entries.extend(width_entries(current, look));
                entries
            }
            Picker::IndentWidth => {
                width_entries(document.map(strax_core::Document::indentation), look)
            }
            Picker::Case => vec![
                Entry::new(tr("UPPER CASE"), choose(UiEvent::Case(Case::Upper))).view(look),
                Entry::new(tr("lower case"), choose(UiEvent::Case(Case::Lower))).view(look),
            ],
            Picker::SortOrder => vec![
                Entry::new(
                    tr("Sort A to Z"),
                    choose(UiEvent::Sort { descending: false }),
                )
                .view(look),
                Entry::new(
                    tr("Sort Z to A"),
                    choose(UiEvent::Sort { descending: true }),
                )
                .view(look),
            ],
            Picker::Base64 => vec![
                Entry::new(
                    tr("Encode as Base64"),
                    choose(UiEvent::Transform(Transform::Base64Encode)),
                )
                .view(look),
                Entry::new(
                    tr("Decode Base64"),
                    choose(UiEvent::Transform(Transform::Base64Decode)),
                )
                .view(look),
            ],
            Picker::Url => vec![
                Entry::new(
                    tr("URL-encode"),
                    choose(UiEvent::Transform(Transform::UrlEncode)),
                )
                .view(look),
                Entry::new(
                    tr("URL-decode"),
                    choose(UiEvent::Transform(Transform::UrlDecode)),
                )
                .view(look),
            ],
            Picker::Zoom => {
                vec![Entry::new(tr("Reset to 100 %"), choose(UiEvent::ZoomReset)).view(look)]
            }
            Picker::CompareTab => compare_tab_entries(window, look),
        };
        let width = match picker {
            Picker::Encoding(_)
            | Picker::EncodingChoice
            | Picker::LineEnding
            | Picker::DateTime
            | Picker::Bookmarks
            | Picker::CompareTab => MENU_WIDTH,
            _ => PICKER_WIDTH,
        };
        // The bookmark commands are one short list: all of it, unscrolled.
        let height = match picker {
            Picker::Bookmarks => BOOKMARKS_HEIGHT,
            _ => LIST_HEIGHT,
        };
        card_up_to(entries, width, height, look)
    }

    /// Home › Find › Bookmarks: jumping, marking, and the bookmarked lines.
    fn bookmark_entries<'a>(
        &'a self,
        window: &'a Window,
        document: Option<&strax_core::Document>,
        look: Look,
    ) -> Vec<Element<'a, WindowEvent>> {
        let any = document.is_some_and(|document| !document.bookmarks().is_empty());
        let writable = document.is_some_and(|document| !document.is_read_only());
        let entry = |label: String, event: BookmarkEvent, enabled: bool| {
            Entry::new(label, ui(UiEvent::Bookmark(event))).enabled(enabled && document.is_some())
        };
        let key = |command: bool, shift: bool| {
            Shortcut {
                command,
                shift,
                alt: false,
                key: "F2",
                after: None,
            }
            .label()
        };
        // The search bar belongs to the window, which the view knows only
        // as a reference.
        let search = self
            .windows
            .iter()
            .find(|(_, open)| std::ptr::eq(open, window))
            .and_then(|(id, _)| self.search_text(*id));
        let matches = match search {
            Some(text) => trf("Lines with “{}”", &[&shortened(text, 24)]),
            None => tr("Lines with matches …").to_string(),
        };
        vec![
            entry(tr("Set or remove").into(), BookmarkEvent::Toggle, true)
                .hint(key(true, false))
                .view(look),
            entry(tr("Next").into(), BookmarkEvent::Next, any)
                .hint(key(false, false))
                .view(look),
            entry(tr("Previous").into(), BookmarkEvent::Previous, any)
                .hint(key(false, true))
                .view(look),
            heading(tr("Mark"), look),
            entry(matches, BookmarkEvent::LinesWithMatches, true).view(look),
            entry(tr("Invert").into(), BookmarkEvent::Invert, true).view(look),
            entry(tr("Remove all").into(), BookmarkEvent::Clear, any).view(look),
            heading(tr("Bookmarked lines"), look),
            entry(tr("Copy").into(), BookmarkEvent::Copy, any).view(look),
            entry(tr("Cut").into(), BookmarkEvent::Cut, any && writable).view(look),
            entry(tr("Delete").into(), BookmarkEvent::Delete, any && writable).view(look),
            entry(
                tr("Delete the other lines").into(),
                BookmarkEvent::DeleteOthers,
                any && writable,
            )
            .view(look),
        ]
    }

    fn encoding_entries<'a>(
        &'a self,
        document: Option<&strax_core::Document>,
        use_: EncodingUse,
        look: Look,
    ) -> Vec<Element<'a, WindowEvent>> {
        let current = document.map(|document| document.encoding().encoding);
        let entry = |encoding: TextEncoding| {
            Entry::new(encoding.name(), ui(UiEvent::Encoding(use_, encoding)))
                .checked(current == Some(encoding))
                .view(look)
        };
        let mut entries = vec![heading(
            match use_ {
                EncodingUse::Reopen => tr("Read the file again as"),
                EncodingUse::Save => tr("Convert and save as"),
            },
            look,
        )];
        let recent: Vec<TextEncoding> = self
            .session
            .recent_encodings
            .iter()
            .filter_map(|name| TextEncoding::from_name(name))
            .collect();
        if !recent.is_empty() {
            entries.extend(recent.iter().copied().map(entry));
            entries.push(separator(look));
        }
        entries.extend(
            TextEncoding::all()
                .into_iter()
                .filter(|encoding| !recent.contains(encoding))
                .map(entry),
        );
        entries
    }

    /// The context menu of a tab.
    pub(super) fn tab_menu<'a>(
        &'a self,
        window: &'a Window,
        tab: TabId,
        look: Look,
    ) -> Element<'a, WindowEvent> {
        let has_path = window.tabs.get(tab).is_some_and(|tab| tab.path.is_some());
        let command = |command: TabCommand| ui(UiEvent::Tab(tab, command));
        let mut copy = Entry::new(tr("Copy path"), command(TabCommand::CopyPath));
        if !has_path {
            copy.event = None;
        }
        let mut compare = Entry::new(
            tr("Compare with active tab"),
            WindowEvent::Compare(CompareEvent::WithTab(tab)),
        );
        if !comparable(window, tab) {
            compare.event = None;
        }
        let entries = vec![
            Entry::new(tr("Close"), command(TabCommand::Close))
                .hint(Shortcut::command("W").label())
                .view(look),
            Entry::new(tr("Close others"), command(TabCommand::CloseOthers)).view(look),
            Entry::new(
                tr("Close tabs to the right"),
                command(TabCommand::CloseToTheRight),
            )
            .view(look),
            Entry::new(tr("Close saved tabs"), command(TabCommand::CloseSaved)).view(look),
            separator(look),
            copy.view(look),
            compare.view(look),
            Entry::new(tr("Show beside"), command(TabCommand::ShowBeside)).view(look),
        ];
        card(entries, PICKER_WIDTH + 30.0, look)
    }

    /// Every tab of the window, for many tabs.
    pub(super) fn tab_list<'a>(
        &'a self,
        window: &'a Window,
        look: Look,
    ) -> Element<'a, WindowEvent> {
        let active = window.tabs.active_id();
        let paths: Vec<_> = window
            .tabs
            .iter()
            .map(|(_, tab)| tab.path.as_deref())
            .collect();
        let hints = folder_hints(&paths);
        let entries = window
            .tabs
            .iter()
            .zip(hints)
            .map(|((id, tab), hint)| {
                let mut entry =
                    Entry::new(tab.label(), WindowEvent::SelectTab(id)).checked(Some(id) == active);
                let dirty = if tab.is_dirty() { "●  " } else { "" };
                entry.hint = Some(format!("{dirty}{}", hint.unwrap_or_default()));
                entry.view(look)
            })
            .collect();
        card(entries, MENU_WIDTH, look)
    }
}

/// Whether tab `other` can be compared with the active tab: both are
/// documents, not comparisons, and not the same tab.
fn comparable(window: &Window, other: TabId) -> bool {
    let is_document = |id: TabId| {
        window
            .tabs
            .get(id)
            .is_some_and(|tab| !matches!(tab.content, Content::Compare(_)))
    };
    window
        .tabs
        .active_id()
        .is_some_and(|active| active != other && is_document(active) && is_document(other))
}

/// "Compare with tab": the other tabs of the window, with their folders
/// where names repeat.
fn compare_tab_entries<'a>(window: &'a Window, look: Look) -> Vec<Element<'a, WindowEvent>> {
    let others: Vec<(TabId, &Tab)> = window
        .tabs
        .iter()
        .filter(|(id, _)| comparable(window, *id))
        .collect();
    if others.is_empty() {
        return vec![heading(tr("No other tab to compare with"), look)];
    }
    let paths: Vec<_> = others.iter().map(|(_, tab)| tab.path.as_deref()).collect();
    let mut entries = vec![heading(tr("Compare this tab with"), look)];
    entries.extend(
        others
            .iter()
            .zip(folder_hints(&paths))
            .map(|((id, tab), hint)| {
                let mut entry = Entry::new(
                    tab.label(),
                    WindowEvent::Compare(CompareEvent::WithTab(*id)),
                );
                entry.hint = hint;
                entry.view(look)
            }),
    );
    entries
}

fn width_entries<'a>(current: Option<Indentation>, look: Look) -> Vec<Element<'a, WindowEvent>> {
    [2, 3, 4, 8]
        .into_iter()
        .map(|width| {
            let indentation = match current {
                Some(Indentation::Tabs(_)) => Indentation::Tabs(width),
                _ => Indentation::Spaces(width),
            };
            Entry::new(
                trf("Width {}", &[&width]),
                ui(UiEvent::Indentation(indentation)),
            )
            .checked(current.map(Indentation::width) == Some(width))
            .view(look)
        })
        .collect()
}

/// LF, CRLF or CR.
pub(super) fn ending_name(ending: LineEnding) -> &'static str {
    match ending {
        LineEnding::Lf => "LF",
        LineEnding::CrLf => "CRLF",
        LineEnding::Cr => "CR",
    }
}

/// `text` cut to at most `limit` characters, with an ellipsis when cut.
fn shortened(text: &str, limit: usize) -> String {
    match text.char_indices().nth(limit) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_string(),
    }
}
