//! Views laid out line by line from the top line down: when long lines
//! wrap (GOAL.md, M27) and when folded blocks hide lines (M28). Every line
//! takes some rows, none when it is folded away; only the lines near the
//! view are ever looked at, so a file of 100 MB stays fast.
//!
//! The scroll position is the top line plus the share of its rows above
//! the view. It stays when the window gets wider or the font larger, and
//! folding a block above it does not move the text on screen.

use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

use strax_app::display::{RowStart, row_starts};
use strax_core::Document;

use super::geometry::{Geometry, ViewState};

/// Row starts of this many lines are kept at most.
const WRAP_CACHE_LIMIT: usize = 8192;

/// Row starts of lines, kept while the text, the width and the tab width
/// stay the same; any edit forgets them, and only lines near the view are
/// wrapped again.
#[derive(Debug, Default)]
pub(super) struct WrapCache {
    key: Option<(u64, u64, usize, usize)>,
    rows: HashMap<usize, Rc<[RowStart]>>,
}

impl WrapCache {
    pub fn starts(&mut self, document: &Document, line: usize, width: usize) -> Rc<[RowStart]> {
        let tab_width = document.tab_width();
        let key = (
            document.identity(),
            document.text_revision(),
            width,
            tab_width,
        );
        if self.key != Some(key) || self.rows.len() > WRAP_CACHE_LIMIT {
            self.rows.clear();
            self.key = Some(key);
        }
        self.rows
            .entry(line)
            .or_insert_with(|| row_starts(&document.line(line).text, tab_width, width).into())
            .clone()
    }
}

/// How many rows each line takes: none when it is folded away, one, or
/// several when long lines wrap.
pub(super) struct Rows<'a> {
    document: &'a Document,
    wraps: &'a mut WrapCache,
    /// Cells of a row when lines wrap.
    width: Option<usize>,
    hidden: &'a [Range<usize>],
    single: Rc<[RowStart]>,
}

impl<'a> Rows<'a> {
    pub fn new(
        document: &'a Document,
        wraps: &'a mut WrapCache,
        width: Option<usize>,
        hidden: &'a [Range<usize>],
    ) -> Self {
        Self {
            document,
            wraps,
            width,
            hidden,
            single: Rc::from([RowStart { column: 0, cell: 0 }]),
        }
    }

    pub fn len_lines(&self) -> usize {
        self.document.len_lines()
    }

    /// Whether long lines wrap.
    pub fn wraps(&self) -> bool {
        self.width.is_some()
    }

    pub fn of(&mut self, line: usize) -> usize {
        if self.hidden_range(line).is_some() {
            return 0;
        }
        self.starts(line).len()
    }

    /// Where the rows of a line start; one row without wrapping.
    pub fn starts(&mut self, line: usize) -> Rc<[RowStart]> {
        match self.width {
            Some(width) => self.wraps.starts(self.document, line, width),
            None => self.single.clone(),
        }
    }

    /// `line`, or the first line of the folded block that hides it.
    pub fn shown(&self, line: usize) -> usize {
        self.hidden_range(line)
            .map_or(line, |range| range.start - 1)
    }

    /// The line below `line` that is not folded away (possibly past the
    /// end of the text).
    pub fn next(&self, line: usize) -> usize {
        let below = line + 1;
        self.hidden_range(below).map_or(below, |range| range.end)
    }

    fn hidden_range(&self, line: usize) -> Option<&Range<usize>> {
        hidden_range(self.hidden, line)
    }
}

/// The folded range that hides `line`, if one does.
pub(super) fn hidden_range(hidden: &[Range<usize>], line: usize) -> Option<&Range<usize>> {
    let index = hidden.partition_point(|range| range.end <= line);
    hidden.get(index).filter(|range| range.contains(&line))
}

impl ViewState {
    /// The top line and how many of its rows (with a fraction) are above
    /// the view. A top line folded away gives the first line of its block.
    pub(super) fn laid_out_top(&self, rows: &mut Rows<'_>) -> (usize, f64) {
        let top = self.top_row().max(0.0);
        let last = rows.len_lines().saturating_sub(1);
        let line = top.floor() as usize;
        if line > last {
            return (rows.shown(last), 0.0);
        }
        let shown = rows.shown(line);
        if shown != line {
            return (shown, 0.0);
        }
        (line, (top - top.floor()) * rows.of(line) as f64)
    }

    fn set_laid_out_top(&self, line: usize, row: f64, rows: usize) {
        let share = (row / rows.max(1) as f64).clamp(0.0, 1.0 - 1.0e-9);
        self.scroll_to_row(line as f64 + share);
    }

    /// Scrolls by rows, across lines; it stops at the first row and with
    /// the last row at the top.
    pub(super) fn scroll_rows(&self, delta: f64, rows: &mut Rows<'_>) {
        let (mut line, mut row) = self.laid_out_top(rows);
        row += delta;
        while row < 0.0 && line > 0 {
            line = rows.shown(line - 1);
            row += rows.of(line) as f64;
        }
        row = row.max(0.0);
        loop {
            let count = rows.of(line) as f64;
            let next = rows.next(line);
            if next >= rows.len_lines() {
                row = row.min(count - 1.0);
                break;
            }
            if row < count {
                break;
            }
            row -= count;
            line = next;
        }
        let count = rows.of(line);
        self.set_laid_out_top(line, row.max(0.0), count);
    }

    /// Scrolls just enough to show the row of the primary cursor.
    pub(super) fn reveal_row(&self, document: &Document, geometry: &Geometry, rows: &mut Rows<'_>) {
        let (line, column) = document.cursor_line_col();
        let cursor_row = row_of(&rows.starts(line), column) as f64;
        let (top_line, top_row) = self.laid_out_top(rows);
        let view_rows = f64::from(
            (geometry.bounds.height - geometry.padding_top - geometry.padding_bottom)
                / geometry.line_height,
        );
        if line < top_line || (line == top_line && cursor_row < top_row) {
            let count = rows.of(line);
            self.set_laid_out_top(line, cursor_row, count);
            return;
        }
        // Rows from the top of the view to the cursor row, up to a screen.
        let mut distance = -top_row;
        let mut current = top_line;
        while current < line && distance <= view_rows {
            distance += rows.of(current) as f64;
            current = rows.next(current);
        }
        if current == line && distance + cursor_row + 1.0 <= view_rows {
            return;
        }
        // The cursor row becomes the last one on screen.
        let mut row = cursor_row + 1.0 - view_rows;
        let mut target = line;
        while row < 0.0 && target > 0 {
            target = rows.shown(target - 1);
            row += rows.of(target) as f64;
        }
        let count = rows.of(target);
        self.set_laid_out_top(target, row.max(0.0), count);
    }

    /// Keeps the top line inside the document; wrapped lines never scroll
    /// sideways.
    pub(super) fn clamp_rows(&self, document: &Document, wraps: bool) {
        if wraps {
            self.set_scroll_x(0.0);
        }
        let last = document.len_lines().saturating_sub(1) as f64;
        if self.top_row() >= last + 1.0 {
            self.scroll_to_row(last);
        }
    }
}

/// One line of a laid-out view on screen.
#[derive(Debug, Clone)]
pub(super) struct WrappedLine {
    pub line: usize,
    /// Where its rows start; the first at column 0.
    pub starts: Rc<[RowStart]>,
    /// The top of its first row, also when that is above the view.
    pub top: f32,
    /// The cells of its rows on screen, to shape.
    pub window: Range<usize>,
}

impl WrappedLine {
    /// The row a column is drawn in.
    pub fn row_of(&self, column: usize) -> usize {
        row_of(&self.starts, column)
    }

    pub fn rows(&self) -> usize {
        self.starts.len()
    }

    /// The top of one of its rows.
    pub fn row_top(&self, row: usize, line_height: f32) -> f32 {
        self.top + row as f32 * line_height
    }
}

/// The row of `starts` a column is drawn in; a column where a row starts
/// belongs to that row.
pub(super) fn row_of(starts: &[RowStart], column: usize) -> usize {
    starts
        .partition_point(|start| start.column <= column)
        .saturating_sub(1)
}

/// The lines on screen, from the first one that is partly visible; lines
/// folded away are left out.
#[derive(Debug, Clone)]
pub(super) struct LineLayout {
    pub lines: Vec<WrappedLine>,
    /// Long lines wrap; without, every line is one row that scrolls
    /// sideways.
    pub wraps: bool,
    /// The lines folded away, in order.
    pub hidden: Rc<[Range<usize>]>,
}

impl LineLayout {
    /// Lays out the lines from the view's top line down to the bottom of
    /// the editor, and the lines above whose rows show in the top padding.
    pub fn new(
        view: &ViewState,
        geometry: &Geometry,
        rows: &mut Rows<'_>,
        hidden: Rc<[Range<usize>]>,
    ) -> Self {
        let line_height = geometry.line_height;
        let (mut line, row) = view.laid_out_top(rows);
        let mut top = geometry.bounds.y + geometry.padding_top - row as f32 * line_height;
        while top > geometry.bounds.y && line > 0 {
            line = rows.shown(line - 1);
            top -= rows.of(line) as f32 * line_height;
        }
        let bottom = geometry.bounds.y + geometry.bounds.height;
        let mut lines = Vec::new();
        while line < rows.len_lines() && top < bottom {
            let starts = rows.starts(line);
            let count = starts.len();
            let window = if rows.wraps() {
                let first = ((geometry.bounds.y - top) / line_height).floor().max(0.0) as usize;
                let last = (((bottom - top) / line_height).floor() as usize).min(count - 1);
                let end = starts.get(last + 1).map_or(usize::MAX, |start| start.cell);
                starts[first.min(count - 1)].cell..end
            } else {
                geometry.cell_window(view.scroll_x())
            };
            lines.push(WrappedLine {
                line,
                starts,
                top,
                window,
            });
            top += count as f32 * line_height;
            line = rows.next(line);
        }
        Self {
            lines,
            wraps: rows.wraps(),
            hidden,
        }
    }

    /// The line `line`, if it is on screen.
    pub fn get(&self, line: usize) -> Option<&WrappedLine> {
        let index = self
            .lines
            .binary_search_by_key(&line, |wrapped| wrapped.line)
            .ok()?;
        self.lines.get(index)
    }

    /// The line on screen at or below `line`.
    pub fn at_or_below(&self, line: usize) -> Option<&WrappedLine> {
        let index = self.lines.partition_point(|wrapped| wrapped.line < line);
        self.lines.get(index)
    }

    /// The line and its row at a y position, clamped to the lines on screen.
    pub fn row_at(&self, y: f32, line_height: f32) -> Option<(&WrappedLine, usize)> {
        let index = self
            .lines
            .partition_point(|wrapped| wrapped.top <= y)
            .saturating_sub(1);
        let wrapped = self.lines.get(index)?;
        let row = ((y - wrapped.top) / line_height).floor().max(0.0) as usize;
        Some((wrapped, row.min(wrapped.rows() - 1)))
    }

    /// Whether `line` is folded away.
    pub fn is_hidden(&self, line: usize) -> bool {
        hidden_range(&self.hidden, line).is_some()
    }
}
