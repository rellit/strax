//! The lines of an extension's view on screen (GOAL.md, M18): which line
//! is at the top, how many rows fit, the lines the extension thread has
//! sent, and which lines to ask for next. Only the visible lines and a
//! margin above and below are ever asked for, so a view of a 100 MB file
//! costs a screen no more than one of a small file.
//!
//! The same keys move a view as move the cursor in the text, through
//! [`ViewLines::moved`]; the keys that would change the text, the
//! selection or the search do nothing in a view ([`reaches_the_application`]).

use strax_core::Motion;
use strax_core::extension::{MAX_LINES_PER_CALL, Place, ViewLine};

use crate::keymap::Action;

/// Lines per notch of the mouse wheel, as in the editor.
pub const WHEEL_LINES: i64 = 3;

/// See the module documentation.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ViewLines {
    /// How many lines the view has.
    total: u64,
    /// The first line shown.
    top: u64,
    /// How many rows the area holds.
    rows: u32,
    /// Lines from the extension, from `first` on.
    first: u64,
    lines: Vec<ViewLine>,
    /// The lines held show the bytes before an edit; they stay on screen
    /// until the new ones come.
    stale: bool,
    /// The lines last asked for and not answered yet.
    asked: Option<(u64, u32)>,
}

impl ViewLines {
    /// A view of `total` lines, shown from the top.
    pub fn new(total: u64) -> Self {
        Self {
            total,
            ..Self::default()
        }
    }

    /// How many lines the view has.
    pub fn total(&self) -> u64 {
        self.total
    }

    /// The first line shown.
    pub fn top(&self) -> u64 {
        self.top
    }

    /// How many rows the area holds, as last set.
    pub fn rows(&self) -> u32 {
        self.rows
    }

    /// The view has `total` lines now, after an edit; the top stays where
    /// it is if it can.
    pub fn set_total(&mut self, total: u64) {
        self.total = total;
        self.top = self.top.min(self.last_top());
    }

    /// The bytes changed: the lines held are asked for again, and shown
    /// until the new ones come.
    pub fn invalidate(&mut self) {
        self.stale = true;
        self.asked = None;
    }

    /// Scrolls as little as needed to show line `line`.
    pub fn scroll_to(&mut self, line: u64) {
        let rows = u64::from(self.rows.max(1));
        if line < self.top {
            self.top = line;
        } else if line >= self.top + rows {
            self.top = line + 1 - rows;
        }
        self.top = self.top.min(self.last_top());
    }

    /// The area holds `rows` rows now; the top moves up if the end of the
    /// view would leave rows empty.
    pub fn set_rows(&mut self, rows: u32) {
        self.rows = rows;
        self.top = self.top.min(self.last_top());
    }

    /// Shows the view from line `top` on, as far as there are lines.
    pub fn set_top(&mut self, top: u64) {
        self.top = top.min(self.last_top());
    }

    /// The top after scrolling by `lines` (negative: up), within the view.
    pub fn scrolled(&self, lines: i64) -> u64 {
        self.top.saturating_add_signed(lines).min(self.last_top())
    }

    /// The top for a place on the scroll bar: 0.0 is the start, 1.0 the
    /// end of the view.
    pub fn at_fraction(&self, fraction: f64) -> u64 {
        let last = self.last_top();
        // Rounded to the nearest line; a fraction outside 0..=1 is the
        // start or the end.
        let top = (fraction.clamp(0.0, 1.0) * last as f64).round() as u64;
        top.min(last)
    }

    /// Where the view is, for the scroll bar: 0.0 at the start, 1.0 at the
    /// end; 0.0 when everything fits.
    pub fn fraction(&self) -> f64 {
        match self.last_top() {
            0 => 0.0,
            last => self.top as f64 / last as f64,
        }
    }

    /// The top after a cursor movement of the text: up, down, a page, to
    /// the start or the end. `None` for movements within a line.
    pub fn moved(&self, motion: Motion) -> Option<u64> {
        let by = |lines: usize| i64::try_from(lines).unwrap_or(i64::MAX);
        Some(match motion {
            Motion::Up => self.scrolled(-1),
            Motion::Down => self.scrolled(1),
            Motion::PageUp(lines) => self.scrolled(-by(lines)),
            Motion::PageDown(lines) => self.scrolled(by(lines)),
            Motion::DocumentStart => 0,
            Motion::DocumentEnd => self.last_top(),
            Motion::Left
            | Motion::Right
            | Motion::WordLeft
            | Motion::WordRight
            | Motion::LineStart
            | Motion::LineEnd => return None,
        })
    }

    /// The last line that can be at the top: the end of the view at the
    /// bottom of the area.
    fn last_top(&self) -> u64 {
        self.total.saturating_sub(u64::from(self.rows))
    }

    /// The rows shown: from the top, as many as fit and the view has.
    pub fn visible(&self) -> std::ops::Range<u64> {
        let end = self
            .top
            .saturating_add(u64::from(self.rows))
            .min(self.total);
        self.top..end
    }

    /// Line `index` of the view, if the extension has sent it.
    pub fn line(&self, index: u64) -> Option<&ViewLine> {
        let offset = usize::try_from(index.checked_sub(self.first)?).ok()?;
        self.lines.get(offset)
    }

    /// The lines to ask the extension for now: none while the visible rows
    /// are there or asked for; otherwise the visible rows with a margin of
    /// up to a screen above and below, at most [`MAX_LINES_PER_CALL`].
    /// What is returned counts as asked.
    pub fn wanted(&mut self) -> Option<(u64, u32)> {
        let visible = self.visible();
        if visible.is_empty()
            || (!self.stale && self.covers(self.first, self.lines.len() as u64, &visible))
        {
            return None;
        }
        if let Some((first, count)) = self.asked
            && self.covers(first, u64::from(count), &visible)
        {
            return None;
        }
        let shown = (visible.end - visible.start).min(u64::from(MAX_LINES_PER_CALL));
        let room = u64::from(MAX_LINES_PER_CALL) - shown;
        let margin = shown.min(room / 2);
        let first = visible.start.saturating_sub(margin);
        let count = (visible.start - first + shown + margin).min(self.total - first);
        // At most MAX_LINES_PER_CALL, which is a u32.
        let count = u32::try_from(count).unwrap_or(MAX_LINES_PER_CALL);
        self.asked = Some((first, count));
        self.asked
    }

    /// Whether the lines `first..first + count` hold every visible row, or
    /// as many as one call can (an area higher than that).
    fn covers(&self, first: u64, count: u64, visible: &std::ops::Range<u64>) -> bool {
        let end = visible
            .end
            .min(visible.start + u64::from(MAX_LINES_PER_CALL));
        first <= visible.start && first + count >= end
    }

    /// Lines from the extension, from `first` on; they replace the lines
    /// held so far.
    pub fn receive(&mut self, first: u64, lines: Vec<ViewLine>) {
        if self.asked.is_some_and(|(asked, _)| asked == first) {
            self.asked = None;
        }
        self.first = first;
        self.lines = lines;
        self.stale = false;
    }

    /// The column of `place` in line `index`, if the line is there and
    /// shows it.
    pub fn column_of(&self, index: u64, place: Place) -> Option<usize> {
        self.line(index)?
            .places
            .iter()
            .position(|found| *found == Some(place))
    }

    /// The place at `column` of line `index`, or the nearest one on that
    /// line, the left one when two are as near: a click between two bytes
    /// still lands on one.
    pub fn place_near(&self, index: u64, column: usize) -> Option<Place> {
        let places = &self.line(index)?.places;
        places
            .iter()
            .enumerate()
            .filter_map(|(at, place)| place.map(|place| (at.abs_diff(column), at, place)))
            .min_by_key(|(distance, at, _)| (*distance, *at))
            .map(|(_, _, place)| place)
    }
}

/// Whether a key's action goes on to the application while a view has the
/// keyboard. A view shows the text but does not edit it, so the keys that
/// change the text, its selection or its search do nothing there: they
/// would act on text that cannot be seen.
pub fn reaches_the_application(action: &Action) -> bool {
    !matches!(
        action,
        Action::Edit(_)
            | Action::Copy
            | Action::Cut
            | Action::Paste
            | Action::Find
            | Action::Replace
            | Action::GoToLine
            | Action::FindNext
            | Action::FindPrevious
            | Action::ToggleInvisibles
            | Action::NextDifference { .. }
            | Action::TakeBlock { .. }
    )
}

#[cfg(test)]
mod tests {
    use strax_core::Command;

    use super::*;

    fn line(text: &str) -> ViewLine {
        ViewLine {
            text: text.into(),
            roles: vec![strax_core::extension::Role::Text; text.chars().count()],
            places: Vec::new(),
        }
    }

    fn lines(first: u64, count: u64) -> Vec<ViewLine> {
        (first..first + count)
            .map(|index| line(&index.to_string()))
            .collect()
    }

    fn view(total: u64, rows: u32) -> ViewLines {
        let mut view = ViewLines::new(total);
        view.set_rows(rows);
        view
    }

    #[test]
    fn a_new_view_asks_for_its_first_screen_and_one_more() {
        let mut view = view(10_000, 40);
        assert_eq!(view.wanted(), Some((0, 80)));
    }

    #[test]
    fn lines_are_asked_with_a_screen_above_and_below() {
        let mut view = view(10_000, 40);
        view.set_top(5_000);
        assert_eq!(view.wanted(), Some((4_960, 120)));
    }

    #[test]
    fn lines_asked_for_are_not_asked_again() {
        let mut view = view(10_000, 40);
        view.wanted();
        assert_eq!(view.wanted(), None);
    }

    #[test]
    fn lines_received_are_not_asked_again_while_they_cover_the_screen() {
        let mut view = view(10_000, 40);
        view.set_top(5_000);
        let (first, count) = view.wanted().expect("lines");
        view.receive(first, lines(first, u64::from(count)));
        view.set_top(view.scrolled(30));
        assert_eq!(view.wanted(), None, "still within the margin");
        view.set_top(view.scrolled(30));
        assert_eq!(view.wanted(), Some((5_020, 120)), "past the margin");
    }

    #[test]
    fn a_short_view_asks_only_for_its_lines() {
        let mut view = view(25, 40);
        assert_eq!(view.wanted(), Some((0, 25)));
    }

    #[test]
    fn an_empty_view_asks_for_nothing() {
        assert_eq!(view(0, 40).wanted(), None);
        assert_eq!(view(100, 0).wanted(), None);
    }

    #[test]
    fn a_very_high_area_asks_for_one_call_at_most() {
        let mut view = view(1_000_000, 2_000);
        view.set_top(500_000);
        assert_eq!(view.wanted(), Some((500_000, MAX_LINES_PER_CALL)));
        view.receive(500_000, lines(500_000, u64::from(MAX_LINES_PER_CALL)));
        assert_eq!(view.wanted(), None, "as much as one call can give");
    }

    #[test]
    fn received_lines_are_found_by_their_number() {
        let mut view = view(10_000, 40);
        view.receive(100, lines(100, 3));
        assert_eq!(view.line(101).map(|line| line.text.as_str()), Some("101"));
        assert_eq!(view.line(99), None);
        assert_eq!(view.line(103), None);
    }

    #[test]
    fn an_older_answer_does_not_end_the_newer_request() {
        let mut view = view(10_000, 40);
        view.wanted();
        view.set_top(5_000);
        let newer = view.wanted().expect("lines");
        view.receive(0, lines(0, 80));
        view.set_top(5_001);
        assert_eq!(view.wanted(), None, "{newer:?} is still on its way");
    }

    #[test]
    fn scrolling_stops_at_both_ends() {
        let mut view = view(100, 40);
        assert_eq!(view.scrolled(-3), 0);
        view.set_top(view.scrolled(1_000));
        assert_eq!(view.top(), 60, "the last line at the bottom");
        assert_eq!(view.visible(), 60..100);
    }

    #[test]
    fn a_view_that_fits_does_not_scroll() {
        let view = view(10, 40);
        assert_eq!(view.scrolled(5), 0);
        assert_eq!(view.fraction(), 0.0);
    }

    #[test]
    fn a_higher_area_moves_the_top_up_to_fill_it() {
        let mut view = view(100, 40);
        view.set_top(60);
        view.set_rows(50);
        assert_eq!(view.top(), 50);
    }

    #[test]
    fn the_scroll_bar_maps_to_lines_and_back() {
        let view = view(1_040, 40);
        assert_eq!(view.at_fraction(0.0), 0);
        assert_eq!(view.at_fraction(0.5), 500);
        assert_eq!(view.at_fraction(1.0), 1_000);
        assert_eq!(view.at_fraction(7.0), 1_000);
        assert_eq!(view.at_fraction(-1.0), 0);
        let mut view = view;
        view.set_top(250);
        assert_eq!(view.fraction(), 0.25);
    }

    #[test]
    fn cursor_keys_scroll_by_lines_and_pages() {
        let mut view = view(1_000, 40);
        view.set_top(500);
        assert_eq!(view.moved(Motion::Up), Some(499));
        assert_eq!(view.moved(Motion::Down), Some(501));
        assert_eq!(view.moved(Motion::PageUp(39)), Some(461));
        assert_eq!(view.moved(Motion::PageDown(39)), Some(539));
        assert_eq!(view.moved(Motion::DocumentStart), Some(0));
        assert_eq!(view.moved(Motion::DocumentEnd), Some(960));
        assert_eq!(view.moved(Motion::Left), None);
    }

    #[test]
    fn an_edit_asks_for_the_lines_on_screen_again() {
        let mut view = view(10_000, 40);
        let (first, count) = view.wanted().expect("lines");
        view.receive(first, lines(first, u64::from(count)));
        assert_eq!(view.wanted(), None);
        view.invalidate();
        assert_eq!(view.line(3).map(|line| line.text.as_str()), Some("3"));
        assert_eq!(view.wanted(), Some((0, 80)));
        view.receive(0, lines(0, 80));
        assert_eq!(view.wanted(), None);
    }

    #[test]
    fn fewer_lines_after_an_edit_move_the_top_up() {
        let mut view = view(100, 40);
        view.set_top(60);
        view.set_total(90);
        assert_eq!(view.top(), 50);
    }

    #[test]
    fn scrolling_to_a_line_moves_as_little_as_needed() {
        let mut view = view(1_000, 40);
        view.set_top(100);
        view.scroll_to(120);
        assert_eq!(view.top(), 100, "already visible");
        view.scroll_to(140);
        assert_eq!(view.top(), 101, "one past the bottom");
        view.scroll_to(50);
        assert_eq!(view.top(), 50, "above the top");
    }

    #[test]
    fn a_click_finds_the_nearest_place_on_its_line() {
        use strax_core::extension::Part;
        let place = |index| {
            Some(Place {
                index,
                part: Part::Character,
            })
        };
        let mut view = view(10, 5);
        view.receive(
            0,
            vec![ViewLine {
                text: "0  ab".into(),
                roles: vec![strax_core::extension::Role::Text; 5],
                places: vec![None, None, None, place(0), place(1)],
            }],
        );
        let at = |column| view.place_near(0, column).map(|place| place.index);
        assert_eq!(at(4), Some(1));
        assert_eq!(at(0), Some(0), "the nearest is to the right");
        assert_eq!(at(9), Some(1), "past the end");
        assert_eq!(view.place_near(1, 0), None, "no such line");
        assert_eq!(
            view.column_of(
                0,
                Place {
                    index: 1,
                    part: Part::Character
                }
            ),
            Some(4)
        );
    }

    #[test]
    fn keys_that_edit_do_not_reach_the_application_from_a_view() {
        assert!(!reaches_the_application(&Action::Edit(Command::Backspace)));
        assert!(!reaches_the_application(&Action::Paste));
        assert!(!reaches_the_application(&Action::Find));
        assert!(reaches_the_application(&Action::Save));
        assert!(reaches_the_application(&Action::CloseTab));
        assert!(reaches_the_application(&Action::ZoomIn));
    }
}
