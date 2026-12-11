//! Drawing a frame. Quads of a layer are drawn before its text, so
//! everything behind the text (current line, selections, search matches,
//! brackets, boxes, carets) is filled first and syntax colours stay visible
//! in a selection. The letter under a block caret, the tooltip and the
//! notice get layers of their own on top.

use std::ops::Range;
use std::time::Instant;

use iced::advanced::Renderer as _;
use iced::advanced::graphics::text::Paragraph;
use iced::advanced::renderer::Quad;
use iced::advanced::text::{self, Paragraph as _, Renderer as _};
use iced::{Border, Color, Pixels, Point, Rectangle, Size, Vector, alignment};

use strax_core::{CursorShape, Document, LineChange, LineChangeKind, Selection};

use super::geometry::Geometry;
use super::input::Hover;
use super::line_layout::WrappedLine;
use super::shaping::{Cache, LineSource, ShapedLine};
use super::{CompletionMarks, Editor, State};
use crate::theme::{EditorTheme, color};

/// Tooltip text, logical pixels; it does not zoom with the editor text.
const TOOLTIP_SIZE: f32 = 13.5;
const TOOLTIP_PADDING: Vector = Vector::new(10.0, 6.0);
/// Radius of search match areas (DESIGN.md, "Editor-Fläche").
const MATCH_RADIUS: f32 = 4.0;
const CURRENT_MATCH_BORDER: f32 = 1.5;
const BOX_RADIUS: f32 = 3.0;
/// Marks of lines changed since the last commit: how far right of the line
/// numbers, how wide, and the dashes of a changed run.
const CHANGE_MARK_OFFSET: f32 = 7.0;
const CHANGE_MARK_WIDTH: f32 = 3.0;
const CHANGE_DASH: f32 = 3.0;
const CHANGE_GAP: f32 = 2.0;
/// The completion list: rows shown at most, row height, the room around
/// the rows and left and right of the words.
const COMPLETION_ROWS: usize = 8;
const COMPLETION_ROW: f32 = 26.0;
const COMPLETION_INSET: f32 = 4.0;
const COMPLETION_PADDING: f32 = 8.0;
/// The dot of a bookmarked line: how far from the left edge and how wide,
/// in the padding left of the line numbers (16 px).
const BOOKMARK_OFFSET: f32 = 3.0;
const BOOKMARK_SIZE: f32 = 8.0;

impl Editor<'_> {
    /// Draws the whole widget.
    pub(super) fn draw_editor(
        &self,
        state: &State,
        renderer: &mut iced::Renderer,
        bounds: Rectangle,
    ) {
        let theme = self.theme;
        fill(renderer, bounds, theme.background);
        let Some(document) = self.document else {
            if let Some(notice) = self.notice {
                draw_notice(renderer, theme, bounds, notice);
                // A file that cannot be shown (unreadable, a server that does
                // not answer): this is the final picture, so what waits for
                // the first frame with text starts too.
                self.note_first_draw(renderer);
            }
            return;
        };
        self.draw_document(state, renderer, bounds, document);
        if let Some(notice) = self.notice {
            draw_notice(renderer, theme, bounds, notice);
        }
        self.note_first_draw(renderer);
    }

    /// Notes the first frame with text for the probe (start-up
    /// measurement, single-instance answer, work after the first frame).
    fn note_first_draw(&self, renderer: &iced::Renderer) {
        if let Some(probe) = self.probe
            && probe.first_text_draw.get().is_none()
        {
            probe.first_text_draw.set(Some(Instant::now()));
            probe.renderer.set(Some(match renderer {
                iced::Renderer::Primary(_) => "wgpu",
                iced::Renderer::Secondary(_) => "tiny-skia",
            }));
        }
    }

    fn draw_document(
        &self,
        state: &State,
        renderer: &mut iced::Renderer,
        bounds: Rectangle,
        document: &Document,
    ) {
        let now = Instant::now();
        let theme = self.theme;
        let geometry = self.geometry(state, bounds, document);
        let scroll_y = self.view.y(geometry.line_height);
        let scroll_x = self.view.scroll_x();
        let visible = geometry.visible_lines(scroll_y, document.len_lines());
        let chars = document.line_to_char(visible.start)..document.line_to_char(visible.end);
        let shown = self.shown_selections(document);
        let selections = shown.touching(chars);
        let mut cache = state.cache.borrow_mut();
        let source = LineSource {
            document,
            highlights: self.highlights,
            invisibles: self.invisibles,
            line_endings: self.line_endings,
            selections,
            find: self.find,
        };
        cache.shape_visible(source, theme, visible.clone(), |line| {
            geometry.window_of(line, scroll_x)
        });
        if self.compare.is_some() {
            cache.prepare_signs(&super::compare::SIGNS, theme);
        } else {
            cache.prepare_signs(&super::fold_marks::SIGNS, theme);
        }
        let bracket = bracket_pair(&mut cache, document, shown.primary().head);
        let frame = Frame {
            document,
            theme,
            geometry: &geometry,
            cache: &cache,
            scroll_y,
            scroll_x,
            visible,
            cursor_line: document.char_to_line_col(shown.primary().head).0,
        };
        let selection_color = if state.window_focused && self.focused {
            theme.selection
        } else {
            theme.selection_inactive
        };
        frame.current_line(renderer);
        if self.compare.is_none() {
            frame.line_change_marks(renderer, self.line_changes);
            frame.bookmarks(renderer);
        }
        if let Some(marks) = &self.compare {
            frame.compare_rows(renderer, marks);
            frame.compare_inline(renderer, marks);
        }
        frame.selections(renderer, selections, selection_color);
        frame.find_matches(renderer, shown.primary());
        frame.brackets(renderer, bracket);
        frame.boxes(renderer);
        let carets = self.caret_visible(state, now);
        if carets {
            frame.carets(renderer, selections);
        }
        frame.text(renderer);
        if let Some(marks) = &self.compare {
            frame.compare_signs(renderer, marks);
        } else {
            let starts = state
                .over_gutter
                .then(|| state.fold_starts(document, frame.visible.clone()));
            frame.fold_marks(renderer, starts.as_deref().unwrap_or_default());
        }
        if carets && theme.cursor_shape == CursorShape::Block {
            frame.block_letters(renderer, selections);
        }
        if let Some(hover) = state.hover.as_ref().filter(|hover| hover.shown(now)) {
            self.draw_tooltip(renderer, &frame, hover);
        }
        if let Some(list) = self.completion {
            self.draw_completion(renderer, &frame, list);
        }
    }

    /// The words offered for the word at the primary cursor, below it
    /// (above it at the bottom of the editor), the chosen one marked.
    fn draw_completion(
        &self,
        renderer: &mut iced::Renderer,
        frame: &Frame<'_>,
        list: CompletionMarks<'_>,
    ) {
        let head = frame.document.selections().primary().head;
        let (line, column) = frame.document.char_to_line_col(head);
        let Some((x, _, line_top)) = frame.cell(line, column.saturating_sub(list.prefix_len))
        else {
            return;
        };
        let ui = &self.theme.source.ui;
        // Measured only; see `draw_tooltip`.
        let widest = list
            .words
            .iter()
            .map(|word| Paragraph::with_text(tooltip_text(word.as_str(), self.theme)).min_bounds())
            .fold(0.0_f32, |widest, size| widest.max(size.width));
        let first = list.selected.saturating_sub(COMPLETION_ROWS - 1);
        let shown = &list.words[first..list.words.len().min(first + COMPLETION_ROWS)];
        let bounds = frame.geometry.bounds;
        let mut area = Rectangle {
            x: x - COMPLETION_PADDING - COMPLETION_INSET,
            y: line_top + frame.geometry.line_height + 2.0,
            width: widest + 2.0 * (COMPLETION_PADDING + COMPLETION_INSET),
            height: shown.len() as f32 * COMPLETION_ROW + 2.0 * COMPLETION_INSET,
        };
        if area.y + area.height > bounds.y + bounds.height {
            area.y = line_top - 2.0 - area.height;
        }
        area.x = area
            .x
            .min(bounds.x + bounds.width - area.width - 4.0)
            .max(bounds.x);
        let shadow = self.shadow;
        renderer.with_layer(bounds, |renderer| {
            let card = Quad {
                bounds: area,
                border: Border::default()
                    .rounded(6)
                    .width(1)
                    .color(color(ui.border)),
                shadow,
                ..Quad::default()
            };
            renderer.fill_quad(card, color(ui.chrome));
            for (index, word) in shown.iter().enumerate() {
                let row = Rectangle {
                    x: area.x + COMPLETION_INSET,
                    y: area.y + COMPLETION_INSET + index as f32 * COMPLETION_ROW,
                    width: area.width - 2.0 * COMPLETION_INSET,
                    height: COMPLETION_ROW,
                };
                if first + index == list.selected {
                    quad(
                        renderer,
                        row,
                        color(ui.accent_soft),
                        Border::default().rounded(4),
                    );
                }
                let text = tooltip_text(word.clone(), self.theme);
                let height = TOOLTIP_SIZE * 1.3;
                renderer.fill_text(
                    text::Text {
                        bounds: Size::new(widest, height),
                        ..text
                    },
                    Point::new(
                        row.x + COMPLETION_PADDING,
                        row.y + (COMPLETION_ROW - height) / 2.0,
                    ),
                    color(ui.text),
                    area,
                );
            }
        });
    }

    /// The name and code point of the character under the mouse, below it
    /// (above it at the bottom of the editor).
    fn draw_tooltip(&self, renderer: &mut iced::Renderer, frame: &Frame<'_>, hover: &Hover) {
        let Some((x, _, line_top)) = frame.cell(hover.line, hover.column) else {
            return;
        };
        let ui = &self.theme.source.ui;
        // Only to measure: the renderer keeps a weak reference to drawn
        // paragraphs, so a paragraph dropped after `draw` is not drawn.
        let size = Paragraph::with_text(tooltip_text(hover.text.as_str(), self.theme)).min_bounds();
        let bounds = frame.geometry.bounds;
        let mut area = Rectangle {
            x,
            y: line_top + frame.geometry.line_height + 4.0,
            width: size.width + 2.0 * TOOLTIP_PADDING.x,
            height: size.height + 2.0 * TOOLTIP_PADDING.y,
        };
        if area.y + area.height > bounds.y + bounds.height {
            area.y = line_top - 4.0 - area.height;
        }
        area.x = area
            .x
            .min(bounds.x + bounds.width - area.width - 4.0)
            .max(bounds.x);
        let shadow = self.shadow;
        renderer.with_layer(bounds, |renderer| {
            let quad = Quad {
                bounds: area,
                border: Border::default()
                    .rounded(6)
                    .width(1)
                    .color(color(ui.border)),
                shadow,
                ..Quad::default()
            };
            renderer.fill_quad(quad, color(ui.chrome));
            renderer.fill_text(
                text::Text {
                    bounds: size,
                    ..tooltip_text(hover.text.clone(), self.theme)
                },
                area.position() + TOOLTIP_PADDING,
                color(ui.text),
                area,
            );
        });
    }
}

/// The tooltip text in the editor font at a fixed size.
fn tooltip_text<T>(content: T, theme: &EditorTheme) -> text::Text<T> {
    text::Text {
        content,
        bounds: Size::INFINITE,
        size: Pixels(TOOLTIP_SIZE),
        line_height: text::LineHeight::Relative(1.3),
        font: theme.font,
        align_x: text::Alignment::Left,
        align_y: alignment::Vertical::Top,
        shaping: text::Shaping::Basic,
        wrapping: text::Wrapping::None,
    }
}

/// The bracket matching the one at the primary cursor, worked out once per
/// document and revision.
pub(super) fn bracket_pair(
    cache: &mut Cache,
    document: &Document,
    head: usize,
) -> Option<(usize, usize)> {
    let revision = (document.identity(), document.revision(), head);
    match cache.bracket {
        Some((seen, pair)) if seen == revision => pair,
        _ => {
            let pair = document.bracket_pair(head);
            cache.bracket = Some((revision, pair));
            pair
        }
    }
}

/// One frame's view of the document: what is visible and where.
pub(super) struct Frame<'a> {
    pub document: &'a Document,
    pub theme: &'a EditorTheme,
    pub geometry: &'a Geometry,
    pub cache: &'a Cache,
    pub scroll_y: f64,
    pub scroll_x: f32,
    pub visible: Range<usize>,
    /// The line of the primary cursor this editor shows.
    pub cursor_line: usize,
}

impl Frame<'_> {
    pub fn origin(&self, shaped: &ShapedLine) -> f32 {
        self.geometry.text_origin(&shaped.display, self.scroll_x)
    }

    /// Where the paragraph of a wrapped line is drawn for one of its rows:
    /// the first column of the row at the left edge of the text.
    fn row_origin(&self, shaped: &ShapedLine, wrapped: &WrappedLine, row: usize) -> f32 {
        self.geometry.text_clip.x - shaped.x_of_column(wrapped.starts[row].column)
    }

    /// Where a column of a visible line is drawn: its x and the top of its
    /// row (a line has several when lines wrap).
    pub fn place(&self, line: usize, column: usize) -> Option<(f32, f32)> {
        let shaped = self.cache.lines.get(&line)?;
        Some(match self.geometry.wrapped(line) {
            Some(wrapped) => {
                let row = wrapped.row_of(column);
                (
                    self.row_origin(shaped, wrapped, row) + shaped.x_of_column(column),
                    wrapped.row_top(row, self.geometry.line_height),
                )
            }
            None => (
                self.origin(shaped) + shaped.x_of_column(column),
                self.geometry.line_top(line, self.scroll_y),
            ),
        })
    }

    /// Left and right edge of the character at a column of a visible line,
    /// and the top of its row; past the end of the line one cell wide.
    fn cell(&self, line: usize, column: usize) -> Option<(f32, f32, f32)> {
        let shaped = self.cache.lines.get(&line)?;
        let (x0, top) = self.place(line, column)?;
        let width = if column < shaped.display.columns().end {
            shaped.x_of_column(column + 1) - shaped.x_of_column(column)
        } else {
            self.geometry.char_width
        };
        Some((x0, x0 + width, top))
    }

    /// The part of a row between two x positions that lies in the text area.
    pub fn clipped(&self, top: f32, x0: f32, x1: f32) -> Option<Rectangle> {
        Rectangle {
            x: x0,
            y: top,
            width: (x1 - x0).max(0.0),
            height: self.geometry.line_height,
        }
        .intersection(&self.geometry.text_clip)
    }

    /// The areas of the columns `start..end` of a visible line in the text
    /// area, one per row they cover.
    fn spans(&self, line: usize, start: usize, end: usize) -> Vec<Rectangle> {
        let Some(shaped) = self.cache.lines.get(&line) else {
            return Vec::new();
        };
        let Some(wrapped) = self.geometry.wrapped(line) else {
            let origin = self.origin(shaped);
            let top = self.geometry.line_top(line, self.scroll_y);
            let (x0, x1) = (shaped.x_of_column(start), shaped.x_of_column(end));
            return self
                .clipped(top, origin + x0, origin + x1)
                .into_iter()
                .collect();
        };
        let mut areas = Vec::new();
        for row in wrapped.row_of(start)..=wrapped.row_of(end) {
            let from = start.max(wrapped.starts[row].column);
            let to = wrapped
                .starts
                .get(row + 1)
                .map_or(end, |next| end.min(next.column));
            // A span that only touches a row start belongs to the row above.
            if to < from || (to == from && start != end) {
                continue;
            }
            let origin = self.row_origin(shaped, wrapped, row);
            let top = wrapped.row_top(row, self.geometry.line_height);
            let (x0, x1) = (shaped.x_of_column(from), shaped.x_of_column(to));
            areas.extend(self.clipped(top, origin + x0, origin + x1));
        }
        areas
    }

    fn current_line(&self, renderer: &mut iced::Renderer) {
        let line = self.cursor_line;
        if self.visible.contains(&line) {
            let bounds = self.geometry.bounds;
            let rows = self.geometry.wrapped(line).map_or(1, WrappedLine::rows);
            let area = Rectangle {
                x: bounds.x,
                y: self.geometry.line_top(line, self.scroll_y),
                width: bounds.width,
                height: rows as f32 * self.geometry.line_height,
            };
            fill(renderer, area, self.theme.current_line);
        }
    }

    /// A dot in the accent colour left of the number of every bookmarked
    /// line (GOAL.md, M25).
    fn bookmarks(&self, renderer: &mut iced::Renderer) {
        let marked = self.document.bookmarks().range(self.visible.clone());
        let size = BOOKMARK_SIZE.min(self.geometry.line_height * 0.6);
        let x = self.geometry.bounds.x + BOOKMARK_OFFSET;
        let accent = color(self.theme.source.ui.accent);
        for &line in marked {
            if self.geometry.is_hidden(line) {
                continue;
            }
            let top = self.geometry.line_top(line, self.scroll_y);
            let y = top + (self.geometry.line_height - size) / 2.0;
            let dot = Rectangle::new(Point::new(x, y), Size::new(size, size));
            if let Some(dot) = dot.intersection(&self.geometry.bounds) {
                quad(renderer, dot, accent, Border::default().rounded(size / 2.0));
            }
        }
    }

    /// Search matches as rounded areas; the one the primary selection
    /// covers is the current match and gets a border.
    fn find_matches(&self, renderer: &mut iced::Renderer, primary: &Selection) {
        for (&line, matches) in &self.cache.matches {
            let line_start = self.document.line_to_char(line);
            for range in matches {
                let current = primary.range() == (line_start + range.start..line_start + range.end);
                let border = Border::default().rounded(MATCH_RADIUS);
                let border = if current {
                    border.width(CURRENT_MATCH_BORDER).color(self.theme.cursor)
                } else {
                    border
                };
                for area in self.spans(line, range.start, range.end) {
                    quad(renderer, area, self.theme.find_match, border);
                }
            }
        }
    }

    /// Selections line by line; a selected line break shows as one cell.
    fn selections(&self, renderer: &mut iced::Renderer, selections: &[Selection], color: Color) {
        let last_visible = self.visible.end.saturating_sub(1);
        for selection in selections.iter().filter(|s| !s.is_empty()) {
            let start = self.document.char_to_line_col(selection.start());
            let end = self.document.char_to_line_col(selection.end());
            for line in start.0.max(self.visible.start)..=end.0.min(last_visible) {
                for area in self.selection_on_line(line, start, end) {
                    fill(renderer, area, color);
                }
            }
        }
    }

    /// The selected parts of `line` for a selection from `start` to `end`
    /// (line and column each), one per row.
    fn selection_on_line(
        &self,
        line: usize,
        start: (usize, usize),
        end: (usize, usize),
    ) -> Vec<Rectangle> {
        let Some(shaped) = self.cache.lines.get(&line) else {
            return Vec::new();
        };
        let line_end = shaped.display.columns().end;
        let from = if line == start.0 { start.1 } else { 0 };
        let to = if line == end.0 { end.1 } else { line_end };
        let mut areas = self.spans(line, from, to);
        // Only rows on screen are shaped; the line break is after the last.
        let shows_end = self
            .geometry
            .wrapped(line)
            .is_none_or(|wrapped| wrapped.window.end == usize::MAX);
        if line != end.0 && shows_end {
            // The selected line break: one cell after the text.
            match areas.last_mut() {
                Some(last) => last.width += self.geometry.char_width,
                None => areas.extend(
                    self.place(line, line_end)
                        .and_then(|(x, top)| self.clipped(top, x, x + self.geometry.char_width)),
                ),
            }
        }
        areas
    }

    /// Both brackets of the pair at the primary cursor.
    fn brackets(&self, renderer: &mut iced::Renderer, pair: Option<(usize, usize)>) {
        let Some((open, close)) = pair else {
            return;
        };
        for position in [open, close] {
            let (line, column) = self.document.char_to_line_col(position);
            let Some((x0, x1, top)) = self.cell(line, column) else {
                continue;
            };
            if let Some(area) = self.clipped(top, x0, x1) {
                let border = Border::default()
                    .rounded(BOX_RADIUS)
                    .width(1)
                    .color(self.theme.whitespace);
                quad(renderer, area, self.theme.bracket_match, border);
            }
        }
    }

    /// Frames for control and invisible Unicode characters; their labels
    /// follow with the text.
    fn boxes(&self, renderer: &mut iced::Renderer) {
        for (&line, shaped) in &self.cache.lines {
            for mark in &shaped.display.boxes {
                let Some((x0, x1, top)) = self.cell(line, mark.column) else {
                    continue;
                };
                let inset = (self.geometry.line_height * 0.16).round();
                let frame = Rectangle {
                    x: x0 + 1.0,
                    y: top + inset,
                    width: (x1 - x0 - 2.0).max(2.0),
                    height: self.geometry.line_height - 2.0 * inset,
                };
                if let Some(area) = frame.intersection(&self.geometry.text_clip) {
                    let border = Border::default()
                        .rounded(BOX_RADIUS)
                        .width(1)
                        .color(self.theme.control_char);
                    quad(renderer, area, Color::TRANSPARENT, border);
                }
            }
        }
    }

    /// Where the caret at a column of a line is drawn, by the theme's shape.
    fn caret_area(&self, line: usize, column: usize) -> Option<Rectangle> {
        let (x0, x1, top) = self.cell(line, column)?;
        let line_height = self.geometry.line_height;
        let width = self.theme.cursor_width;
        let area = match self.theme.cursor_shape {
            CursorShape::Bar => Rectangle::new(
                Point::new(x0 - width / 2.0, top),
                Size::new(width, line_height),
            ),
            CursorShape::Block => {
                Rectangle::new(Point::new(x0, top), Size::new(x1 - x0, line_height))
            }
            CursorShape::Underline => Rectangle::new(
                Point::new(x0, top + line_height - width - (line_height * 0.12).round()),
                Size::new(x1 - x0, width),
            ),
        };
        area.intersection(&self.geometry.text_clip)
    }

    fn carets(&self, renderer: &mut iced::Renderer, selections: &[Selection]) {
        for selection in selections {
            let (line, column) = self.document.char_to_line_col(selection.head);
            if let Some(area) = self.caret_area(line, column) {
                fill(renderer, area, self.theme.cursor);
            }
        }
    }

    /// The letters under block carets, in the background colour on the
    /// caret, so they stay readable.
    fn block_letters(&self, renderer: &mut iced::Renderer, selections: &[Selection]) {
        for selection in selections {
            let (line, column) = self.document.char_to_line_col(selection.head);
            let Some(shaped) = self.cache.lines.get(&line) else {
                continue;
            };
            let display = &shaped.display;
            let (Some(start), Some(end)) = (display.byte_of(column), display.byte_of(column + 1))
            else {
                continue;
            };
            let letter = &display.text[start..end];
            let Some(area) = self
                .caret_area(line, column)
                .filter(|_| !letter.trim().is_empty())
            else {
                continue;
            };
            let Some((x, top)) = self.place(line, column) else {
                continue;
            };
            let position = Point::new(x, top);
            renderer.with_layer(area, |renderer| {
                fill(renderer, area, self.theme.cursor);
                renderer.fill_text(
                    self.text_of(letter.to_string()),
                    position,
                    self.theme.background,
                    area,
                );
            });
        }
    }

    fn text_of(&self, content: String) -> text::Text<String> {
        text::Text {
            content,
            bounds: Size::new(f32::INFINITY, self.geometry.line_height),
            size: Pixels(self.theme.font_size),
            line_height: text::LineHeight::Absolute(Pixels(self.geometry.line_height)),
            font: self.theme.font,
            align_x: text::Alignment::Left,
            align_y: alignment::Vertical::Top,
            shaping: text::Shaping::Advanced,
            wrapping: text::Wrapping::None,
        }
    }

    /// Marks beside the line numbers for lines changed since the last
    /// commit: a bar for added lines, a dashed bar for changed ones (so
    /// the two differ in more than colour) and a short crossbar where lines
    /// were removed.
    pub fn line_change_marks(&self, renderer: &mut iced::Renderer, changes: &[LineChange]) {
        let diff = &self.theme.source.diff;
        let x = self.geometry.gutter_right + CHANGE_MARK_OFFSET;
        let visible = &self.visible;
        // In ascending order: skip what ends above the screen.
        let first = changes.partition_point(|change| change.lines.end < visible.start);
        for change in &changes[first..] {
            if change.lines.start > visible.end {
                break;
            }
            let top = self.geometry.line_top(change.lines.start, self.scroll_y);
            let area = match change.kind {
                LineChangeKind::Removed => Rectangle::new(
                    Point::new(x - 2.0, top - 2.0),
                    Size::new(CHANGE_MARK_WIDTH + 4.0, 4.0),
                ),
                LineChangeKind::Added | LineChangeKind::Modified => {
                    let bottom = self.geometry.line_top(change.lines.end, self.scroll_y);
                    Rectangle::new(
                        Point::new(x, top),
                        Size::new(CHANGE_MARK_WIDTH, bottom - top),
                    )
                }
            };
            let Some(area) = area.intersection(&self.geometry.bounds) else {
                continue;
            };
            match change.kind {
                LineChangeKind::Added => fill(renderer, area, color(diff.added_mark)),
                LineChangeKind::Removed => fill(renderer, area, color(diff.removed_mark)),
                LineChangeKind::Modified => dashes(renderer, area, color(diff.changed_mark)),
            }
        }
    }

    /// Line numbers, lines and their labels.
    fn text(&self, renderer: &mut iced::Renderer) {
        let cursor_line = self.cursor_line;
        for index in self.visible.clone() {
            let top = self.geometry.line_top(index, self.scroll_y);
            if let Some(number) = self.cache.numbers.get(&index) {
                let color = if index == cursor_line {
                    self.theme.foreground
                } else {
                    self.theme.line_number
                };
                renderer.fill_paragraph(
                    number,
                    Point::new(self.geometry.gutter_right - number.min_bounds().width, top),
                    color,
                    self.geometry.bounds,
                );
            }
            let Some(shaped) = self.cache.lines.get(&index) else {
                continue;
            };
            match self.geometry.wrapped(index) {
                Some(wrapped) => self.wrapped_text(renderer, shaped, wrapped),
                None => renderer.fill_paragraph(
                    &shaped.paragraph,
                    Point::new(self.origin(shaped), top),
                    self.theme.foreground,
                    self.geometry.text_clip,
                ),
            }
            self.labels(renderer, index, shaped);
        }
    }

    /// A wrapped line row by row: its paragraph, moved so that the row
    /// starts at the left edge and cut off where the next row begins.
    fn wrapped_text(
        &self,
        renderer: &mut iced::Renderer,
        shaped: &ShapedLine,
        wrapped: &WrappedLine,
    ) {
        let clip = self.geometry.text_clip;
        let line_height = self.geometry.line_height;
        for row in 0..wrapped.rows() {
            let top = wrapped.row_top(row, line_height);
            if top + line_height < clip.y || top > clip.y + clip.height {
                continue;
            }
            let origin = self.row_origin(shaped, wrapped, row);
            let right = wrapped
                .starts
                .get(row + 1)
                .map_or(clip.x + clip.width, |next| {
                    origin + shaped.x_of_column(next.column)
                });
            let band = Rectangle {
                x: clip.x,
                y: top,
                width: (right - clip.x).max(0.0),
                height: line_height,
            };
            let Some(band) = band.intersection(&clip) else {
                continue;
            };
            renderer.fill_paragraph(
                &shaped.paragraph,
                Point::new(origin, top),
                self.theme.foreground,
                band,
            );
        }
    }

    /// Abbreviations in the boxes and the line ending after the text.
    fn labels(&self, renderer: &mut iced::Renderer, line: usize, shaped: &ShapedLine) {
        let clip = self.geometry.text_clip;
        for mark in &shaped.display.boxes {
            let Some(label) = mark.label.and_then(|label| self.cache.label(label)) else {
                continue;
            };
            let Some((x0, x1, top)) = self.cell(line, mark.column) else {
                continue;
            };
            let x = x0 + (x1 - x0 - label.min_bounds().width) / 2.0;
            renderer.fill_paragraph(label, Point::new(x, top), self.theme.control_char, clip);
        }
        let ending = shaped.display.ending;
        if let Some(label) = ending.and_then(|ending| self.cache.label(ending.name()))
            && let Some((end, top)) = self.place(line, shaped.display.columns().end)
        {
            let x = end + self.geometry.char_width * 0.5;
            renderer.fill_paragraph(label, Point::new(x, top), self.theme.whitespace, clip);
        }
    }
}

/// `area` filled with dashes from top to bottom.
fn dashes(renderer: &mut iced::Renderer, area: Rectangle, color: Color) {
    let mut y = area.y;
    while y < area.y + area.height {
        let height = CHANGE_DASH.min(area.y + area.height - y);
        fill(
            renderer,
            Rectangle::new(Point::new(area.x, y), Size::new(area.width, height)),
            color,
        );
        y += CHANGE_DASH + CHANGE_GAP;
    }
}

pub(super) fn fill(renderer: &mut iced::Renderer, bounds: Rectangle, color: Color) {
    quad(renderer, bounds, color, Border::default());
}

pub(super) fn quad(renderer: &mut iced::Renderer, bounds: Rectangle, color: Color, border: Border) {
    renderer.fill_quad(
        Quad {
            bounds,
            border,
            ..Quad::default()
        },
        color,
    );
}

/// A single line of information at the bottom of the editor area.
fn draw_notice(
    renderer: &mut iced::Renderer,
    theme: &EditorTheme,
    bounds: Rectangle,
    notice: &str,
) {
    let height = theme.line_height + theme.padding_bottom;
    let area = Rectangle {
        x: bounds.x,
        y: bounds.y + bounds.height - height,
        width: bounds.width,
        height,
    };
    // A layer of its own: iced draws all text of a layer after its quads,
    // so the band would not cover the lines under it otherwise.
    renderer.with_layer(area, |renderer| {
        fill(renderer, area, theme.current_line);
        renderer.fill_text(
            text::Text {
                content: notice.to_string(),
                bounds: Size::new(area.width - theme.padding_left * 2.0, theme.line_height),
                size: Pixels(theme.font_size),
                line_height: text::LineHeight::Absolute(Pixels(theme.line_height)),
                font: theme.font,
                align_x: text::Alignment::Left,
                align_y: alignment::Vertical::Top,
                shaping: text::Shaping::Auto,
                wrapping: text::Wrapping::None,
            },
            Point::new(
                area.x + theme.padding_left,
                area.y + theme.padding_bottom / 2.0,
            ),
            theme.foreground,
            area,
        );
    });
}
