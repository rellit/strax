//! A widget with a popup next to it: the File menu, the pickers of the
//! ribbon and the status bar, context menus, and the ribbon that opens
//! over the text while it is collapsed.
//!
//! The popup is an overlay, so it is drawn above everything and does not
//! move the widgets around it. A click outside the popup closes it
//! (`on_dismiss`) and goes nowhere else, as in system menus.

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{self, Tree, Widget};
use iced::advanced::{Clipboard, Shell};
use iced::{Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector, mouse};

/// Where the popup opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placement {
    /// Below the widget, left edges aligned.
    Below,
    /// Below the widget, right edges aligned.
    BelowEnd,
    /// Above the widget, right edges aligned (status bar).
    AboveEnd,
    /// Right of the widget, top edges aligned (submenus).
    Right,
    /// Where the widget was last clicked with the right button.
    AtRightClick,
}

/// Space between the popup and the edges of the window.
const MARGIN: f32 = 4.0;

/// See the module documentation.
pub struct Popover<'a, Message> {
    base: Element<'a, Message>,
    popup: Option<Element<'a, Message>>,
    placement: Placement,
    gap: f32,
    on_dismiss: Option<Message>,
}

impl<'a, Message: Clone + 'a> Popover<'a, Message> {
    /// `base` without a popup until [`Popover::popup`] gives one.
    pub fn new(base: impl Into<Element<'a, Message>>) -> Self {
        Self {
            base: base.into(),
            popup: None,
            placement: Placement::Below,
            gap: 4.0,
            on_dismiss: None,
        }
    }

    /// The popup to show, or `None` while it is closed.
    pub fn popup(mut self, popup: Option<Element<'a, Message>>) -> Self {
        self.popup = popup;
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Space between the widget and the popup.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Sent when the user clicks outside the open popup.
    pub fn on_dismiss(mut self, message: Message) -> Self {
        self.on_dismiss = Some(message);
        self
    }
}

/// Where the right button was last pressed, for [`Placement::AtRightClick`].
#[derive(Debug, Default)]
struct State {
    right_click: Option<Point>,
}

impl<Message: Clone> Widget<Message, Theme, Renderer> for Popover<'_, Message> {
    fn tag(&self) -> widget::tree::Tag {
        widget::tree::Tag::of::<State>()
    }

    fn state(&self) -> widget::tree::State {
        widget::tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        let mut children = vec![Tree::new(&self.base)];
        children.extend(self.popup.as_ref().map(Tree::new));
        children
    }

    fn diff(&self, tree: &mut Tree) {
        match &self.popup {
            Some(popup) => tree.diff_children(&[&self.base, popup]),
            None => tree.diff_children(&[&self.base]),
        }
    }

    fn size(&self) -> Size<Length> {
        self.base.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.base.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.base
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) = event
            && let Some(position) = cursor.position_over(layout.bounds())
        {
            tree.state.downcast_mut::<State>().right_click = Some(position);
        }
        self.base.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.base.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.base.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        self.base
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let right_click = tree.state.downcast_ref::<State>().right_click;
        let mut children = tree.children.iter_mut();
        let base_tree = children.next()?;
        let Some(popup) = self.popup.as_mut() else {
            return self.base.as_widget_mut().overlay(
                base_tree,
                layout,
                renderer,
                viewport,
                translation,
            );
        };
        let anchor = layout.bounds() + translation;
        let anchor = match (self.placement, right_click) {
            (Placement::AtRightClick, Some(point)) => {
                Rectangle::new(point + translation, Size::ZERO)
            }
            _ => anchor,
        };
        Some(overlay::Element::new(Box::new(Popup {
            content: popup,
            tree: children.next()?,
            anchor,
            placement: self.placement,
            gap: self.gap,
            on_dismiss: self.on_dismiss.clone(),
        })))
    }
}

impl<'a, Message: Clone + 'a> From<Popover<'a, Message>> for Element<'a, Message> {
    fn from(popover: Popover<'a, Message>) -> Self {
        Element::new(popover)
    }
}

struct Popup<'a, 'b, Message> {
    content: &'b mut Element<'a, Message>,
    tree: &'b mut Tree,
    anchor: Rectangle,
    placement: Placement,
    gap: f32,
    on_dismiss: Option<Message>,
}

impl<Message> Popup<'_, '_, Message> {
    /// The top left corner of a popup of `size` in a window of `window`:
    /// at its placement, flipped or pushed back when it would leave the
    /// window.
    fn position(&self, size: Size, window: Size) -> Point {
        let anchor = self.anchor;
        let gap = self.gap;
        let below = anchor.y + anchor.height + gap;
        let above = anchor.y - gap - size.height;
        let (x, y) = match self.placement {
            Placement::Below => (anchor.x, below),
            Placement::BelowEnd => (anchor.x + anchor.width - size.width, below),
            Placement::AboveEnd => (anchor.x + anchor.width - size.width, above),
            Placement::Right => (anchor.x + anchor.width + gap, anchor.y),
            Placement::AtRightClick => (anchor.x, anchor.y),
        };
        let y = match self.placement {
            Placement::Below | Placement::BelowEnd if y + size.height > window.height => {
                above.max(MARGIN)
            }
            Placement::AboveEnd if y < MARGIN => below,
            _ => y,
        };
        let x = if self.placement == Placement::Right && x + size.width > window.width {
            anchor.x - gap - size.width
        } else {
            x
        };
        Point::new(
            x.min(window.width - size.width - MARGIN).max(MARGIN),
            y.min(window.height - size.height - MARGIN).max(MARGIN),
        )
    }
}

impl<Message: Clone> overlay::Overlay<Message, Theme, Renderer> for Popup<'_, '_, Message> {
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        let limits = layout::Limits::new(
            Size::ZERO,
            Size::new(
                (bounds.width - 2.0 * MARGIN).max(0.0),
                (bounds.height - 2.0 * MARGIN).max(0.0),
            ),
        );
        let node = self
            .content
            .as_widget_mut()
            .layout(self.tree, renderer, &limits);
        let position = self.position(node.size(), bounds);
        node.move_to(position)
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.content.as_widget().draw(
            self.tree,
            renderer,
            theme,
            style,
            layout,
            cursor,
            &layout.bounds(),
        );
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(self.tree, layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let bounds = layout.bounds();
        self.content.as_widget_mut().update(
            self.tree, event, layout, cursor, renderer, clipboard, shell, &bounds,
        );
        // A press outside closes the popup. Over a submenu the cursor is
        // unavailable here; that press belongs to the submenu.
        if let Event::Mouse(mouse::Event::ButtonPressed(_)) = event
            && let Some(position) = cursor.position()
            && !bounds.contains(position)
        {
            if let Some(message) = &self.on_dismiss {
                shell.publish(message.clone());
            }
            shell.capture_event();
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let interaction = self.content.as_widget().mouse_interaction(
            self.tree,
            layout,
            cursor,
            &layout.bounds(),
            renderer,
        );
        // Anything but `None` tells iced that the cursor is over the popup,
        // so the widgets below do not react to it.
        if interaction == mouse::Interaction::None && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Idle
        } else {
            interaction
        }
    }

    fn overlay<'c>(
        &'c mut self,
        layout: Layout<'c>,
        renderer: &Renderer,
    ) -> Option<overlay::Element<'c, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            self.tree,
            layout,
            renderer,
            &layout.bounds(),
            Vector::ZERO,
        )
    }
}
