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
        keyboard::Key::Named(named) => named_key(*named),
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

/// The key as the keymap names it, for keys that type nothing.
pub fn named_key(named: Named) -> Option<NamedKey> {
    Some(match named {
        Named::Enter => NamedKey::Enter,
        Named::Tab => NamedKey::Tab,
        Named::Backspace => NamedKey::Backspace,
        Named::Delete => NamedKey::Delete,
        Named::ArrowLeft => NamedKey::ArrowLeft,
        Named::ArrowRight => NamedKey::ArrowRight,
        Named::ArrowUp => NamedKey::ArrowUp,
        Named::ArrowDown => NamedKey::ArrowDown,
        Named::Home => NamedKey::Home,
        Named::End => NamedKey::End,
        Named::PageUp => NamedKey::PageUp,
        Named::PageDown => NamedKey::PageDown,
        Named::Escape => NamedKey::Escape,
        Named::Space => NamedKey::Space,
        Named::F2 => NamedKey::F2,
        Named::F3 => NamedKey::F3,
        Named::F7 => NamedKey::F7,
        Named::Insert => NamedKey::Insert,
        Named::F1 => NamedKey::F1,
        Named::F4 => NamedKey::F4,
        Named::F5 => NamedKey::F5,
        Named::F6 => NamedKey::F6,
        Named::F8 => NamedKey::F8,
        Named::F9 => NamedKey::F9,
        Named::F10 => NamedKey::F10,
        Named::F11 => NamedKey::F11,
        Named::F12 => NamedKey::F12,
        _ => return None,
    })
}
