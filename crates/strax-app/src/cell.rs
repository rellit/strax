//! The character cell of the editor font, for views that put text on a
//! grid: the terminal and the views of extensions.

use iced::advanced::graphics::text::Paragraph;
use iced::advanced::text::{self, Paragraph as _};
use iced::{Font, Pixels, Size, alignment};

use crate::theme::EditorTheme;

/// The size of a character cell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    pub font: Font,
    pub font_size: f32,
    pub line_height: f32,
    pub char_width: f32,
}

impl Metrics {
    /// The cell of the editor font: as wide as its digits, as high as an
    /// editor line.
    pub fn measure(theme: &EditorTheme) -> Self {
        let sample = "0123456789";
        let paragraph = Paragraph::with_text(text::Text {
            content: sample,
            bounds: Size::INFINITE,
            size: Pixels(theme.font_size),
            line_height: text::LineHeight::Absolute(Pixels(theme.line_height)),
            font: theme.font,
            align_x: text::Alignment::Left,
            align_y: alignment::Vertical::Top,
            shaping: text::Shaping::Basic,
            wrapping: text::Wrapping::None,
        });
        let char_width = paragraph.min_bounds().width / sample.len() as f32;
        Self {
            font: theme.font,
            font_size: theme.font_size,
            line_height: theme.line_height,
            // A font without digits measures nothing; half the size is
            // what monospaced fonts have.
            char_width: if char_width > 0.0 {
                char_width
            } else {
                theme.font_size / 2.0
            },
        }
    }

    /// Whether these are still the metrics of `theme` (zoom and font).
    pub fn fits(&self, theme: &EditorTheme) -> bool {
        self.font == theme.font
            && self.font_size == theme.font_size
            && self.line_height == theme.line_height
    }
}
