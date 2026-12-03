//! The rows of a long list that are shown. The file tree, quick open and
//! find in files build widgets only for the rows that fit, so a list of
//! many thousand entries costs a frame no more than a short one.

use std::ops::Range;

/// Which rows of a list are shown, kept as the first one; how many fit is
/// the view's business and passed in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RowWindow {
    first: usize,
}

impl RowWindow {
    /// The rows shown when `visible` rows fit and the list has `total`. The
    /// window never ends after the list, so a shrinking list scrolls up.
    pub fn range(&self, visible: usize, total: usize) -> Range<usize> {
        let first = self.first.min(total.saturating_sub(visible));
        first..(first + visible).min(total)
    }

    /// Scrolls as little as possible so that `row` is shown.
    pub fn reveal(&mut self, row: usize, visible: usize, total: usize) {
        self.first = self.range(visible, total).start;
        if row < self.first {
            self.first = row;
        } else if visible > 0 && row >= self.first + visible {
            self.first = row + 1 - visible;
        }
    }

    /// Scrolls by `rows`, up for negative values, within the list.
    pub fn scroll(&mut self, rows: isize, visible: usize, total: usize) {
        let last = total.saturating_sub(visible);
        self.first = self.first.min(last).saturating_add_signed(rows).min(last);
    }

    /// Back to the top.
    pub fn reset(&mut self) {
        self.first = 0;
    }
}

/// `selected` moved by `step` rows in a list of `total`, stopping at the
/// ends; without a selection the first step selects the first row (or the
/// last when going up).
pub fn step_selection(selected: Option<usize>, step: isize, total: usize) -> Option<usize> {
    if total == 0 {
        return None;
    }
    let last = total - 1;
    Some(match selected {
        None if step < 0 => last,
        None => 0,
        Some(row) => row.min(last).saturating_add_signed(step).min(last),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_list_is_shown_whole() {
        assert_eq!(RowWindow::default().range(10, 4), 0..4);
    }

    #[test]
    fn revealing_a_row_below_scrolls_until_it_is_the_last_shown() {
        let mut window = RowWindow::default();
        window.reveal(14, 10, 100);
        assert_eq!(window.range(10, 100), 5..15);
        window.reveal(8, 10, 100);
        assert_eq!(window.range(10, 100), 5..15, "already shown");
        window.reveal(2, 10, 100);
        assert_eq!(window.range(10, 100), 2..12);
    }

    #[test]
    fn scrolling_stops_at_both_ends() {
        let mut window = RowWindow::default();
        window.scroll(-3, 10, 100);
        assert_eq!(window.range(10, 100), 0..10);
        window.scroll(500, 10, 100);
        assert_eq!(window.range(10, 100), 90..100);
    }

    #[test]
    fn a_list_that_gets_shorter_pulls_the_window_up() {
        let mut window = RowWindow::default();
        window.scroll(80, 10, 100);
        assert_eq!(window.range(10, 20), 10..20);
    }

    #[test]
    fn the_selection_stops_at_the_ends_and_starts_where_the_step_points() {
        assert_eq!(step_selection(None, 1, 5), Some(0));
        assert_eq!(step_selection(None, -1, 5), Some(4));
        assert_eq!(step_selection(Some(3), 10, 5), Some(4));
        assert_eq!(step_selection(Some(1), -10, 5), Some(0));
        assert_eq!(step_selection(Some(1), 1, 0), None);
    }
}
