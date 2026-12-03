//! The editor widget. It asks the document only for the visible lines, shapes
//! only those (and only their visible window) and keeps the shaped lines
//! between frames, so the size of the file does not matter.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;

use iced::advanced::graphics::text::Paragraph;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad};
use iced::advanced::text::{self, Paragraph as _, Renderer as _};
use iced::advanced::widget::{Tree, Widget, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell};
use iced::{
    Element, Event, Length, Pixels, Point, Rectangle, Size, Theme, alignment, keyboard, mouse,
};

use suni_app::display::{DisplayLine, cell_of};
use suni_core::Document;

use crate::theme::EditorTheme;

/// Cells shaped beyond the visible part of a line, on each side. Windows are
/// aligned to this, so small horizontal scrolls reuse the shaped lines.
const CELL_MARGIN: usize = 32;
/// Lines scrolled per notch of the mouse wheel.
const WHEEL_LINES: f64 = 3.0;

/// Draws a document, or a notice if there is none.
pub struct Editor<'a> {
    document: Option<&'a Document>,
    notice: Option<&'a str>,
    theme: &'a EditorTheme,
}

impl<'a> Editor<'a> {
    pub fn new(
        document: Option<&'a Document>,
        notice: Option<&'a str>,
        theme: &'a EditorTheme,
    ) -> Self {
        Self {
            document,
            notice,
            theme,
        }
    }
}

/// Scroll position and shaped lines; lives in the widget tree between frames.
#[derive(Default)]
struct State {
    /// Pixels from the top of the document. `f64` keeps whole pixels exact
    /// even for millions of lines.
    scroll_y: f64,
    scroll_x: f32,
    modifiers: keyboard::Modifiers,
    /// Filled while drawing, which only gets `&State`.
    cache: RefCell<Cache>,
}

#[derive(Default)]
struct Cache {
    /// The look the cached paragraphs were shaped with.
    theme: Option<EditorTheme>,
    char_width: f32,
    lines: HashMap<usize, ShapedLine>,
    numbers: HashMap<usize, Paragraph>,
}

struct ShapedLine {
    display: DisplayLine,
    paragraph: Paragraph,
}

impl Cache {
    /// Drops everything shaped with another font or size.
    fn prepare(&mut self, theme: &EditorTheme) {
        if self.theme.as_ref() != Some(theme) {
            self.lines.clear();
            self.numbers.clear();
            let sample = "0123456789";
            self.char_width = shape(sample, theme).min_bounds().width / sample.len() as f32;
            self.theme = Some(theme.clone());
        }
    }
}

impl Cache {
    /// Shapes the visible lines that are new or changed and forgets the
    /// others. Unchanged lines are reused, so scrolling by one line shapes one.
    fn shape_visible(
        &mut self,
        document: &Document,
        theme: &EditorTheme,
        visible: Range<usize>,
        window: Range<usize>,
    ) {
        for (index, line) in visible
            .clone()
            .zip(document.lines(visible.start, visible.len()))
        {
            let display = DisplayLine::new(&line.text, document.tab_width(), window.clone());
            let unchanged = self
                .lines
                .get(&index)
                .is_some_and(|shaped| shaped.display == display);
            if !unchanged {
                let paragraph = shape(&display.text, theme);
                self.lines.insert(index, ShapedLine { display, paragraph });
            }
            self.numbers
                .entry(index)
                .or_insert_with(|| shape(&(index + 1).to_string(), theme));
        }
        self.lines.retain(|index, _| visible.contains(index));
        self.numbers.retain(|index, _| visible.contains(index));
    }
}

fn shape(content: &str, theme: &EditorTheme) -> Paragraph {
    Paragraph::with_text(text::Text {
        content,
        bounds: Size::new(f32::INFINITY, theme.line_height),
        size: Pixels(theme.font_size),
        line_height: text::LineHeight::Absolute(Pixels(theme.line_height)),
        font: theme.font,
        align_x: text::Alignment::Left,
        align_y: alignment::Vertical::Top,
        shaping: text::Shaping::Auto,
        wrapping: text::Wrapping::None,
    })
}

/// The x offset of a byte position inside a shaped single-line paragraph.
fn x_of_byte(paragraph: &Paragraph, byte: usize) -> f32 {
    let buffer = paragraph.buffer();
    let Some(run) = buffer.layout_runs().next() else {
        return 0.0;
    };
    for glyph in run.glyphs {
        if glyph.start >= byte {
            return glyph.x;
        }
        if byte < glyph.end {
            // Inside a cluster (ligature, combining marks): interpolate.
            let part = (byte - glyph.start) as f32 / (glyph.end - glyph.start) as f32;
            return glyph.x + glyph.w * part;
        }
    }
    run.line_w
}

/// Where things are inside the widget for the current size and scroll position.
struct Geometry {
    bounds: Rectangle,
    line_height: f32,
    padding_top: f32,
    char_width: f32,
    /// Right edge of the line numbers.
    gutter_right: f32,
    /// The text area; text is clipped to it.
    text_clip: Rectangle,
}

impl Geometry {
    fn new(bounds: Rectangle, theme: &EditorTheme, char_width: f32, len_lines: usize) -> Self {
        let digits = len_lines.max(1).ilog10() as f32 + 1.0;
        let gutter_right = bounds.x + theme.padding_left + digits * char_width;
        let text_left = gutter_right + theme.gutter_gap;
        Self {
            bounds,
            line_height: theme.line_height,
            padding_top: theme.padding_top,
            char_width,
            gutter_right,
            text_clip: Rectangle {
                x: text_left,
                y: bounds.y,
                width: (bounds.x + bounds.width - text_left).max(0.0),
                height: bounds.height,
            },
        }
    }

    fn line_top(&self, line: usize, scroll_y: f64) -> f32 {
        let offset = self.padding_top as f64 + line as f64 * self.line_height as f64 - scroll_y;
        self.bounds.y + offset as f32
    }

    /// Lines that are at least partly visible.
    fn visible_lines(&self, scroll_y: f64, len_lines: usize) -> Range<usize> {
        let line_height = self.line_height as f64;
        let top = scroll_y - self.padding_top as f64;
        let first = (top / line_height).floor().max(0.0) as usize;
        let last = ((top + self.bounds.height as f64) / line_height)
            .ceil()
            .max(0.0) as usize;
        first.min(len_lines)..(last + 1).min(len_lines)
    }

    /// Number of lines that fit completely.
    fn page_lines(&self) -> usize {
        ((self.bounds.height / self.line_height).floor() as usize).max(1)
    }

    /// The cells to shape for a horizontal scroll position, aligned to the margin.
    fn cell_window(&self, scroll_x: f32) -> Range<usize> {
        let first = (scroll_x / self.char_width).floor() as usize;
        let last = ((scroll_x + self.text_clip.width) / self.char_width).ceil() as usize;
        let start = first.saturating_sub(CELL_MARGIN) / CELL_MARGIN * CELL_MARGIN;
        let end = (last + CELL_MARGIN).div_ceil(CELL_MARGIN) * CELL_MARGIN;
        start..end
    }

    /// Where the paragraph of a display line starts.
    fn text_origin(&self, display: &DisplayLine, scroll_x: f32) -> f32 {
        self.text_clip.x - scroll_x + display.first_cell as f32 * self.char_width
    }
}

impl State {
    fn clamp_scroll(&mut self, document: &Document, geometry: &Geometry) {
        let max_y = document.len_lines().saturating_sub(1) as f64 * geometry.line_height as f64;
        self.scroll_y = self.scroll_y.clamp(0.0, max_y);

        // Horizontally, as far as the longest visible line needs.
        let visible = geometry.visible_lines(self.scroll_y, document.len_lines());
        let widest = document
            .lines(visible.start, visible.len())
            .map(|line| cell_of(&line.text, usize::MAX, document.tab_width()))
            .max()
            .unwrap_or(0);
        let max_x = (widest as f32 * geometry.char_width + geometry.char_width
            - geometry.text_clip.width)
            .max(0.0);
        self.scroll_x = self.scroll_x.clamp(0.0, max_x);
    }

    fn geometry(&self, bounds: Rectangle, theme: &EditorTheme, document: &Document) -> Geometry {
        let mut cache = self.cache.borrow_mut();
        cache.prepare(theme);
        Geometry::new(bounds, theme, cache.char_width, document.len_lines())
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Editor<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.max())
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        if let Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) = event {
            state.modifiers = *modifiers;
        }
        let Some(document) = self.document else {
            return;
        };
        let bounds = layout.bounds();
        let geometry = state.geometry(bounds, self.theme, document);

        let (dx, dy) = match event {
            Event::Mouse(mouse::Event::WheelScrolled { delta }) if cursor.is_over(bounds) => {
                let (x, y) = match *delta {
                    mouse::ScrollDelta::Lines { x, y } => (
                        x as f64 * WHEEL_LINES * geometry.char_width as f64,
                        y as f64 * WHEEL_LINES * geometry.line_height as f64,
                    ),
                    mouse::ScrollDelta::Pixels { x, y } => (x as f64, y as f64),
                };
                // Shift turns the wheel sideways.
                if state.modifiers.shift() && x == 0.0 {
                    (-y, 0.0)
                } else {
                    (-x, -y)
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(named),
                ..
            }) => {
                let page = geometry.page_lines() as f64 * geometry.line_height as f64;
                match named {
                    keyboard::key::Named::PageDown => (0.0, page),
                    keyboard::key::Named::PageUp => (0.0, -page),
                    _ => return,
                }
            }
            _ => return,
        };
        let (old_x, old_y) = (state.scroll_x, state.scroll_y);
        state.scroll_x += dx as f32;
        state.scroll_y += dy;
        state.clamp_scroll(document, &geometry);
        if (state.scroll_x, state.scroll_y) != (old_x, old_y) {
            shell.request_redraw();
        }
        shell.capture_event();
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let theme = self.theme;
        let bounds = layout.bounds();
        renderer.fill_quad(
            Quad {
                bounds,
                ..Quad::default()
            },
            theme.background,
        );

        let Some(document) = self.document else {
            if let Some(notice) = self.notice {
                draw_notice(renderer, theme, bounds, notice);
            }
            return;
        };

        let geometry = state.geometry(bounds, theme, document);
        let visible = geometry.visible_lines(state.scroll_y, document.len_lines());
        let window = geometry.cell_window(state.scroll_x);
        let mut cache = state.cache.borrow_mut();
        cache.shape_visible(document, theme, visible.clone(), window);

        let (cursor_line, cursor_column) = document.cursor_line_col();
        let full_width = |top: f32| Rectangle {
            x: bounds.x,
            y: top,
            width: bounds.width,
            height: geometry.line_height,
        };
        if visible.contains(&cursor_line) {
            renderer.fill_quad(
                Quad {
                    bounds: full_width(geometry.line_top(cursor_line, state.scroll_y)),
                    ..Quad::default()
                },
                theme.current_line,
            );
        }

        for index in visible.clone() {
            let top = geometry.line_top(index, state.scroll_y);
            let number = &cache.numbers[&index];
            let color = if index == cursor_line {
                theme.foreground
            } else {
                theme.line_number
            };
            renderer.fill_paragraph(
                number,
                Point::new(geometry.gutter_right - number.min_bounds().width, top),
                color,
                bounds,
            );
            let shaped = &cache.lines[&index];
            let origin = geometry.text_origin(&shaped.display, state.scroll_x);
            renderer.fill_paragraph(
                &shaped.paragraph,
                Point::new(origin, top),
                theme.foreground,
                geometry.text_clip,
            );
        }

        // The cursor: a thin bar in the accent colour.
        if let Some(shaped) = cache.lines.get(&cursor_line)
            && let Some(byte) = shaped.display.byte_of(cursor_column)
        {
            let origin = geometry.text_origin(&shaped.display, state.scroll_x);
            let caret = Rectangle {
                x: origin + x_of_byte(&shaped.paragraph, byte) - theme.cursor_width / 2.0,
                y: geometry.line_top(cursor_line, state.scroll_y),
                width: theme.cursor_width,
                height: geometry.line_height,
            };
            if let Some(caret) = caret.intersection(&geometry.text_clip) {
                renderer.fill_quad(
                    Quad {
                        bounds: caret,
                        ..Quad::default()
                    },
                    theme.cursor,
                );
            }
        }

        if let Some(notice) = self.notice {
            draw_notice(renderer, theme, bounds, notice);
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        if self.document.is_some() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Text
        } else {
            mouse::Interaction::None
        }
    }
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
    renderer.fill_quad(
        Quad {
            bounds: area,
            ..Quad::default()
        },
        theme.current_line,
    );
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
}

impl<'a, Message: 'a> From<Editor<'a>> for Element<'a, Message, Theme, iced::Renderer> {
    fn from(editor: Editor<'a>) -> Self {
        Element::new(editor)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::time::{Duration, Instant};

    use iced::Font;
    use suni_core::Loaded;

    use super::*;

    fn percentile(times: &mut [Duration], p: f64) -> Duration {
        times.sort();
        times[((times.len() - 1) as f64 * p).round() as usize]
    }

    /// CPU work per frame while scrolling the 100 MB log: fetching, preparing
    /// and shaping the visible lines. Presenting the frame is not included.
    #[test]
    #[ignore = "needs `cargo xtask gen-testdata`; run with --release -- --ignored --nocapture"]
    fn scrolling_the_100_mb_log_prepares_frames_quickly() {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/generated/log-100mb.log");
        let Ok(Loaded::Text(document)) = Document::open(&path) else {
            panic!("{} missing: run cargo xtask gen-testdata", path.display());
        };
        let theme = EditorTheme::dark(Font::MONOSPACE);
        let bounds = Rectangle::new(Point::ORIGIN, Size::new(1200.0, 800.0));
        let state = State::default();
        let geometry = state.geometry(bounds, &theme, &document);
        let window = geometry.cell_window(0.0);
        let len = document.len_lines();
        let line_height = theme.line_height as f64;

        // Line by line, as with the mouse wheel: one new line per frame.
        let mut cache = state.cache.borrow_mut();
        let mut by_line = Vec::new();
        for step in 0..2000 {
            let visible = geometry.visible_lines(step as f64 * line_height, len);
            let start = Instant::now();
            cache.shape_visible(&document, &theme, visible, window.clone());
            by_line.push(start.elapsed());
        }

        // Jumps to unrelated places: every visible line is new.
        let mut jumps = Vec::new();
        for step in 0..200usize {
            let line = step.wrapping_mul(7919) % len;
            let visible = geometry.visible_lines(line as f64 * line_height, len);
            let start = Instant::now();
            cache.shape_visible(&document, &theme, visible, window.clone());
            jumps.push(start.elapsed());
        }

        let (line_median, line_p95) = (
            percentile(&mut by_line, 0.5),
            percentile(&mut by_line, 0.95),
        );
        let (jump_median, jump_p95) = (percentile(&mut jumps, 0.5), percentile(&mut jumps, 0.95));
        println!(
            "{len} lines; scrolling by one line: median {line_median:?}, p95 {line_p95:?}; \
             jumping: median {jump_median:?}, p95 {jump_p95:?}"
        );
        assert!(
            line_p95 < Duration::from_millis(4),
            "by line p95 {line_p95:?}"
        );
        assert!(
            jump_p95 < Duration::from_millis(16),
            "jumps p95 {jump_p95:?}"
        );
    }
}
