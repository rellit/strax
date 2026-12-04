//! Draws the logo mark of [`strax_app::logo`] in the colours of the theme
//! (docs/DESIGN.md, "Kopfzeile"): frame, streaks and cursor in the accent,
//! the page in the ribbon colour, the lines of text muted. Like the icons,
//! the shapes are kept until the colours or the size change.

use std::cell::Cell;

use iced::widget::canvas::{self, Cache, Frame, Geometry, LineCap, Stroke, gradient};
use iced::{Color, Element, Point, Rectangle, Renderer, Size, Theme, mouse};

use strax_app::logo;

use crate::icon::path_of;

/// The thinnest stroke in pixels; thinner lines blur away in the header.
const THINNEST: f32 = 1.2;

/// The colours the mark is drawn in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MarkColors {
    /// Frame, streaks and cursor.
    pub accent: Color,
    pub page: Color,
    pub lines: Color,
}

/// The mark `height` logical pixels high and as wide as its shape.
pub fn mark<'a, Message: 'a>(height: f32, colors: MarkColors) -> Element<'a, Message> {
    canvas::Canvas::new(Mark { colors })
        .width(height * logo::WIDTH / logo::HEIGHT)
        .height(height)
        .into()
}

struct Mark {
    colors: MarkColors,
}

/// The shapes of the last draw and what they were drawn for.
#[derive(Default)]
struct Drawn {
    cache: Cache,
    key: Cell<Option<(MarkColors, Size)>>,
}

impl<Message> canvas::Program<Message> for Mark {
    type State = Drawn;

    fn draw(
        &self,
        state: &Drawn,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let key = Some((self.colors, bounds.size()));
        if state.key.get() != key {
            state.cache.clear();
            state.key.set(key);
        }
        let geometry = state.cache.draw(renderer, bounds.size(), |frame| {
            self.paint(frame, bounds.size());
        });
        vec![geometry]
    }
}

impl Mark {
    fn paint(&self, frame: &mut Frame, size: Size) {
        let scale = size.height / logo::HEIGHT;
        let colors = self.colors;
        let stroke = |color: Color, width: f32| {
            Stroke::default()
                .with_color(color)
                .with_width((width * scale).max(THINNEST))
                .with_line_cap(LineCap::Round)
        };
        frame.fill(&path_of(logo::PAGE, scale), colors.page);
        frame.stroke(
            &path_of(logo::LINES, scale),
            stroke(colors.lines, logo::LINE_WIDTH),
        );
        frame.stroke(
            &path_of(logo::CURSOR, scale),
            stroke(colors.accent, logo::CURSOR_WIDTH),
        );
        frame.fill(&path_of(logo::FRAME, scale), colors.accent);
        for streak in logo::STREAKS {
            let (transparent, opaque) = streak.fade;
            let fade = gradient::Linear::new(
                Point::new(transparent * scale, 0.0),
                Point::new(opaque * scale, 0.0),
            )
            .add_stop(
                0.0,
                Color {
                    a: 0.0,
                    ..colors.accent
                },
            )
            .add_stop(1.0, colors.accent);
            frame.fill(&path_of(streak.path, scale), fade);
        }
    }
}
