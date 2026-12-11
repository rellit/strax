//! Marks for code folding (GOAL.md, M28) between the line numbers and the
//! text: ▸ beside every folded block, ▾ beside the blocks that can fold
//! while the mouse is over the line numbers, and ⋯ after the first line of
//! a folded block. A click on a mark folds or unfolds its block.

use iced::advanced::text::{Paragraph as _, Renderer as _};
use iced::{Border, Color, Point, Rectangle};

use super::draw::{Frame, quad};
use super::geometry::Geometry;
use crate::theme::color;

const FOLDED: &str = "▸";
const FOLDABLE: &str = "▾";
const HIDDEN: &str = "⋯";

/// The signs to shape before drawing a document that can fold.
pub(super) const SIGNS: [&str; 3] = [FOLDED, FOLDABLE, HIDDEN];

/// Where the marks begin right of the line numbers; the change marks of
/// Git sit before them.
const MARK_OFFSET: f32 = 11.0;
const HIDDEN_RADIUS: f32 = 3.0;

/// Whether a click at `x` hits the marks of folding.
pub(super) fn is_on_marks(geometry: &Geometry, x: f32) -> bool {
    (geometry.gutter_right + MARK_OFFSET - 2.0..geometry.text_clip.x).contains(&x)
}

impl Frame<'_> {
    /// ▸ and ▾ beside the line numbers, ⋯ after folded lines. `starts`
    /// are the visible lines that start a block, to show a ▾ beside those
    /// that are open; empty while the mouse is elsewhere.
    pub(super) fn fold_marks(&self, renderer: &mut iced::Renderer, starts: &[usize]) {
        let folds = self.document.folds();
        if folds.is_empty() && starts.is_empty() {
            return;
        }
        let x = self.geometry.gutter_right + MARK_OFFSET;
        let accent = color(self.theme.source.ui.accent);
        let folded = folds.range(self.visible.clone()).copied();
        let mut lines: Vec<usize> = folded.chain(starts.iter().copied()).collect();
        lines.sort_unstable();
        lines.dedup();
        for line in lines {
            if self.geometry.is_hidden(line) || !self.cache.lines.contains_key(&line) {
                continue;
            }
            let folded = folds.contains(&line);
            let (sign, ink) = if folded {
                (FOLDED, accent)
            } else {
                (FOLDABLE, self.theme.line_number)
            };
            let top = self.geometry.line_top(line, self.scroll_y);
            if let Some(paragraph) = self.cache.label(sign) {
                let bounds = self.geometry.bounds;
                renderer.fill_paragraph(paragraph, Point::new(x, top), ink, bounds);
            }
            if folded {
                self.hidden_lines_mark(renderer, line);
            }
        }
    }

    /// ⋯ in a frame after the text of a folded line.
    fn hidden_lines_mark(&self, renderer: &mut iced::Renderer, line: usize) {
        let end = self.document.line(line).text.chars().count();
        let (Some((x, top)), Some(paragraph)) = (self.place(line, end), self.cache.label(HIDDEN))
        else {
            return;
        };
        let char_width = self.geometry.char_width;
        let width = paragraph.min_bounds().width + char_width;
        let inset = (self.geometry.line_height * 0.16).round();
        let frame = Rectangle {
            x: x + char_width,
            y: top + inset,
            width,
            height: self.geometry.line_height - 2.0 * inset,
        };
        let Some(area) = frame.intersection(&self.geometry.text_clip) else {
            return;
        };
        let border = Border::default()
            .rounded(HIDDEN_RADIUS)
            .width(1)
            .color(self.theme.whitespace);
        quad(renderer, area, Color::TRANSPARENT, border);
        let text_x = frame.x + (width - paragraph.min_bounds().width) / 2.0;
        renderer.fill_paragraph(
            paragraph,
            Point::new(text_x, top),
            self.theme.whitespace,
            self.geometry.text_clip,
        );
    }
}
