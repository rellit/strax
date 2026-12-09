//! Drawing the screen of a terminal: backgrounds, text runs, underlines
//! and the cursor, in the colours of the editor theme.
//!
//! Quads of a layer are drawn before its text, so backgrounds and the
//! selection can be filled first, row by row; the letter under a block
//! cursor needs a layer of its own on top.

use iced::advanced::Renderer as _;
use iced::advanced::renderer::Quad;
use iced::advanced::text::{self, Renderer as _};
use iced::{Border, Color, Font, Pixels, Rectangle, Size, alignment, font};

use strax_app::terminal::palette;

use super::Grid;
use crate::cell::Metrics;
use crate::theme::{EditorTheme, color};

/// Thickness of underlines and of the outline of an unfocused cursor.
const STROKE: f32 = 1.0;
/// Width of the cursor as a bar, height as an underline.
const BAR_WIDTH: f32 = 2.0;
/// Faint text keeps this much of its colour.
const DIM: f32 = 0.6;

/// How a cell is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Look {
    foreground: Color,
    /// `None`: the area's own background.
    background: Option<Color>,
    bold: bool,
    italic: bool,
    underline: bool,
}

/// The colours a screen is drawn with.
#[derive(Debug, Clone, Copy)]
pub(super) struct Colors {
    foreground: Color,
    background: Color,
    dark: bool,
}

impl Colors {
    pub(super) fn of(theme: &EditorTheme) -> Self {
        let background = theme.background;
        let [r, g, b, _] = background.into_rgba8();
        Self {
            foreground: theme.foreground,
            background,
            dark: palette::is_dark(strax_core::Color { r, g, b, a: 255 }),
        }
    }

    fn resolve(self, value: vt100::Color, default: Color) -> Color {
        match value {
            vt100::Color::Default => default,
            vt100::Color::Idx(index) => color(palette::indexed(index, self.dark)),
            vt100::Color::Rgb(r, g, b) => Color::from_rgb8(r, g, b),
        }
    }

    fn look(self, cell: &vt100::Cell) -> Look {
        let mut foreground = self.resolve(cell.fgcolor(), self.foreground);
        let mut background = match cell.bgcolor() {
            vt100::Color::Default => None,
            other => Some(self.resolve(other, self.background)),
        };
        if cell.inverse() {
            let behind = background.unwrap_or(self.background);
            background = Some(foreground);
            foreground = behind;
        }
        if cell.dim() {
            foreground = foreground.scale_alpha(DIM);
        }
        Look {
            foreground,
            background,
            bold: cell.bold(),
            italic: cell.italic(),
            underline: cell.underline(),
        }
    }
}

/// Draws the rows of a screen.
pub(super) struct Painter {
    pub grid: Grid,
    pub metrics: Metrics,
    pub colors: Colors,
    /// The terminal's area; nothing is drawn outside.
    pub clip: Rectangle,
}

impl Painter {
    /// Cells with a background of their own, neighbours with the same one
    /// as one rectangle.
    pub(super) fn backgrounds(
        &self,
        renderer: &mut iced::Renderer,
        screen: &vt100::Screen,
        row: u16,
        cols: u16,
    ) {
        let mut run: Option<(u16, u16, Color)> = None;
        for col in 0..cols {
            let background = screen
                .cell(row, col)
                .and_then(|cell| self.colors.look(cell).background);
            run = match (run, background) {
                (Some((start, end, color)), Some(next)) if next == color && end == col => {
                    Some((start, end + 1, color))
                }
                (previous, next) => {
                    if let Some((start, end, color)) = previous {
                        fill(renderer, self.grid.cells(row, start, end - start), color);
                    }
                    next.map(|color| (col, col + 1, color))
                }
            };
        }
        if let Some((start, end, color)) = run {
            fill(renderer, self.grid.cells(row, start, end - start), color);
        }
    }

    /// The text of a row: neighbouring ASCII cells with the same look as
    /// one run, which the monospaced font keeps on the grid; any other
    /// character on its own at its cell, so a wider glyph from a fallback
    /// font does not push the rest of the row.
    pub(super) fn text(
        &self,
        renderer: &mut iced::Renderer,
        screen: &vt100::Screen,
        row: u16,
        cols: u16,
    ) {
        let mut run = Run::default();
        for col in 0..cols {
            let Some(cell) = screen.cell(row, col) else {
                break;
            };
            if cell.is_wide_continuation() {
                continue;
            }
            let look = self.colors.look(cell);
            let contents = cell.contents();
            let ascii = contents.len() <= 1 && contents.is_ascii() && !cell.is_wide();
            if ascii && run.look == Some(look) {
                run.text.push(contents.chars().next().unwrap_or(' '));
                continue;
            }
            self.run(renderer, row, &run);
            let width = if cell.is_wide() { 2 } else { 1 };
            run = Run {
                start: col,
                look: Some(look),
                text: if contents.is_empty() {
                    " ".into()
                } else {
                    contents.into()
                },
            };
            if !ascii {
                self.run_of_width(renderer, row, &run, width);
                run = Run::default();
            }
        }
        self.run(renderer, row, &run);
    }

    fn run(&self, renderer: &mut iced::Renderer, row: u16, run: &Run) {
        let width = u16::try_from(run.text.chars().count()).unwrap_or(u16::MAX);
        self.run_of_width(renderer, row, run, width);
    }

    fn run_of_width(&self, renderer: &mut iced::Renderer, row: u16, run: &Run, width: u16) {
        let Some(look) = run.look else {
            return;
        };
        let area = self.grid.cells(row, run.start, width);
        if look.underline {
            let line = Rectangle {
                y: area.y + area.height - 2.0 * STROKE,
                height: STROKE,
                ..area
            };
            fill(renderer, line, look.foreground);
        }
        let text = run.text.trim_end();
        if text.is_empty() {
            return;
        }
        renderer.fill_text(
            self.text_of(text.to_owned(), look),
            area.position(),
            look.foreground,
            self.clip,
        );
    }

    fn text_of(&self, content: String, look: Look) -> text::Text<String> {
        let font = Font {
            weight: if look.bold {
                font::Weight::Bold
            } else {
                self.metrics.font.weight
            },
            style: if look.italic {
                font::Style::Italic
            } else {
                self.metrics.font.style
            },
            ..self.metrics.font
        };
        text::Text {
            content,
            bounds: Size::new(f32::INFINITY, self.metrics.line_height),
            size: Pixels(self.metrics.font_size),
            line_height: text::LineHeight::Absolute(Pixels(self.metrics.line_height)),
            font,
            align_x: text::Alignment::Left,
            align_y: alignment::Vertical::Top,
            shaping: text::Shaping::Advanced,
            wrapping: text::Wrapping::None,
        }
    }

    /// The cursor in the program's shape: filled with its letter on top
    /// while the terminal has the keyboard, an outline otherwise.
    pub(super) fn cursor(
        &self,
        renderer: &mut iced::Renderer,
        screen: &vt100::Screen,
        ink: Color,
        focused: bool,
    ) {
        let (row, col) = screen.cursor_position();
        if row >= self.grid.size.rows || col >= self.grid.size.cols {
            return;
        }
        let cell = screen.cell(row, col);
        let width = if cell.is_some_and(vt100::Cell::is_wide) {
            2
        } else {
            1
        };
        let area = self.grid.cells(row, col, width);
        if !focused {
            let outline = Quad {
                bounds: area,
                border: Border::default().width(STROKE).color(ink),
                ..Quad::default()
            };
            renderer.fill_quad(outline, Color::TRANSPARENT);
            return;
        }
        match screen.cursor_style() {
            vt100::CursorStyle::BlinkUnderline | vt100::CursorStyle::SteadyUnderline => {
                let line = Rectangle {
                    y: area.y + area.height - BAR_WIDTH,
                    height: BAR_WIDTH,
                    ..area
                };
                fill(renderer, line, ink);
            }
            vt100::CursorStyle::BlinkVerticalBar | vt100::CursorStyle::SteadyVerticalBar => {
                fill(
                    renderer,
                    Rectangle {
                        width: BAR_WIDTH,
                        ..area
                    },
                    ink,
                );
            }
            _ => self.block(renderer, cell, area, ink),
        }
    }

    /// A filled block with the letter under it in the colour of the
    /// background. The letter must come after the block, so both go into a
    /// layer of their own above the row's text.
    fn block(
        &self,
        renderer: &mut iced::Renderer,
        cell: Option<&vt100::Cell>,
        area: Rectangle,
        ink: Color,
    ) {
        let letter = cell.map(vt100::Cell::contents).unwrap_or_default();
        let look = cell.map(|cell| self.colors.look(cell));
        let background = look
            .and_then(|look| look.background)
            .unwrap_or(self.colors.background);
        renderer.with_layer(self.clip, |renderer| {
            fill(renderer, area, ink);
            if let Some(look) = look
                && !letter.trim().is_empty()
            {
                renderer.fill_text(
                    self.text_of(letter.to_owned(), look),
                    area.position(),
                    background,
                    self.clip,
                );
            }
        });
    }
}

/// Cells drawn with one call.
#[derive(Debug, Default)]
struct Run {
    start: u16,
    look: Option<Look>,
    text: String,
}

pub(super) fn fill(renderer: &mut iced::Renderer, bounds: Rectangle, color: Color) {
    renderer.fill_quad(
        Quad {
            bounds,
            ..Quad::default()
        },
        color,
    );
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU16;

    use super::*;

    #[test]
    fn inverse_cells_swap_text_and_background() {
        let size = |value| NonZeroU16::new(value).expect("not zero");
        let mut parser = vt100::Parser::new(size(2), size(10), 0);
        parser.process(b"\x1b[7mx\x1b[0m\x1b[41;32my");
        let colors = Colors {
            foreground: Color::WHITE,
            background: Color::BLACK,
            dark: true,
        };
        let screen = parser.screen();
        let inverse = colors.look(screen.cell(0, 0).expect("cell"));
        assert_eq!(inverse.foreground, Color::BLACK);
        assert_eq!(inverse.background, Some(Color::WHITE));
        let coloured = colors.look(screen.cell(0, 1).expect("cell"));
        assert_eq!(coloured.foreground, color(palette::indexed(2, true)));
        assert_eq!(coloured.background, Some(color(palette::indexed(1, true))));
    }

    #[test]
    fn faint_text_is_drawn_lighter() {
        let size = |value| NonZeroU16::new(value).expect("not zero");
        let mut parser = vt100::Parser::new(size(1), size(4), 0);
        parser.process(b"\x1b[2mx");
        let colors = Colors {
            foreground: Color::WHITE,
            background: Color::BLACK,
            dark: true,
        };
        let look = colors.look(parser.screen().cell(0, 0).expect("cell"));
        assert_eq!(look.foreground, Color::WHITE.scale_alpha(DIM));
    }
}
