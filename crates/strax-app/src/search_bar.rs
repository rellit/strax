//! The search bar (docs/DESIGN.md, "Suchleiste"): a card floating at the top
//! right of the editor with the search field and its match counter, the
//! options, an optional replace row, and the same card asking for a line
//! number (Go to line). Over the hex editor it finds bytes (GOAL.md, M20):
//! hex digits or text, and where the search stands instead of a count.
//!
//! The bar holds the query; the application applies the core's search
//! commands to the document and counts matches on another thread, so a
//! large file never blocks typing in the field.

use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

use iced::widget::{Id, button, column, container, row, text, text_input};
use iced::{Background, Border, Color, Element, Font, Length, Padding, Shadow, Theme};
use iced::{alignment, border};

use strax_app::locale::{tr, trf};
use strax_app::tabs::TabId;
use strax_core::{Matcher, SearchError, SearchQuery, UiColors};

use crate::editor::FindMarks;
use crate::theme::color;

/// Distance of the card from the top and right edge of the editor.
const MARGIN: f32 = 12.0;
const CARD_PADDING: f32 = 8.0;
const CARD_RADIUS: f32 = 14.0;
const FIELD_HEIGHT: f32 = 42.0;
const FIELD_WIDTH: f32 = 300.0;
const FIELD_BORDER: f32 = 1.5;
const BUTTON_SIZE: f32 = 34.0;
const SPACING: f32 = 6.0;
const TEXT_SIZE: f32 = 14.5;
const COUNTER_SIZE: f32 = 13.0;

/// The search field; Ctrl+F focuses it and selects its text.
pub const FIND_FIELD: &str = "strax-search-find";
/// The replace field.
pub const REPLACE_FIELD: &str = "strax-search-replace";
/// The line number field of Go to line.
pub const LINE_FIELD: &str = "strax-search-line";

/// What the bar asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Find,
    /// Find with the replace row.
    Replace,
    GoToLine,
}

/// A search option button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchOption {
    MatchCase,
    WholeWord,
    Regex,
}

/// What the bar reports.
#[derive(Debug, Clone)]
pub enum SearchEvent {
    Pattern(String),
    Replacement(String),
    Line(String),
    Toggle(SearchOption),
    Next,
    Previous,
    /// Enter in the search field; with Shift it goes back.
    Submit,
    /// Enter in the line field.
    GoToLine,
    ReplaceNext,
    ReplaceAll,
    /// Shows or hides the replace row.
    ToggleReplace,
    /// In the hex editor: the search text is hex digits, or text.
    ToggleHexDigits,
    Close,
    /// A count from the counting thread.
    Counted(Count),
}

/// What a count was made for: a change of any part makes it stale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountKey {
    /// The tab whose document was counted.
    pub tab: TabId,
    /// `Document::text_revision` of the counted text.
    pub text_revision: u64,
    /// `SearchBar::generation` of the counted query.
    pub generation: u64,
    /// The primary selection, which is the current match if it is one.
    pub selection: Range<usize>,
}

/// How many matches the document has, and which one is selected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Count {
    /// What was counted.
    pub key: CountKey,
    /// The number of matches in the whole document.
    pub total: usize,
    /// 1-based number of the match the primary selection covers.
    pub current: Option<usize>,
}

/// The state of one window's search bar.
#[derive(Debug)]
pub struct SearchBar {
    /// Find, Replace or Go to line.
    pub mode: Mode,
    /// The pattern and the search options.
    pub query: SearchQuery,
    /// The text of the replace field.
    pub replacement: String,
    /// The text of the Go to line field.
    pub line: String,
    /// The compiled query, or why it cannot be used.
    matcher: Result<Matcher, SearchError>,
    /// Changes with every change of the query.
    pub generation: u64,
    /// The last finished count.
    pub count: Option<Count>,
    /// The count running in the background, if any.
    pub counting: Option<CountKey>,
    /// Numbers the counts asked for; a counting thread stops when a newer
    /// one was asked for.
    pub latest_count: Arc<AtomicU64>,
    /// The bar has the keyboard, though perhaps none of its fields (after
    /// a click on an option): Tab in the text then goes back to the bar.
    pub focused: bool,
    /// In the hex editor the search text is hex digits rather than text.
    pub hex_digits: bool,
}

/// Counts the matches in `text` and finds the 1-based number of the one
/// that covers exactly `selection` (char indices). Returns `None` when
/// `cancelled` says so before the end.
pub fn count_matches(
    text: &str,
    matcher: &Matcher,
    selection: Range<usize>,
    cancelled: impl Fn() -> bool,
) -> Option<(usize, Option<usize>)> {
    let mut total = 0;
    let mut current = None;
    // Chars are only counted up to the selection.
    let mut looking = !selection.is_empty();
    let (mut byte, mut chars) = (0, 0);
    for range in matcher.find_in(text) {
        total += 1;
        if total % 4096 == 0 && cancelled() {
            return None;
        }
        if !looking {
            continue;
        }
        chars += text[byte..range.start].chars().count();
        byte = range.start;
        if chars >= selection.start {
            looking = false;
            let len = text[range].chars().count();
            if chars == selection.start && chars + len == selection.end {
                current = Some(total);
            }
        }
    }
    Some((total, current))
}

impl SearchBar {
    /// A bar in `mode` with an empty query.
    pub fn new(mode: Mode) -> Self {
        Self {
            mode,
            query: SearchQuery::default(),
            replacement: String::new(),
            line: String::new(),
            matcher: Err(SearchError::EmptyPattern),
            generation: 0,
            count: None,
            counting: None,
            latest_count: Arc::default(),
            focused: true,
            hex_digits: true,
        }
    }

    /// Replaces the search text.
    pub fn set_pattern(&mut self, pattern: String) {
        self.query.pattern = pattern;
        self.compile();
    }

    /// Switches a search option.
    pub fn toggle(&mut self, option: SearchOption) {
        let flag = match option {
            SearchOption::MatchCase => &mut self.query.match_case,
            SearchOption::WholeWord => &mut self.query.whole_word,
            SearchOption::Regex => &mut self.query.regex,
        };
        *flag = !*flag;
        self.compile();
    }

    fn compile(&mut self) {
        self.matcher = self.query.compile();
        self.generation += 1;
    }

    /// The compiled query, if it can be used.
    pub fn matcher(&self) -> Option<&Matcher> {
        self.matcher.as_ref().ok()
    }

    /// The matches for the editor to highlight; none while asking for a line.
    pub fn find_marks(&self) -> Option<FindMarks<'_>> {
        if self.mode == Mode::GoToLine {
            return None;
        }
        self.matcher().map(|matcher| FindMarks {
            matcher,
            generation: self.generation,
        })
    }

    /// Pixels from the top of the editor to the bottom of the card.
    pub fn bottom(&self) -> f32 {
        let rows = if self.mode == Mode::Replace { 2.0 } else { 1.0 };
        MARGIN + 2.0 * (CARD_PADDING + 1.0) + rows * FIELD_HEIGHT + (rows - 1.0) * SPACING
    }

    /// The text inside the search field on the right.
    fn counter(&self) -> String {
        if self.query.pattern.is_empty() {
            return String::new();
        }
        if let Err(SearchError::InvalidPattern(_)) = &self.matcher {
            return tr("Invalid").into();
        }
        match &self.count {
            None => "…".into(),
            Some(Count { total: 0, .. }) => tr("No matches").into(),
            Some(Count {
                total,
                current: Some(current),
                ..
            }) => trf("{} of {}", &[current, total]),
            Some(Count { total: 1, .. }) => tr("1 match").into(),
            Some(Count { total, .. }) => trf("{} matches", &[total]),
        }
    }

    /// The bar at the top right of an area of the editor's size; over the
    /// hex editor `bytes` says where its search stands, and the bar finds
    /// bytes.
    pub fn view<'a>(&'a self, look: Look, bytes: Option<&'a str>) -> Element<'a, SearchEvent> {
        let rows = match (self.mode, bytes) {
            (_, Some(status)) => column![self.bytes_row(look, status)],
            (Mode::GoToLine, None) => column![self.line_row(look)],
            (Mode::Find, None) => column![self.find_row(look)],
            (Mode::Replace, None) => column![self.find_row(look), self.replace_row(look)],
        }
        .spacing(SPACING);
        let card = container(rows)
            .padding(CARD_PADDING)
            .style(move |_| container::Style {
                background: Some(Background::Color(look.ui_color(look.ui.chrome))),
                border: Border::default()
                    .rounded(CARD_RADIUS)
                    .width(1)
                    .color(look.ui_color(look.ui.border)),
                shadow: look.shadow,
                ..container::Style::default()
            });
        container(card)
            .width(Length::Fill)
            .align_x(alignment::Horizontal::Right)
            .padding(Padding::new(MARGIN))
            .into()
    }

    fn find_row(&self, look: Look) -> Element<'_, SearchEvent> {
        let input = text_input(tr("Find"), &self.query.pattern)
            .id(Id::new(FIND_FIELD))
            .on_input(SearchEvent::Pattern)
            .on_submit(SearchEvent::Submit);
        let field = field(input, Some(self.counter()), look);
        let options = [
            ("Aa", SearchOption::MatchCase, self.query.match_case),
            ("ab", SearchOption::WholeWord, self.query.whole_word),
            (".*", SearchOption::Regex, self.query.regex),
        ]
        .map(|(label, option, on)| icon_button(label, SearchEvent::Toggle(option), on, look));
        let [case, word, regex] = options;
        let replace_on = self.mode == Mode::Replace;
        let toggle_replace = if replace_on { "▴" } else { "▾" };
        row![
            field,
            icon_button("↑", SearchEvent::Previous, false, look),
            icon_button("↓", SearchEvent::Next, false, look),
            case,
            word,
            regex,
            icon_button(toggle_replace, SearchEvent::ToggleReplace, replace_on, look),
            icon_button("×", SearchEvent::Close, false, look),
        ]
        .spacing(SPACING)
        .align_y(alignment::Vertical::Center)
        .into()
    }

    /// Find in the hex editor: the field, the way back and forward, and
    /// whether the text is hex digits.
    fn bytes_row<'a>(&'a self, look: Look, status: &'a str) -> Element<'a, SearchEvent> {
        let placeholder = if self.hex_digits {
            tr("Hex digits, such as 48 65")
        } else {
            tr("Text")
        };
        let input = text_input(placeholder, &self.query.pattern)
            .id(Id::new(FIND_FIELD))
            .on_input(SearchEvent::Pattern)
            .on_submit(SearchEvent::Submit);
        let counter = (!status.is_empty()).then(|| status.to_owned());
        row![
            field(input, counter, look),
            icon_button("↑", SearchEvent::Previous, false, look),
            icon_button("↓", SearchEvent::Next, false, look),
            icon_button("0x", SearchEvent::ToggleHexDigits, self.hex_digits, look),
            icon_button("×", SearchEvent::Close, false, look),
        ]
        .spacing(SPACING)
        .align_y(alignment::Vertical::Center)
        .into()
    }

    fn replace_row(&self, look: Look) -> Element<'_, SearchEvent> {
        let input = text_input(tr("Replace"), &self.replacement)
            .id(Id::new(REPLACE_FIELD))
            .on_input(SearchEvent::Replacement)
            .on_submit(SearchEvent::ReplaceNext);
        row![
            field(input, None, look),
            text_button(tr("Replace"), SearchEvent::ReplaceNext, look),
            text_button(tr("All"), SearchEvent::ReplaceAll, look),
        ]
        .spacing(SPACING)
        .align_y(alignment::Vertical::Center)
        .into()
    }

    fn line_row(&self, look: Look) -> Element<'_, SearchEvent> {
        let input = text_input(tr("Go to line, or line:column"), &self.line)
            .id(Id::new(LINE_FIELD))
            .on_input(SearchEvent::Line)
            .on_submit(SearchEvent::GoToLine);
        row![
            field(input, None, look),
            icon_button("×", SearchEvent::Close, false, look),
        ]
        .spacing(SPACING)
        .align_y(alignment::Vertical::Center)
        .into()
    }
}

/// Colours and font of the bar.
#[derive(Debug, Clone, Copy)]
pub struct Look {
    /// The interface colours of the theme.
    pub ui: UiColors,
    /// The interface font.
    pub font: Font,
    /// The popup shadow of the chrome, empty in the remote mode and with the
    /// software renderer (the bar keeps its border either way).
    pub shadow: Shadow,
}

impl Look {
    fn ui_color(&self, value: strax_core::Color) -> Color {
        color(value)
    }
}

/// A text field with the accent border, and the counter inside on the right;
/// 300 pixels wide unless the caller sets another width. Quick open and
/// find in files use it too.
pub(crate) fn field<'a, Message: Clone + 'a>(
    input: text_input::TextInput<'a, Message>,
    counter: Option<String>,
    look: Look,
) -> container::Container<'a, Message> {
    let input = input
        .font(look.font)
        .size(TEXT_SIZE)
        .padding(Padding::from([0.0, 4.0]))
        .width(Length::Fill)
        .style(move |_: &Theme, _| text_input::Style {
            background: Background::Color(Color::TRANSPARENT),
            border: Border::default(),
            icon: color(look.ui.text_muted),
            placeholder: color(look.ui.text_muted),
            value: color(look.ui.text),
            selection: color(look.ui.accent_soft),
        });
    let mut content = row![input].align_y(alignment::Vertical::Center);
    if let Some(counter) = counter {
        content = content.push(
            text(counter)
                .font(look.font)
                .size(COUNTER_SIZE)
                .color(color(look.ui.text_muted))
                .wrapping(text::Wrapping::None),
        );
    }
    container(content)
        .width(FIELD_WIDTH)
        .height(FIELD_HEIGHT)
        .padding(Padding::from([0.0, 10.0]))
        .align_y(alignment::Vertical::Center)
        .style(move |_| container::Style {
            border: Border::default()
                .rounded(10)
                .width(FIELD_BORDER)
                .color(color(look.ui.accent)),
            ..container::Style::default()
        })
}

/// A square button with a short label; `on` marks an active option. Find
/// in files shows its options with it too.
pub(crate) fn icon_button<Message: Clone + 'static>(
    label: &'static str,
    event: Message,
    on: bool,
    look: Look,
) -> Element<'static, Message> {
    let foreground = if on {
        color(look.ui.accent_strong)
    } else {
        color(look.ui.text)
    };
    button(
        container(
            text(label)
                .font(look.font)
                .size(TEXT_SIZE)
                .color(foreground),
        )
        .center(Length::Fill),
    )
    .on_press(event)
    .width(BUTTON_SIZE)
    .height(BUTTON_SIZE)
    .padding(0)
    .style(move |_, status| flat_button(look, status, on))
    .into()
}

fn text_button(
    label: &'static str,
    event: SearchEvent,
    look: Look,
) -> Element<'static, SearchEvent> {
    button(
        container(
            text(label)
                .font(look.font)
                .size(TEXT_SIZE)
                .color(color(look.ui.text)),
        )
        .center_y(Length::Fill),
    )
    .on_press(event)
    .height(BUTTON_SIZE)
    .padding(Padding::from([0.0, 12.0]))
    .style(move |_, status| flat_button(look, status, false))
    .into()
}

fn flat_button(look: Look, status: button::Status, on: bool) -> button::Style {
    let background = match status {
        _ if on => Some(color(look.ui.accent_soft)),
        button::Status::Hovered | button::Status::Pressed => Some(color(look.ui.tab_hover)),
        button::Status::Active | button::Status::Disabled => None,
    };
    button::Style {
        background: background.map(Background::Color),
        text_color: color(look.ui.text),
        border: border::rounded(8),
        ..button::Style::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(total: usize, current: Option<usize>) -> Count {
        Count {
            key: CountKey {
                tab: TabId::unique(),
                text_revision: 0,
                generation: 0,
                selection: 0..0,
            },
            total,
            current,
        }
    }

    #[test]
    fn the_counter_says_which_match_is_selected() {
        let mut bar = SearchBar::new(Mode::Find);
        bar.set_pattern("a".into());
        assert_eq!(bar.counter(), "…");
        bar.count = Some(count(5, None));
        assert_eq!(bar.counter(), "5 matches");
        bar.count = Some(count(5, Some(2)));
        assert_eq!(bar.counter(), "2 of 5");
        bar.count = Some(count(0, None));
        assert_eq!(bar.counter(), "No matches");
    }

    #[test]
    fn an_invalid_regex_is_named_in_the_counter() {
        let mut bar = SearchBar::new(Mode::Find);
        bar.toggle(SearchOption::Regex);
        bar.set_pattern("(".into());
        assert_eq!(bar.counter(), "Invalid");
        assert!(bar.find_marks().is_none());
    }

    #[test]
    fn every_change_of_the_query_is_a_new_generation() {
        let mut bar = SearchBar::new(Mode::Find);
        bar.set_pattern("a".into());
        let first = bar.generation;
        bar.toggle(SearchOption::MatchCase);
        assert_ne!(bar.generation, first);
    }

    fn matcher(pattern: &str) -> Matcher {
        SearchQuery {
            pattern: pattern.into(),
            ..SearchQuery::default()
        }
        .compile()
        .expect("a plain pattern compiles")
    }

    #[test]
    fn counting_finds_the_selected_match() {
        let text = "ab äb ab";
        // "ab" at chars 6..8 (bytes 7..9) is the second match.
        let counted = count_matches(text, &matcher("ab"), 6..8, || false);
        assert_eq!(counted, Some((2, Some(2))));
    }

    #[test]
    fn a_selection_that_is_no_match_has_no_number() {
        let counted = count_matches("ab ab", &matcher("ab"), 0..1, || false);
        assert_eq!(counted, Some((2, None)));
    }

    #[test]
    fn counting_stops_when_cancelled() {
        let text = "a".repeat(10_000);
        assert_eq!(count_matches(&text, &matcher("a"), 0..0, || true), None);
    }

    #[test]
    fn the_replace_row_makes_the_card_taller() {
        let find = SearchBar::new(Mode::Find).bottom();
        let replace = SearchBar::new(Mode::Replace).bottom();
        assert_eq!(replace - find, FIELD_HEIGHT + SPACING);
    }
}
