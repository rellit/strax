//! A widget that shows the first of several choices that fits in the
//! width it gets, and the last one when none does: the ribbon tries its
//! groups with labels first and drops the labels of small buttons only
//! when the window is too narrow (docs/DESIGN.md, "Menüband").
//!
//! The choices are built during layout, as with iced's `responsive`, and
//! only as far as needed: in order until one fits, and while the width
//! stays the same only the one shown last time. The interface is built
//! anew after every key, so this keeps typing as cheap as with a single
//! choice.

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{self, Tree, Widget};
use iced::advanced::{Clipboard, Shell};
use iced::{Element, Event, Length, Rectangle, Size, Vector, mouse};

/// Builds the choice with the given place.
type Build<'a, Message, Theme, Renderer> =
    Box<dyn Fn(usize) -> Element<'a, Message, Theme, Renderer> + 'a>;

/// See the module documentation.
pub struct FirstFit<'a, Message, Theme = iced::Theme, Renderer = iced::Renderer> {
    count: usize,
    build: Build<'a, Message, Theme, Renderer>,
    /// The choices built so far, by place.
    choices: Vec<Option<Element<'a, Message, Theme, Renderer>>>,
}

impl<'a, Message, Theme, Renderer> FirstFit<'a, Message, Theme, Renderer> {
    /// `count` choices from the widest to the narrowest, made by `build`
    /// when they are needed; the last one may scroll or overflow, it is
    /// shown whatever its width.
    pub fn new(
        count: usize,
        build: impl Fn(usize) -> Element<'a, Message, Theme, Renderer> + 'a,
    ) -> Self {
        Self {
            count,
            build: Box::new(build),
            choices: Vec::new(),
        }
    }
}

/// What the last layout picked, and what it saw.
#[derive(Debug, Default, Clone, Copy)]
struct State {
    chosen: usize,
    /// The width the widget had and the width the picked choice wanted.
    seen: Option<(f32, f32)>,
}

impl<'a, Message, Theme, Renderer> FirstFit<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    /// The picked choice with its tree, if there is one.
    fn chosen<'b>(
        &'b self,
        tree: &'b Tree,
    ) -> Option<(&'b Element<'b, Message, Theme, Renderer>, &'b Tree)> {
        let chosen = tree.state.downcast_ref::<State>().chosen;
        let choice = self.choices.get(chosen)?.as_ref()?;
        Some((choice, tree.children.get(chosen)?))
    }

    /// The picked choice with its tree, to change them.
    fn chosen_mut<'b>(
        &'b mut self,
        tree: &'b mut Tree,
    ) -> Option<(&'b mut Element<'a, Message, Theme, Renderer>, &'b mut Tree)> {
        let chosen = tree.state.downcast_ref::<State>().chosen;
        let choice = self.choices.get_mut(chosen)?.as_mut()?;
        Some((choice, tree.children.get_mut(chosen)?))
    }

    /// Lays out the choice at `index` in `limits`, built and diffed first
    /// if this layout has not done so yet.
    fn lay_out(
        &mut self,
        tree: &mut Tree,
        index: usize,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        if self.choices.len() <= index {
            self.choices.resize_with(index + 1, || None);
        }
        let fresh = self.choices[index].is_none();
        let widget = self.choices[index]
            .get_or_insert_with(|| (self.build)(index))
            .as_widget_mut();
        // Trees of choices not built now stay for the next resize.
        while tree.children.len() <= index {
            tree.children.push(Tree::empty());
        }
        let child = &mut tree.children[index];
        if fresh {
            child.diff(&*widget);
        }
        widget.layout(child, renderer, limits)
    }

    /// The place of the choice to show in `available` pixels and its node
    /// in `unbounded` limits. Without a change since the last layout, that
    /// is the choice of then, and it is the only one built.
    fn pick(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        available: f32,
        unbounded: &layout::Limits,
    ) -> (usize, layout::Node) {
        let last = self.count - 1;
        let state = *tree.state.downcast_ref::<State>();
        // Content that changes the width of the choices (another language,
        // another character set) changes the width of the shown one too.
        if let Some((width, wanted)) = state.seen
            && width == available
            && state.chosen <= last
        {
            let node = self.lay_out(tree, state.chosen, renderer, unbounded);
            if node.size().width == wanted {
                return (state.chosen, node);
            }
        }
        for index in 0..last {
            let node = self.lay_out(tree, index, renderer, unbounded);
            if node.size().width <= available {
                return (index, node);
            }
        }
        (last, self.lay_out(tree, last, renderer, unbounded))
    }
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for FirstFit<'_, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    fn tag(&self) -> widget::tree::Tag {
        widget::tree::Tag::of::<State>()
    }

    fn state(&self) -> widget::tree::State {
        widget::tree::State::new(State::default())
    }

    fn diff(&self, _tree: &mut Tree) {
        // The choices exist only from layout on, which diffs them.
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        if self.count == 0 {
            return layout::Node::new(limits.resolve(Length::Fill, Length::Fill, Size::ZERO));
        }
        let available = limits.max().width;
        // The width a choice wants, measured as a horizontal scrollable
        // would: unbounded, with filling widths shrunk to their content.
        let unbounded = layout::Limits::with_compression(
            Size::new(0.0, limits.min().height),
            Size::new(f32::INFINITY, limits.max().height),
            Size::new(true, false),
        );
        let (index, mut node) = self.pick(tree, renderer, available, &unbounded);
        let wanted = node.size().width;
        if index == self.count - 1 {
            // The last choice gets the real width, so that it can scroll.
            node = self.lay_out(tree, index, renderer, limits);
        }
        *tree.state.downcast_mut::<State>() = State {
            chosen: index,
            seen: Some((available, wanted)),
        };
        let size = limits.resolve(Length::Fill, Length::Fill, node.size());
        layout::Node::with_children(size, vec![node])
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
        if let (Some((choice, child)), Some(layout)) =
            (self.chosen_mut(tree), layout.children().next())
        {
            choice.as_widget_mut().update(
                child, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        match (self.chosen(tree), layout.children().next()) {
            (Some((choice, child)), Some(layout)) => choice
                .as_widget()
                .mouse_interaction(child, layout, cursor, viewport, renderer),
            _ => mouse::Interaction::None,
        }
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
        if let (Some((choice, child)), Some(layout)) = (self.chosen(tree), layout.children().next())
        {
            choice
                .as_widget()
                .draw(child, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        if let (Some((choice, child)), Some(layout)) =
            (self.chosen_mut(tree), layout.children().next())
        {
            choice
                .as_widget_mut()
                .operate(child, layout, renderer, operation);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let (choice, child) = self.chosen_mut(tree)?;
        choice.as_widget_mut().overlay(
            child,
            layout.children().next()?,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message: 'a, Theme: 'a, Renderer> From<FirstFit<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer + 'a,
{
    fn from(first_fit: FirstFit<'a, Message, Theme, Renderer>) -> Self {
        Element::new(first_fit)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use iced::widget::Space;

    use super::*;

    /// A choice of `width` pixels; `()` is iced's renderer without output.
    fn choice(width: f32) -> Element<'static, (), (), ()> {
        Space::new().width(width).height(10).into()
    }

    /// Lays out choices of `widths` in `available` pixels as one frame
    /// does, on the tree of the frames before; gives the place of the
    /// choice shown and how many choices were built.
    fn frame(tree: &mut Tree, widths: &[f32], available: f32) -> (usize, usize) {
        let built = Cell::new(0);
        let mut first_fit = FirstFit::new(widths.len(), |index| {
            built.set(built.get() + 1);
            choice(widths[index])
        });
        let limits = layout::Limits::new(Size::ZERO, Size::new(available, 40.0));
        first_fit.layout(tree, &(), &limits);
        (tree.state.downcast_ref::<State>().chosen, built.get())
    }

    /// The tree of a widget before its first frame.
    fn new_tree() -> Tree {
        let first_fit = FirstFit::new(1, |_| choice(0.0));
        Tree::new(&first_fit as &dyn Widget<(), (), ()>)
    }

    #[test]
    fn the_widest_choice_that_fits_is_shown() {
        assert_eq!(frame(&mut new_tree(), &[500.0, 300.0, 200.0], 350.0).0, 1);
    }

    #[test]
    fn the_first_choice_is_shown_while_it_fits() {
        assert_eq!(frame(&mut new_tree(), &[500.0, 300.0], 500.0).0, 0);
    }

    #[test]
    fn the_last_choice_is_shown_when_none_fits() {
        assert_eq!(frame(&mut new_tree(), &[500.0, 300.0, 200.0], 100.0).0, 2);
    }

    #[test]
    fn choices_after_the_one_that_fits_are_not_built() {
        assert_eq!(frame(&mut new_tree(), &[100.0, 90.0, 80.0], 500.0), (0, 1));
    }

    #[test]
    fn the_same_width_builds_only_the_choice_shown_before() {
        let mut tree = new_tree();
        let widths = [500.0, 400.0, 300.0];
        assert_eq!(frame(&mut tree, &widths, 350.0), (2, 3));
        assert_eq!(frame(&mut tree, &widths, 350.0), (2, 1));
    }

    #[test]
    fn more_room_brings_back_a_wider_choice() {
        let mut tree = new_tree();
        let widths = [500.0, 300.0];
        frame(&mut tree, &widths, 350.0);
        assert_eq!(frame(&mut tree, &widths, 600.0).0, 0);
    }

    #[test]
    fn a_choice_that_changed_its_width_is_measured_again() {
        let mut tree = new_tree();
        frame(&mut tree, &[500.0, 300.0], 400.0);
        assert_eq!(frame(&mut tree, &[380.0, 250.0], 400.0).0, 0);
    }
}
