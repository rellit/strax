//! iced key events in the toolkit-independent form of
//! [`strax_app::keymap`], for every widget that turns keys into actions.

use iced::Event;
use iced::keyboard::{self, key::Named};

use strax_app::keymap::{self, Action, KeyPress, NamedKey};

/// The action of a key press event, if it has one.
pub fn action(event: &Event, page_lines: usize) -> Option<Action> {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        physical_key,
        modifiers,
        text,
        ..
    }) = event
    else {
        return None;
    };
    let press = key_press(key, *physical_key, *modifiers, text.as_deref());
    keymap::action(&press, page_lines)
}

/// Translates an iced key event into the toolkit-independent form.
pub fn key_press<'a>(
    key: &keyboard::Key,
    physical_key: keyboard::key::Physical,
    modifiers: keyboard::Modifiers,
    text: Option<&'a str>,
) -> KeyPress<'a> {
    let named = match key {
        keyboard::Key::Named(named) => match named {
            Named::Enter => Some(NamedKey::Enter),
            Named::Tab => Some(NamedKey::Tab),
            Named::Backspace => Some(NamedKey::Backspace),
            Named::Delete => Some(NamedKey::Delete),
            Named::ArrowLeft => Some(NamedKey::ArrowLeft),
            Named::ArrowRight => Some(NamedKey::ArrowRight),
            Named::ArrowUp => Some(NamedKey::ArrowUp),
            Named::ArrowDown => Some(NamedKey::ArrowDown),
            Named::Home => Some(NamedKey::Home),
            Named::End => Some(NamedKey::End),
            Named::PageUp => Some(NamedKey::PageUp),
            Named::PageDown => Some(NamedKey::PageDown),
            Named::Escape => Some(NamedKey::Escape),
            Named::Space => Some(NamedKey::Space),
            Named::F2 => Some(NamedKey::F2),
            Named::F3 => Some(NamedKey::F3),
            Named::F7 => Some(NamedKey::F7),
            _ => None,
        },
        _ => None,
    };
    KeyPress {
        named,
        latin: key.to_latin(physical_key),
        modifiers: keymap::Modifiers {
            shift: modifiers.shift(),
            control: modifiers.control(),
            alt: modifiers.alt(),
            logo: modifiers.logo(),
        },
        text,
    }
}
