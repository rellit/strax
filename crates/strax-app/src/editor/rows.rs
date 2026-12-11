//! Up, Down, Page Up and Page Down by the rows of wrapped lines (GOAL.md,
//! M27). Only the view knows the rows, so it works out where every cursor
//! goes and hands the places to the core.

use strax_app::display::{cell_of, column_in_row};
use strax_app::keymap::Action;
use strax_core::{Command, Document, Motion};

use super::geometry::Geometry;
use super::line_layout::{Rows, row_of};
use super::{Editor, State};

/// How far into their rows the cursors were before a row move, so they
/// keep it through short rows. Valid for the revision the move made.
#[derive(Debug)]
pub(super) struct RowGoal {
    revision: u64,
    cells: Vec<usize>,
}

/// A line and one of its rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RowPlace {
    line: usize,
    row: usize,
}

impl Editor<'_> {
    /// `action` as a move by rows when lines wrap and it moves the
    /// cursors up or down; `None` leaves it as it is. With the completion
    /// list open, Up and Down choose in the list instead.
    pub(super) fn by_rows(
        &self,
        state: &mut State,
        action: &Action,
        document: &Document,
        geometry: &Geometry,
    ) -> Option<Action> {
        let &Action::Edit(Command::Move { motion, extend }) = action else {
            return None;
        };
        let rows = match motion {
            Motion::Up | Motion::Down if self.completion.is_some() => return None,
            Motion::Up => -1,
            Motion::Down => 1,
            Motion::PageUp(lines) => -(lines.max(1) as isize),
            Motion::PageDown(lines) => lines.max(1) as isize,
            _ => return None,
        };
        if !geometry.layout.as_ref().is_some_and(|layout| layout.wraps) {
            return None;
        }
        let goals = state.row_goal.take().filter(|goal| {
            goal.revision == document.revision() && goal.cells.len() == document.selections().len()
        });
        let (heads, cells) = self.with_rows(state, document, geometry, |lines| {
            let mut heads = Vec::new();
            let mut cells = Vec::new();
            for (index, selection) in document.selections().iter().enumerate() {
                let (line, column) = document.char_to_line_col(selection.head);
                let starts = lines.starts(line);
                let row = row_of(&starts, column);
                let goal = goals.as_ref().map_or_else(
                    || {
                        let text = document.line(line).text;
                        cell_of(&text, column, document.tab_width()) - starts[row].cell
                    },
                    |goal| goal.cells[index],
                );
                let from = RowPlace { line, row };
                heads.push(match step(from, rows, lines) {
                    Some(to) => place_in_row(to, goal, document, lines),
                    // Past the first row: to the start; past the last row
                    // (or only folded lines below): to the end of the line.
                    None if rows < 0 => (0, 0),
                    None => (line, usize::MAX),
                });
                cells.push(goal);
            }
            (heads, cells)
        });
        state.row_goal = Some(RowGoal {
            revision: document.revision() + 1,
            cells,
        });
        Some(Action::Edit(Command::SetHeads { heads, extend }))
    }
}

/// The place `rows` rows away, stopping at the first and last row and
/// stepping over folded lines; `None` when it is already there.
fn step(from: RowPlace, rows: isize, lines: &mut Rows<'_>) -> Option<RowPlace> {
    let mut line = from.line;
    let mut row = from.row as isize + rows;
    while row < 0 && line > 0 {
        line = lines.shown(line - 1);
        row += lines.of(line) as isize;
    }
    let mut row = row.max(0) as usize;
    loop {
        let count = lines.of(line);
        let next = lines.next(line);
        if row < count || next >= lines.len_lines() {
            break;
        }
        row -= count;
        line = next;
    }
    let count = lines.of(line);
    if count == 0 {
        return None;
    }
    let to = RowPlace {
        line,
        row: row.min(count - 1),
    };
    (to != from).then_some(to)
}

/// The line and column `goal` cells into a row; the last column of a row
/// that ends inside the line is the one before the next row.
fn place_in_row(
    place: RowPlace,
    goal: usize,
    document: &Document,
    lines: &mut Rows<'_>,
) -> (usize, usize) {
    let starts = lines.starts(place.line);
    let text = document.line(place.line).text;
    let start = starts[place.row];
    let last = match starts.get(place.row + 1) {
        Some(next) => next.column.saturating_sub(1).max(start.column),
        None => text.chars().count(),
    };
    let column = column_in_row(&text, start, goal, last, document.tab_width());
    (place.line, column)
}

#[cfg(test)]
mod tests {
    use strax_core::Loaded;

    use super::*;
    use crate::editor::line_layout::WrapCache;

    /// Rows of five cells: "aaaa bbbb cccc" wraps into three.
    const WIDTH: usize = 5;

    fn document(text: &str) -> Document {
        let Loaded::Text(document) = Document::from_bytes(text.as_bytes()) else {
            panic!("binary");
        };
        document
    }

    fn moved(text: &str, from: (usize, usize), rows: isize) -> Option<(usize, usize)> {
        let document = document(text);
        let mut wraps = WrapCache::default();
        let mut lines = Rows::new(&document, &mut wraps, Some(WIDTH), &[]);
        let line = from.0;
        let starts = lines.starts(line);
        let row = row_of(&starts, from.1);
        let goal = from.1 - starts[row].column;
        step(RowPlace { line, row }, rows, &mut lines)
            .map(|to| place_in_row(to, goal, &document, &mut lines))
    }

    #[test]
    fn down_goes_to_the_next_row_of_the_same_line() {
        assert_eq!(moved("aaaa bbbb cccc\nxy", (0, 1), 1), Some((0, 6)));
    }

    #[test]
    fn down_from_the_last_row_goes_to_the_next_line() {
        assert_eq!(moved("aaaa bbbb cccc\nxy", (0, 11), 1), Some((1, 1)));
    }

    #[test]
    fn up_from_the_first_row_goes_to_the_last_row_of_the_line_above() {
        assert_eq!(moved("aaaa bbbb cccc\nxy", (1, 0), -1), Some((0, 10)));
    }

    #[test]
    fn a_row_that_goes_on_ends_before_the_next_row() {
        // From the end of "defgh" to "aa ": its last column is the space,
        // since column 3 is where "bbbbb" starts.
        assert_eq!(moved("abc defgh\naa bbbbb", (0, 9), 1), Some((1, 2)));
    }

    #[test]
    fn a_page_moves_by_rows_across_lines() {
        assert_eq!(moved("aaaa bbbb cccc\nxy\nz", (0, 0), 4), Some((2, 0)));
    }

    #[test]
    fn the_first_and_last_rows_have_no_row_beyond_them() {
        assert_eq!(moved("aaaa bbbb", (0, 2), -1), None);
        assert_eq!(moved("aaaa bbbb", (0, 6), 1), None);
    }
}
