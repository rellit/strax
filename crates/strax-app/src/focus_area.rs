//! A part of the window that can have the keyboard: the text, the file
//! tree, the card of find in files. A press of a mouse button in it is
//! reported (it takes the focus), without taking the press from what is
//! inside; keys reach the inside only while it has the focus. So the
//! editor still takes clicks while the file tree has the focus, and a
//! click there gives the keys back to the text. Keys that nobody takes
//! reach the application, which sends them to the part with the focus.
//!
//! An area with text fields (the search bar) can keep the application's
//! shortcuts away from them: a text field takes Ctrl+, as a comma.

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{self, Tree, Widget};
use iced::advanced::{Clipboard, Shell};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector, keyboard, mouse};

use strax_app::keymap;

use crate::key_event;

/// See the module documentation.
pub struct FocusArea<'a, Message> {
    content: Element<'a, Message>,
    keys: bool,
    shortcuts: bool,
    on_press: Option<Message>,
}

impl<'a, Message: Clone + 'a> FocusArea<'a, Message> {
    /// `content`, which gets every key until [`FocusArea::keys`] says
    /// otherwise.
    pub fn new(content: impl Into<Element<'a, Message>>) -> Self {
        Self {
            content: content.into(),
            keys: true,
            shortcuts: true,
            on_press: None,
        }
    }

    /// Whether the inside gets keys. Changes of the modifier keys always
    /// reach it (Alt+click, Ctrl+wheel).
    pub fn keys(mut self, keys: bool) -> Self {
        self.keys = keys;
        self
    }

    /// Whether the application's shortcuts (Ctrl+, or Ctrl+P, see
    /// [`keymap::passes_text_field`]) reach the inside. Kept out, they go
    /// on to the widgets below and to the application.
    pub fn shortcuts(mut self, shortcuts: bool) -> Self {
        self.shortcuts = shortcuts;
        self
    }

    /// The message for a mouse press inside, if any.
    pub fn on_press(mut self, message: Option<Message>) -> Self {
        self.on_press = message;
        self
    }

    fn passes(&self, event: &Event) -> bool {
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(_)) => true,
            Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                physical_key,
                modifiers,
                text,
                ..
            }) if !self.shortcuts => {
                let press = key_event::key_press(key, *physical_key, *modifiers, text.as_deref());
                self.keys && !keymap::passes_text_field(&press)
            }
            Event::Keyboard(_) | Event::InputMethod(_) => self.keys,
            _ => true,
        }
    }
}

impl<Message: Clone> Widget<Message, Theme, Renderer> for FocusArea<'_, Message> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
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
        if let (Some(message), Event::Mouse(mouse::Event::ButtonPressed(_))) =
            (&self.on_press, event)
            && cursor.is_over(layout.bounds())
        {
            shell.publish(message.clone());
        }
        if !self.passes(event) {
            return;
        }
        self.content.as_widget_mut().update(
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
        self.content.as_widget().mouse_interaction(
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
        self.content.as_widget().draw(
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
        self.content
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
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message: Clone + 'a> From<FocusArea<'a, Message>> for Element<'a, Message> {
    fn from(area: FocusArea<'a, Message>) -> Self {
        Element::new(area)
    }
}
