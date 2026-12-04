//! A part of the window that can have the keyboard: the text, the file
//! tree, the card of find in files. A press of a mouse button in it is
//! reported (it takes the focus), without taking the press from what is
//! inside; keys reach the inside only while it has the focus. So the
//! editor still takes clicks while the file tree has the focus, and a
//! click there gives the keys back to the text. Keys that nobody takes
//! reach the application, which sends them to the part with the focus.
//!
//! An area with text fields (the search bar, the card of find in files)
//! can keep the application's shortcuts away from them: a text field takes
//! Ctrl+, as a comma. An area that is a group of fields (the search bar)
//! also moves between them with Tab and Shift+Tab in a circle, and keeps
//! keys its focused field has no use for (Ctrl+Z, Page Down) from editing
//! the text behind it.

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::operation::Focusable;
use iced::advanced::widget::{self, Id, Operation, Tree, Widget};
use iced::advanced::{Clipboard, Shell};
use iced::keyboard::key::Named;
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector, keyboard, mouse};

use strax_app::keymap::{self, FieldKey};

use crate::key_event;

/// See the module documentation.
pub struct FocusArea<'a, Message> {
    content: Element<'a, Message>,
    keys: bool,
    shortcuts: bool,
    field_group: bool,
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
            field_group: false,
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
    /// [`FieldKey::Application`]) reach the inside. Kept out, they go on to
    /// the widgets below and to the application.
    pub fn shortcuts(mut self, shortcuts: bool) -> Self {
        self.shortcuts = shortcuts;
        self
    }

    /// Whether the inside is a group of text fields. While one of them has
    /// the focus, Tab and Shift+Tab move to the next or previous one in a
    /// circle, and keys for it that it did not take ([`FieldKey::Field`],
    /// such as Ctrl+Z) go no further.
    pub fn field_group(mut self, field_group: bool) -> Self {
        self.field_group = field_group;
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
                self.keys && keymap::field_key(&press) != FieldKey::Application
            }
            Event::Keyboard(_) | Event::InputMethod(_) => self.keys,
            _ => true,
        }
    }
}

impl<Message> FocusArea<'_, Message> {
    /// A key that the inside did not take, in a group of fields: Tab moves
    /// the focus, keys for the focused field stop here.
    fn field_group_key(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
    ) {
        let Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            physical_key,
            modifiers,
            text,
            ..
        }) = event
        else {
            return;
        };
        let content = self.content.as_widget_mut();
        let mut fields = FindFocus::default();
        content.operate(tree, layout, renderer, &mut fields);
        let Some(focused) = fields.focused else {
            return;
        };
        let plain = !modifiers.control() && !modifiers.alt() && !modifiers.logo();
        if plain && *key == keyboard::Key::Named(Named::Tab) {
            let target = next_field(focused, fields.count, modifiers.shift());
            content.operate(tree, layout, renderer, &mut FocusField { target, index: 0 });
            shell.request_redraw();
            shell.capture_event();
            return;
        }
        let press = key_event::key_press(key, *physical_key, *modifiers, text.as_deref());
        if keymap::field_key(&press) == FieldKey::Field {
            shell.capture_event();
        }
    }
}

/// The field after `focused` of `count` fields, or before it when
/// `backward`, in a circle.
fn next_field(focused: usize, count: usize, backward: bool) -> usize {
    if backward {
        (focused + count - 1) % count
    } else {
        (focused + 1) % count
    }
}

/// Counts the focusable widgets and finds the focused one.
#[derive(Default)]
struct FindFocus {
    count: usize,
    focused: Option<usize>,
}

impl Operation for FindFocus {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if state.is_focused() {
            self.focused = Some(self.count);
        }
        self.count += 1;
    }
}

/// Focuses the focusable widget at `target` and unfocuses the others.
struct FocusField {
    target: usize,
    index: usize,
}

impl Operation for FocusField {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if self.index == self.target {
            state.focus();
        } else {
            state.unfocus();
        }
        self.index += 1;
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
        if self.field_group && !shell.is_event_captured() {
            self.field_group_key(&mut tree.children[0], event, layout, renderer, shell);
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

#[cfg(test)]
mod tests {
    use super::next_field;

    #[test]
    fn tab_goes_from_the_last_field_back_to_the_first() {
        assert_eq!(next_field(0, 2, false), 1);
        assert_eq!(next_field(1, 2, false), 0);
    }

    #[test]
    fn shift_tab_goes_from_the_first_field_to_the_last() {
        assert_eq!(next_field(0, 2, true), 1);
        assert_eq!(next_field(1, 3, true), 0);
    }

    #[test]
    fn tab_keeps_the_focus_in_a_single_field() {
        assert_eq!(next_field(0, 1, false), 0);
        assert_eq!(next_field(0, 1, true), 0);
    }
}
