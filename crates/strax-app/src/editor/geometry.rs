//! Where things are inside the editor, and the scroll position of a tab.

use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;

use iced::Rectangle;

use strax_app::compare::{Gaps, Row};
use strax_app::display::{DisplayLine, RowStart, cell_of};
use strax_core::Document;

use super::line_layout::{LineLayout, WrappedLine};
use crate::theme::EditorTheme;

/// Cells shaped beyond the visible part of a line, on each side. Windows are
/// aligned to this, so small horizontal scrolls reuse the shaped lines.
const CELL_MARGIN: usize = 32;
/// Wrapped rows are at least this many cells wide, also in a narrow window.
const MIN_WRAP_CELLS: usize = 8;

/// The scroll position of one tab. The application keeps it with the tab,
/// so it survives switching tabs and, as a line, restarts.
#[derive(Debug, Default)]
pub struct ViewState {
    /// Shared by both sides of a comparison, so they scroll together.
    position: Rc<Position>,
    /// The document revision the view last followed the cursor for.
    seen_revision: Cell<Option<u64>>,
    /// The lines on screen in the last frame.
    visible: Cell<(usize, usize)>,
    /// Line height and cell width of the last frame; a change is a zoom step.
    drawn: Cell<Option<(f32, f32)>>,
    /// The place the next zoom step keeps on screen (mouse wheel); without
    /// one, the cursor line stays.
    zoom_anchor: Cell<Option<ZoomAnchor>>,
    /// Space reserved at the top of the last frame (search bar).
    inset: Cell<f32>,
}

/// Where a view is scrolled to.
#[derive(Debug, Default)]
struct Position {
    /// Rows from the top of the document to the top of the view; a
    /// fraction while scrolling by pixels. Rows rather than pixels, so the
    /// position stays when the line height changes. A row is a line, or in
    /// a comparison also a placeholder.
    top_line: Cell<f64>,
    /// Pixels from the left edge of the text.
    scroll_x: Cell<f32>,
}

/// A position in the document (a fractional row) and where it is on
/// screen, in pixels from the top of the editor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct ZoomAnchor {
    pub line: f64,
    pub offset: f32,
}

impl ViewState {
    /// A view whose first line is `line`.
    pub fn starting_at(line: usize) -> Self {
        let view = Self::default();
        view.position.top_line.set(line as f64);
        view
    }

    /// A view of its own that scrolls together with this one: the other
    /// side of a comparison.
    pub fn linked(&self) -> Self {
        Self {
            position: self.position.clone(),
            ..Self::default()
        }
    }

    /// The first visible line, for the session.
    pub fn top_line(&self) -> usize {
        self.position.top_line.get().round().max(0.0) as usize
    }

    /// The first visible row, with a fraction while scrolling by pixels.
    pub fn top_row(&self) -> f64 {
        self.position.top_line.get()
    }

    /// Scrolls so that `row` is the first visible one; the next frame keeps
    /// it inside the document.
    pub fn scroll_to_row(&self, row: f64) {
        self.position.top_line.set(row.max(0.0));
    }

    /// Forgets which lines were on screen, so the next frame reports them
    /// again (another view of the same document asked for other lines).
    pub fn forget_visible(&self) {
        self.visible.set((usize::MAX, usize::MAX));
    }

    /// The lines that were on screen in the last frame.
    pub fn visible_lines(&self) -> Range<usize> {
        let (start, end) = self.visible.get();
        start..end
    }

    /// Keeps the current position for the document as it is now instead of
    /// scrolling to its cursor (a restored tab shows what it showed).
    pub fn keep_position(&self, document: &Document) {
        self.seen_revision.set(Some(document.revision()));
    }

    /// Scrolls by a number of lines; the next frame keeps it inside the
    /// document. For measurements that scroll without a mouse.
    pub fn scroll_by_lines(&self, lines: f64) {
        self.scroll_to_row(self.top_row() + lines);
    }

    /// Pixels from the top of the document. `f64` keeps whole pixels exact
    /// even for millions of lines.
    pub(super) fn y(&self, line_height: f32) -> f64 {
        self.top_row() * f64::from(line_height)
    }

    pub(super) fn set_y(&self, y: f64, line_height: f32) {
        self.position.top_line.set(y / f64::from(line_height));
    }

    pub(super) fn scroll_x(&self) -> f32 {
        self.position.scroll_x.get()
    }

    pub(super) fn set_scroll_x(&self, x: f32) {
        self.position.scroll_x.set(x);
    }

    /// Whether the document changed since the view last followed its cursor;
    /// notes the current revision.
    pub(super) fn take_revision(&self, document: &Document) -> bool {
        let revision = Some(document.revision());
        self.seen_revision.replace(revision) != revision
    }

    /// Notes the visible lines; returns whether they changed.
    pub(super) fn note_visible(&self, visible: &Range<usize>) -> bool {
        self.visible.replace((visible.start, visible.end)) != (visible.start, visible.end)
    }

    pub(super) fn set_zoom_anchor(&self, anchor: ZoomAnchor) {
        self.zoom_anchor.set(Some(anchor));
    }

    /// The fractional row at a y offset from the top of the editor.
    pub(super) fn line_at_offset(&self, offset: f32, geometry: &Geometry) -> f64 {
        self.top_row() + f64::from(offset - geometry.padding_top) / f64::from(geometry.line_height)
    }

    /// After a zoom step (the line height changed since the last frame),
    /// scrolls so that the anchor stays where it was: the place under the
    /// mouse for the wheel, else the cursor line if it was on screen, else
    /// the top line. Horizontally the same cells stay in view. Returns
    /// whether it scrolled.
    pub(super) fn follow_zoom(&self, document: &Document, geometry: &Geometry) -> bool {
        let anchor = self.zoom_anchor.take();
        let now = (geometry.line_height, geometry.char_width);
        let Some((old_line_height, old_char_width)) = self.drawn.replace(Some(now)) else {
            return false;
        };
        if (old_line_height, old_char_width) == now || old_line_height <= 0.0 {
            return false;
        }
        let anchor =
            anchor.unwrap_or_else(|| self.cursor_anchor(document, geometry, old_line_height));
        let offset = f64::from(anchor.offset - geometry.padding_top);
        self.position
            .top_line
            .set(anchor.line - offset / f64::from(geometry.line_height));
        if old_char_width > 0.0 {
            self.set_scroll_x(self.scroll_x() * now.1 / old_char_width);
        }
        true
    }

    /// The cursor line where it was drawn with the old line height, or the
    /// top line when the cursor was off screen.
    fn cursor_anchor(&self, document: &Document, geometry: &Geometry, old: f32) -> ZoomAnchor {
        let (line, _) = document.cursor_line_col();
        let row = geometry.row_of(line) as f64;
        let top = self.top_row();
        let offset = geometry.padding_top + ((row - top) * f64::from(old)) as f32;
        if (0.0..geometry.bounds.height).contains(&offset) {
            ZoomAnchor { line: row, offset }
        } else {
            ZoomAnchor {
                line: top,
                offset: geometry.padding_top,
            }
        }
    }

    /// Keeps the text in place when the space reserved at the top changes:
    /// opening the search bar adds room above the first line instead of
    /// pushing the text down. Returns whether it scrolled.
    pub(super) fn follow_inset(&self, geometry: &Geometry) -> bool {
        let Some(shift) = self.inset_shift(geometry) else {
            return false;
        };
        self.scroll_to_row(self.top_row() + shift);
        true
    }

    /// The rows to scroll because the space reserved at the top changed
    /// since the last frame, if it did.
    pub(super) fn inset_shift(&self, geometry: &Geometry) -> Option<f64> {
        let old = self.inset.replace(geometry.inset);
        (old != geometry.inset)
            .then(|| f64::from(geometry.inset - old) / f64::from(geometry.line_height))
    }

    /// Notes line height and cell width of this frame; returns whether they
    /// changed (a zoom step). With wrapped lines the top line stays.
    pub(super) fn note_drawn(&self, geometry: &Geometry) -> bool {
        self.zoom_anchor.take();
        let now = Some((geometry.line_height, geometry.char_width));
        self.drawn.replace(now) != now
    }

    /// Keeps the scroll position inside the document.
    pub(super) fn clamp(&self, document: &Document, geometry: &Geometry) {
        let line_height = geometry.line_height;
        let rows = geometry.rows(document.len_lines());
        let max_y = rows.saturating_sub(1) as f64 * f64::from(line_height);
        let scroll_y = self.y(line_height).clamp(0.0, max_y);
        self.set_y(scroll_y, line_height);
        self.clamp_x(document, geometry, scroll_y);
    }

    /// Keeps the horizontal position as far as the longest visible line
    /// needs.
    pub(super) fn clamp_x(&self, document: &Document, geometry: &Geometry, scroll_y: f64) {
        let visible = geometry.visible_lines(scroll_y, document.len_lines());
        let widest = document
            .lines(visible.start, visible.len())
            .map(|line| cell_of(&line.text, usize::MAX, document.tab_width()))
            .max()
            .unwrap_or(0);
        let max_x = (widest as f32 * geometry.char_width + geometry.padding_right
            - geometry.text_clip.width)
            .max(0.0);
        self.set_scroll_x(self.scroll_x().clamp(0.0, max_x));
    }

    /// Scrolls just enough to show the primary cursor, below the space
    /// reserved at the top.
    pub(super) fn reveal_cursor(
        &self,
        document: &Document,
        geometry: &Geometry,
        theme: &EditorTheme,
    ) {
        let (line, _) = document.cursor_line_col();
        let line_height = f64::from(geometry.line_height);
        let padding_top = f64::from(geometry.padding_top);
        let top = padding_top + geometry.row_of(line) as f64 * line_height;
        let view = f64::from(geometry.bounds.height - geometry.padding_bottom);
        let scroll_y = self.y(geometry.line_height);
        if top - padding_top < scroll_y {
            self.set_y(top - padding_top, geometry.line_height);
        } else if top + line_height > scroll_y + view {
            self.set_y(top + line_height - view, geometry.line_height);
        }
        self.reveal_x(document, geometry, theme);
    }

    /// Scrolls sideways just enough to show the primary cursor.
    pub(super) fn reveal_x(&self, document: &Document, geometry: &Geometry, theme: &EditorTheme) {
        let (line, column) = document.cursor_line_col();
        let cell = cell_of(&document.line(line).text, column, document.tab_width());
        let x = cell as f32 * geometry.char_width;
        let width = geometry.text_clip.width - geometry.padding_right;
        let scroll_x = self.scroll_x();
        if x < scroll_x {
            self.set_scroll_x((x - 4.0 * geometry.char_width).max(0.0));
        } else if x + theme.cursor_width > scroll_x + width {
            self.set_scroll_x(x + theme.cursor_width - width);
        }
    }

    /// Where the input method should open its window.
    pub(super) fn caret_rectangle(&self, document: &Document, geometry: &Geometry) -> Rectangle {
        let (line, column) = document.cursor_line_col();
        let cell = cell_of(&document.line(line).text, column, document.tab_width());
        Rectangle {
            x: geometry.text_clip.x - self.scroll_x() + cell as f32 * geometry.char_width,
            y: geometry.line_top(line, self.y(geometry.line_height)),
            width: 1.0,
            height: geometry.line_height,
        }
    }
}

/// Where things are inside the widget for the current size and scroll position.
pub(super) struct Geometry {
    pub bounds: Rectangle,
    pub line_height: f32,
    /// The theme's top padding plus the reserved space.
    pub padding_top: f32,
    pub padding_bottom: f32,
    pub padding_right: f32,
    pub char_width: f32,
    /// Space reserved at the top for the search bar.
    pub inset: f32,
    /// Right edge of the line numbers.
    pub gutter_right: f32,
    /// The text area; text is clipped to it.
    pub text_clip: Rectangle,
    /// The placeholder rows of a side of a comparison; without them every
    /// line is a row of its own.
    pub gaps: Option<Gaps>,
    /// The lines on screen when long lines wrap or blocks are folded;
    /// without, every line is a row of its own.
    pub layout: Option<LineLayout>,
}

impl Geometry {
    pub fn new(
        bounds: Rectangle,
        theme: &EditorTheme,
        char_width: f32,
        len_lines: usize,
        inset: f32,
    ) -> Self {
        let digits = len_lines.max(1).ilog10() as f32 + 1.0;
        let gutter_right = bounds.x + theme.padding_left + digits * char_width;
        // Whole pixels, so a glyph cut at the left edge leaves no sliver.
        let text_left = (gutter_right + theme.gutter_gap).ceil();
        Self {
            bounds,
            line_height: theme.line_height,
            padding_top: theme.padding_top + inset,
            padding_bottom: theme.padding_bottom,
            padding_right: theme.padding_right,
            char_width,
            inset,
            gutter_right,
            text_clip: Rectangle {
                x: text_left,
                y: bounds.y,
                width: (bounds.x + bounds.width - text_left).max(0.0),
                height: bounds.height,
            },
            gaps: None,
            layout: None,
        }
    }

    /// The same geometry laid out line by line.
    pub fn with_layout(mut self, layout: Option<LineLayout>) -> Self {
        self.layout = layout;
        self
    }

    /// The layout when long lines wrap.
    fn wrap(&self) -> Option<&LineLayout> {
        self.layout.as_ref().filter(|layout| layout.wraps)
    }

    /// When lines wrap: the line under a y position, where its row there
    /// starts and the column where the next row starts, if one follows.
    pub fn row_at(&self, y: f32) -> Option<(usize, RowStart, Option<usize>)> {
        let (wrapped, row) = self.wrap()?.row_at(y, self.line_height)?;
        let end = wrapped.starts.get(row + 1).map(|next| next.column);
        Some((wrapped.line, wrapped.starts[row], end))
    }

    /// The wrapped line `line`, when lines wrap and it is on screen.
    pub fn wrapped(&self, line: usize) -> Option<&WrappedLine> {
        self.wrap()?.get(line)
    }

    /// Whether `line` is folded away.
    pub fn is_hidden(&self, line: usize) -> bool {
        self.layout
            .as_ref()
            .is_some_and(|layout| layout.is_hidden(line))
    }

    /// Cells of a wrapped row: what fits the text area.
    pub fn wrap_width(&self) -> usize {
        let width = (self.text_clip.width - self.padding_right) / self.char_width.max(1.0);
        (width.floor().max(0.0) as usize).max(MIN_WRAP_CELLS)
    }

    /// The cells of `line` to shape: those of its rows on screen when lines
    /// wrap, else the window for the horizontal scroll position.
    pub fn window_of(&self, line: usize, scroll_x: f32) -> Option<Range<usize>> {
        match &self.layout {
            Some(layout) => layout.get(line).map(|wrapped| wrapped.window.clone()),
            None => Some(self.cell_window(scroll_x)),
        }
    }

    /// The same geometry with the placeholder rows of a comparison.
    pub fn with_gaps(mut self, gaps: Option<Gaps>) -> Self {
        self.gaps = gaps.filter(|gaps| !gaps.is_empty());
        self
    }

    /// The row a line stands in.
    pub fn row_of(&self, line: usize) -> usize {
        self.gaps.as_ref().map_or(line, |gaps| gaps.row_of(line))
    }

    /// The rows of a document with `len_lines` lines.
    pub fn rows(&self, len_lines: usize) -> usize {
        self.gaps
            .as_ref()
            .map_or(len_lines, |gaps| gaps.rows(len_lines))
    }

    /// What a row shows.
    fn row(&self, row: usize) -> Row {
        self.gaps
            .as_ref()
            .map_or(Row::Line(row), |gaps| gaps.at_row(row))
    }

    pub fn line_top(&self, line: usize, scroll_y: f64) -> f32 {
        if let Some(layout) = &self.layout {
            return self.laid_out_line_top(layout, line);
        }
        self.row_top(self.row_of(line), scroll_y)
    }

    /// The top of a line in a layout. A line folded away has no height:
    /// its top is that of the next line on screen. Lines off screen lie
    /// far above or below; the line right after the last one is right
    /// below it.
    fn laid_out_line_top(&self, layout: &LineLayout, line: usize) -> f32 {
        let Some(first) = layout.lines.first() else {
            return self.bounds.y - 1.0e6;
        };
        if line < first.line {
            return self.bounds.y - 1.0e6;
        }
        if let Some(below) = layout.at_or_below(line) {
            return below.top;
        }
        match layout.lines.last() {
            Some(last) if line == last.line + 1 || layout.is_hidden(line) => {
                last.row_top(last.rows(), self.line_height)
            }
            _ => self.bounds.y + self.bounds.height + 1.0e6,
        }
    }

    pub fn row_top(&self, row: usize, scroll_y: f64) -> f32 {
        let offset =
            f64::from(self.padding_top) + row as f64 * f64::from(self.line_height) - scroll_y;
        self.bounds.y + offset as f32
    }

    /// The line at a y position, clamped to the document; on a placeholder
    /// the line after it.
    pub fn line_at(&self, y: f32, scroll_y: f64, len_lines: usize) -> usize {
        if let Some((wrapped, _)) = self
            .layout
            .as_ref()
            .and_then(|layout| layout.row_at(y, self.line_height))
        {
            return wrapped.line;
        }
        let offset = f64::from(y - self.bounds.y - self.padding_top) + scroll_y;
        let row = (offset / f64::from(self.line_height)).floor().max(0.0) as usize;
        let (Row::Line(line) | Row::Placeholder { before: line }) = self.row(row);
        line.min(len_lines.saturating_sub(1))
    }

    /// Rows that are at least partly visible, also past the end.
    pub fn visible_rows(&self, scroll_y: f64) -> Range<usize> {
        let line_height = f64::from(self.line_height);
        let top = scroll_y - f64::from(self.padding_top);
        let first = (top / line_height).floor().max(0.0) as usize;
        let last = ((top + f64::from(self.bounds.height)) / line_height)
            .ceil()
            .max(0.0) as usize;
        first..last + 1
    }

    /// Lines that are at least partly visible.
    pub fn visible_lines(&self, scroll_y: f64, len_lines: usize) -> Range<usize> {
        if let Some(layout) = &self.layout {
            return match (layout.lines.first(), layout.lines.last()) {
                (Some(first), Some(last)) => first.line..last.line + 1,
                _ => 0..0,
            };
        }
        let rows = self.visible_rows(scroll_y);
        let (Row::Line(first) | Row::Placeholder { before: first }) = self.row(rows.start);
        let end = match self.row(rows.end - 1) {
            Row::Line(line) => line + 1,
            Row::Placeholder { before } => before,
        };
        let first = first.min(len_lines);
        first..end.clamp(first, len_lines)
    }

    /// Number of lines that fit completely.
    pub fn page_lines(&self) -> usize {
        ((self.bounds.height / self.line_height).floor() as usize).max(1)
    }

    /// The cells to shape for a horizontal scroll position, aligned to the margin.
    pub fn cell_window(&self, scroll_x: f32) -> Range<usize> {
        let first = (scroll_x / self.char_width).floor() as usize;
        let last = ((scroll_x + self.text_clip.width) / self.char_width).ceil() as usize;
        let start = first.saturating_sub(CELL_MARGIN) / CELL_MARGIN * CELL_MARGIN;
        let end = (last + CELL_MARGIN).div_ceil(CELL_MARGIN) * CELL_MARGIN;
        start..end
    }

    /// The cell (monospace column) nearest to an x position, for column
    /// selection; past the end of a line too.
    pub fn cell_at(&self, x: f32, scroll_x: f32) -> usize {
        ((x - self.text_clip.x + scroll_x) / self.char_width)
            .round()
            .max(0.0) as usize
    }

    /// Where the paragraph of a display line starts.
    pub fn text_origin(&self, display: &DisplayLine, scroll_x: f32) -> f32 {
        self.text_clip.x - scroll_x + display.first_cell as f32 * self.char_width
    }

    /// The area of a line between two x positions.
    pub fn line_rectangle(&self, line: usize, scroll_y: f64, x0: f32, x1: f32) -> Rectangle {
        Rectangle {
            x: x0,
            y: self.line_top(line, scroll_y),
            width: (x1 - x0).max(0.0),
            height: self.line_height,
        }
    }
}

#[cfg(test)]
mod tests {
    use iced::{Font, Point, Size};

    use super::*;
    use crate::theme::EditorTheme;

    /// Ten lines with three placeholder rows before line 2, as on the
    /// shorter side of a comparison; the view is three rows high.
    fn with_placeholders() -> Geometry {
        let theme = EditorTheme::dark(Font::MONOSPACE);
        let bounds = Rectangle::new(
            Point::new(0.0, 100.0),
            Size::new(600.0, theme.padding_top + 3.0 * theme.line_height),
        );
        Geometry::new(bounds, &theme, 8.0, 10, 0.0).with_gaps(Some(Gaps::new([(2, 3)])))
    }

    #[test]
    fn a_line_after_placeholders_is_drawn_below_them() {
        let geometry = with_placeholders();
        let expected = geometry.bounds.y + geometry.padding_top + 5.0 * geometry.line_height;
        assert_eq!(geometry.line_top(2, 0.0), expected);
    }

    #[test]
    fn a_click_on_a_placeholder_lands_on_the_line_after_it() {
        let geometry = with_placeholders();
        let y = geometry.row_top(3, 0.0) + 1.0;
        assert_eq!(geometry.line_at(y, 0.0, 10), 2);
    }

    #[test]
    fn the_visible_lines_leave_out_placeholders_at_the_edges() {
        let geometry = with_placeholders();
        assert_eq!(geometry.visible_lines(0.0, 10), 0..2);
        let below_line_1 = f64::from(geometry.padding_top + 2.0 * geometry.line_height);
        assert_eq!(geometry.visible_lines(below_line_1, 10).start, 2);
    }

    #[test]
    fn the_rows_count_lines_and_placeholders() {
        assert_eq!(with_placeholders().rows(10), 13);
    }
}
