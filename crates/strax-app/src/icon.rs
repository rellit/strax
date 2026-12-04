//! Draws an icon of [`strax_app::icons`] as strokes with round ends, in
//! the colour of the text beside it (docs/DESIGN.md, "Icons"). The
//! tessellated strokes are kept until the icon, its colour or its size
//! changes, so hovering over the ribbon does not tessellate again.

use std::cell::Cell;

use iced::widget::canvas::{self, Cache, Frame, Geometry, LineCap, LineJoin, Path, Stroke};
use iced::{Color, Element, Point, Rectangle, Renderer, Size, Theme, mouse};

use strax_app::icons::{GRID, Icon, Segment, read_path};

/// Below this size an icon counts as small and gets the thicker stroke.
const LARGE_FROM: f32 = 24.0;

/// `icon` at `size` logical pixels in `color`.
pub fn icon<'a, Message: 'a>(icon: Icon, size: f32, color: Color) -> Element<'a, Message> {
    canvas::Canvas::new(Glyph { icon, color })
        .width(size)
        .height(size)
        .into()
}

struct Glyph {
    icon: Icon,
    color: Color,
}

/// The strokes of the last draw and what they were drawn for.
#[derive(Default)]
struct Drawn {
    cache: Cache,
    key: Cell<Option<(Icon, Color, Size)>>,
}

impl<Message> canvas::Program<Message> for Glyph {
    type State = Drawn;

    fn draw(
        &self,
        state: &Drawn,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let key = Some((self.icon, self.color, bounds.size()));
        if state.key.get() != key {
            state.cache.clear();
            state.key.set(key);
        }
        let geometry = state.cache.draw(renderer, bounds.size(), |frame| {
            self.stroke(frame, bounds.size());
        });
        vec![geometry]
    }
}

/// The path of SVG path `data`, every coordinate multiplied by `scale`.
pub fn path_of(data: &str, scale: f32) -> Path {
    let point = |x: f32, y: f32| Point::new(x * scale, y * scale);
    Path::new(|builder| {
        // The paths are tested to read (`icons::tests`, `logo::tests`); a
        // broken one would draw what was read up to the error.
        let _ = read_path(data, &mut |segment| match segment {
            Segment::MoveTo(x, y) => builder.move_to(point(x, y)),
            Segment::LineTo(x, y) => builder.line_to(point(x, y)),
            Segment::CubicTo(x1, y1, x2, y2, x, y) => {
                builder.bezier_curve_to(point(x1, y1), point(x2, y2), point(x, y));
            }
            Segment::QuadTo(x1, y1, x, y) => {
                builder.quadratic_curve_to(point(x1, y1), point(x, y));
            }
            Segment::Close => builder.close(),
        });
    })
}

impl Glyph {
    fn stroke(&self, frame: &mut Frame, size: Size) {
        let scale = size.width.min(size.height) / GRID;
        // DESIGN.md: 1.8 on the grid for small icons, 1.7 for large ones.
        let width = if size.width < LARGE_FROM { 1.8 } else { 1.7 } * scale;
        let path = path_of(self.icon.path(), scale);
        frame.stroke(
            &path,
            Stroke::default()
                .with_color(self.color)
                .with_width(width)
                .with_line_cap(LineCap::Round)
                .with_line_join(LineJoin::Round),
        );
    }
}
