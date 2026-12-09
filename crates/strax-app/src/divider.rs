//! The line above a panel at the bottom of the text (the terminal):
//! dragging it up or down reports the panel's new height, at most most of
//! the window. It is a band of a few pixels the mouse can grab, with a
//! 1-pixel line in the middle.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad};
use iced::advanced::widget::{Tree, Widget, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell};
use iced::{Color, Element, Event, Length, Rectangle, Size, Theme, mouse};

/// The height of the band.
pub const HEIGHT: f32 = 5.0;
const LINE: f32 = 1.0;

/// See the module documentation.
pub struct Divider {
    height: f32,
    color: Color,
}

impl Divider {
    /// Share of the window the panel may take at most.
    const MAX_SHARE: f32 = 0.8;

    /// A divider above a panel of `height`, drawn as a line in `color`.
    pub fn new(height: f32, color: Color) -> Self {
        Self { height, color }
    }
}

/// Where a drag of the divider started: the mouse's height and the panel's.
#[derive(Debug, Default)]
struct Drag(Option<(f32, f32)>);

impl Widget<f32, Theme, iced::Renderer> for Divider {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Drag>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Drag::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(HEIGHT))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.resolve(Length::Fill, HEIGHT, Size::ZERO))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, f32>,
        viewport: &Rectangle,
    ) {
        let drag = tree.state.downcast_mut::<Drag>();
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(point) = cursor.position_over(layout.bounds()) {
                    drag.0 = Some((point.y, self.height));
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                if let Some((start, height)) = drag.0 {
                    let wanted = height + start - position.y;
                    let most = viewport.height * Self::MAX_SHARE;
                    shell.publish(wanted.min(most));
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => drag.0 = None,
            _ => {}
        }
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let line = Rectangle {
            y: bounds.y + (bounds.height - LINE) / 2.0,
            height: LINE,
            ..bounds
        };
        renderer.fill_quad(
            Quad {
                bounds: line,
                ..Quad::default()
            },
            self.color,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let dragging = tree.state.downcast_ref::<Drag>().0.is_some();
        if dragging || cursor.is_over(layout.bounds()) {
            mouse::Interaction::ResizingVertically
        } else {
            mouse::Interaction::None
        }
    }
}

impl<'a> From<Divider> for Element<'a, f32, Theme, iced::Renderer> {
    fn from(divider: Divider) -> Self {
        Element::new(divider)
    }
}
