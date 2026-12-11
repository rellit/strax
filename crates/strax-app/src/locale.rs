//! The language of the interface (GOAL.md, M33; docs/DESIGN.md,
//! "Sprache der Oberfläche"). The English text is written in the code and
//! is the key of its translations, as with gettext: [`tr`] gives a fixed
//! text in the language of the interface, [`trf`] a text with values.
//! A missing translation shows the English text.
//!
//! The catalogs are sorted lists compiled into the program and searched
//! by halving; nothing is read from disk. The tests check that every text
//! the code translates has an entry with the same placeholders.

mod german;

use std::fmt::Display;
use std::sync::atomic::{AtomicU8, Ordering};

use strax_core::InterfaceLanguageChoice;

pub use german::{GERMAN, GERMAN_KEYS};

/// A language the interface can be shown in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterfaceLanguage {
    English,
    German,
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

/// Shows the interface in `language` from now on.
pub fn set_interface_language(language: InterfaceLanguage) {
    let value = match language {
        InterfaceLanguage::English => 0,
        InterfaceLanguage::German => 1,
    };
    CURRENT.store(value, Ordering::Relaxed);
}

/// The language the interface is shown in.
pub fn interface_language() -> InterfaceLanguage {
    match CURRENT.load(Ordering::Relaxed) {
        1 => InterfaceLanguage::German,
        _ => InterfaceLanguage::English,
    }
}

/// The language the setting asks for: the system's for
/// [`InterfaceLanguageChoice::System`].
pub fn resolve(choice: InterfaceLanguageChoice) -> InterfaceLanguage {
    match choice {
        InterfaceLanguageChoice::System => system_language(),
        InterfaceLanguageChoice::English => InterfaceLanguage::English,
        InterfaceLanguageChoice::German => InterfaceLanguage::German,
    }
}

/// `text` in the language of the interface; `text` itself in English or
/// without a translation.
pub fn tr(text: &str) -> &str {
    match interface_language() {
        InterfaceLanguage::English => text,
        InterfaceLanguage::German => translation(GERMAN, text).unwrap_or(text),
    }
}

/// The name of a key or modifier as shortcuts show it, such as `Strg`
/// for `Ctrl` in German; letters, digits and `F1` … stay as they are.
/// Key names have a catalog of their own because some are words of the
/// interface too ("Left" is a place of the tabs and an arrow key).
pub fn key_label(name: &str) -> &str {
    match interface_language() {
        InterfaceLanguage::English => name,
        InterfaceLanguage::German => translation(GERMAN_KEYS, name).unwrap_or(name),
    }
}

/// `template` in the language of the interface with `values` in its
/// placeholders: `{}` takes the next value, `{0}`, `{1}` … a value by its
/// place, so a translation may put them in another order.
pub fn trf(template: &str, values: &[&dyn Display]) -> String {
    fill(tr(template), values)
}

/// The translation of `text` in `catalog`.
pub fn translation(
    catalog: &'static [(&'static str, &'static str)],
    text: &str,
) -> Option<&'static str> {
    catalog
        .binary_search_by(|(english, _)| (*english).cmp(text))
        .ok()
        .map(|index| catalog[index].1)
}

/// `template` with `values` in its placeholders; see [`trf`]. A
/// placeholder without a value stays as it is.
pub fn fill(template: &str, values: &[&dyn Display]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut next = 0;
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            out.push_str(&rest[open..]);
            return out;
        };
        let inside = &after[..close];
        let index = if inside.is_empty() {
            next += 1;
            Some(next - 1)
        } else {
            inside.parse::<usize>().ok()
        };
        match index.and_then(|index| values.get(index)) {
            Some(value) => out.push_str(&value.to_string()),
            None => out.push_str(&rest[open..open + close + 2]),
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

/// The placeholders of `template` in order, `{}` counted by place, for
/// comparing a translation with its English text.
pub fn placeholders(template: &str) -> Vec<usize> {
    let mut found = Vec::new();
    let mut next = 0;
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            break;
        };
        let inside = &after[..close];
        if inside.is_empty() {
            found.push(next);
            next += 1;
        } else if let Ok(index) = inside.parse() {
            found.push(index);
        }
        rest = &after[close + 1..];
    }
    found.sort_unstable();
    found
}

/// The language of a locale name such as `de_DE.UTF-8`, `de-AT` or `C`;
/// `None` for languages without a translation.
pub fn language_of_locale(name: &str) -> Option<InterfaceLanguage> {
    let language = name
        .split(['_', '-', '.', '@'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    match language.as_str() {
        "de" => Some(InterfaceLanguage::German),
        "en" => Some(InterfaceLanguage::English),
        _ => None,
    }
}

/// The language the system shows its own windows in, English where Strax
/// has no translation.
pub fn system_language() -> InterfaceLanguage {
    system_locale()
        .as_deref()
        .and_then(language_of_locale)
        .unwrap_or(InterfaceLanguage::English)
}

/// The first language of `LANGUAGE`, else the locale of messages, as
/// gettext reads them.
#[cfg(all(unix, not(target_os = "macos")))]
fn system_locale() -> Option<String> {
    let variable = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
    let messages = variable("LC_ALL")
        .or_else(|| variable("LC_MESSAGES"))
        .or_else(|| variable("LANG"));
    // gettext ignores LANGUAGE when the locale is "C".
    if messages.as_deref() != Some("C")
        && let Some(first) = variable("LANGUAGE").and_then(|list| {
            list.split(':')
                .find(|item| !item.is_empty())
                .map(String::from)
        })
    {
        return Some(first);
    }
    messages
}

/// The first preferred language of the user (`de-DE`).
#[cfg(target_os = "macos")]
fn system_locale() -> Option<String> {
    use objc2_foundation::NSLocale;

    let languages = NSLocale::preferredLanguages();
    languages.firstObject().map(|language| language.to_string())
}

/// The language of the user interface of Windows.
#[cfg(windows)]
fn system_locale() -> Option<String> {
    use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;

    // SAFETY: GetUserDefaultUILanguage takes no arguments and only returns
    // a number; it cannot fail.
    let id = unsafe { GetUserDefaultUILanguage() };
    // The primary language is in the lower ten bits: 0x07 German, 0x09
    // English.
    match id & 0x3ff {
        0x07 => Some("de".into()),
        0x09 => Some("en".into()),
        _ => None,
    }
}
