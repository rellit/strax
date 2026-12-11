//! One side of a comparison (docs/DESIGN.md, "Vergleichsansicht"): the
//! editor stands its lines in rows with placeholders, colours added,
//! removed and changed lines, marks the changed words and characters and
//! puts `+` or `−` beside the line numbers, so the kind of a line does not
//! depend on colour alone.

use iced::advanced::text::Renderer as _;
use iced::{Border, Point, Rectangle, Size};

use strax_app::compare::{Alignment, CompareOptions, Gaps, InlineMarks, LineKind, Side};
use strax_core::Document;

use super::draw::{Frame, fill, quad};
use crate::theme::color;

/// Beside lines that only the right side has, or that differ there.
pub(super) const ADDED_SIGN: &str = "+";
/// Beside lines that only the left side has, or that differ there.
pub(super) const REMOVED_SIGN: &str = "−";
/// Corner radius of changed words and characters.
const MARK_RADIUS: f32 = 3.0;

/// What the editor needs to draw one side of a comparison.
#[derive(Clone, Copy)]
pub struct CompareMarks<'a> {
    /// The side this editor shows.
    pub side: Side,
    pub alignment: &'a Alignment,
    /// Word and character marks, worked out for the lines drawn.
    pub inline: &'a InlineMarks,
    /// Left and right document.
    pub documents: [&'a Document; 2],
    pub options: CompareOptions,
}

impl CompareMarks<'_> {
    /// The placeholder rows of this side.
    pub(super) fn gaps(&self) -> Gaps {
        self.alignment.gaps(self.side).clone()
    }

    fn sign(&self, kind: LineKind) -> Option<&'static str> {
        match (kind, self.side) {
            (LineKind::Equal, _) => None,
            (_, Side::Left) => Some(REMOVED_SIGN),
            (_, Side::Right) => Some(ADDED_SIGN),
        }
    }
}

impl Frame<'_> {
    /// The background of every differing line and of the placeholder rows,
    /// over the whole width.
    pub(super) fn compare_rows(&self, renderer: &mut iced::Renderer, marks: &CompareMarks<'_>) {
        let diff = &self.theme.source.diff;
        let bounds = self.geometry.bounds;
        let (left, right) = (bounds.x, bounds.x + bounds.width);
        for line in self.visible.clone() {
            let background = match marks.alignment.kind(marks.side, line) {
                LineKind::Equal => continue,
                LineKind::Changed => diff.changed_line,
                LineKind::Added => diff.added_line,
                LineKind::Removed => diff.removed_line,
            };
            let area = self
                .geometry
                .line_rectangle(line, self.scroll_y, left, right);
            fill(renderer, area, color(background));
        }
        let Some(gaps) = &self.geometry.gaps else {
            return;
        };
        let ui = &self.theme.source.ui;
        let line_height = self.geometry.line_height;
        for rows in gaps.placeholders(self.geometry.visible_rows(self.scroll_y)) {
            let area = Rectangle {
                x: left,
                y: self.geometry.row_top(rows.start, self.scroll_y),
                width: bounds.width,
                height: rows.len() as f32 * line_height,
            };
            let Some(area) = area.intersection(&bounds) else {
                continue;
            };
            fill(renderer, area, color(ui.chrome));
            let edge = |y: f32| Rectangle::new(Point::new(left, y), Size::new(bounds.width, 1.0));
            for line in [edge(area.y), edge(area.y + area.height - 1.0)] {
                if let Some(line) = line.intersection(&bounds) {
                    fill(renderer, line, color(ui.border));
                }
            }
        }
    }

    /// The changed words and characters of changed lines.
    pub(super) fn compare_inline(&self, renderer: &mut iced::Renderer, marks: &CompareMarks<'_>) {
        let background = color(self.theme.source.diff.changed_char);
        for line in self.visible.clone() {
            let Some(shaped) = self.cache.lines.get(&line) else {
                continue;
            };
            let columns = marks.inline.line(
                marks.alignment,
                marks.side,
                line,
                marks.documents,
                &marks.options,
            );
            let origin = self.origin(shaped);
            let top = self.geometry.line_top(line, self.scroll_y);
            for range in columns {
                let x0 = origin + shaped.x_of_column(range.start);
                let x1 = origin + shaped.x_of_column(range.end);
                if let Some(area) = self.clipped(top, x0, x1) {
                    let border = Border::default().rounded(MARK_RADIUS);
                    quad(renderer, area, background, border);
                }
            }
        }
    }

    /// `+` and `−` between the line numbers and the text.
    pub(super) fn compare_signs(&self, renderer: &mut iced::Renderer, marks: &CompareMarks<'_>) {
        let gap_left = self.geometry.gutter_right;
        let gap_right = self.geometry.text_clip.x;
        for line in self.visible.clone() {
            let Some(sign) = marks.sign(marks.alignment.kind(marks.side, line)) else {
                continue;
            };
            let Some(paragraph) = self.cache.label(sign) else {
                continue;
            };
            let width = iced::advanced::text::Paragraph::min_bounds(paragraph).width;
            let x = gap_left + (gap_right - gap_left - width) / 2.0;
            let top = self.geometry.line_top(line, self.scroll_y);
            renderer.fill_paragraph(
                paragraph,
                Point::new(x, top),
                self.theme.line_number,
                self.geometry.bounds,
            );
        }
    }
}

/// The signs to shape before drawing a side.
pub(super) const SIGNS: [&str; 2] = [ADDED_SIGN, REMOVED_SIGN];
