//! The language of the interface (GOAL.md, M33): placeholders, locale
//! names, and the German catalog against the texts of the code. Only
//! `german_shows_german_texts_and_key_names` switches the language; the
//! other tests read the catalogs directly, so they run alongside it.

use std::collections::BTreeSet;
use std::path::Path;

use strax_app::locale::{
    GERMAN, GERMAN_KEYS, InterfaceLanguage, fill, language_of_locale, placeholders,
    set_interface_language, tr, translation, trf,
};
use strax_app::ribbon::{ALL_OCCURRENCES_EXPLANATIONS, RibbonTab, Shortcut, menu_items};

/// Every text the code hands to `tr` or `trf`, read from the sources.
fn translated_in_sources() -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut folders = vec![root];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).expect("the sources can be read") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                let text = std::fs::read_to_string(&path).expect("a source file");
                // A Windows checkout has CRLF line ends; rustc reads them as
                // LF, also in a line continuation of a string literal.
                found.extend(literals_in(&text.replace("\r\n", "\n")));
            }
        }
    }
    found
}

/// The string literals right after `tr(` and `trf(`.
fn literals_in(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    for call in ["tr(", "trf("] {
        let mut from = 0;
        while let Some(at) = source[from..].find(call) {
            let start = from + at;
            from = start + call.len();
            let before = source[..start].chars().next_back();
            if before.is_some_and(|char| char.is_alphanumeric() || char == '_' || char == '.') {
                continue;
            }
            let rest = source[from..].trim_start();
            if let Some(literal) = rest.strip_prefix('"') {
                found.push(unescape(literal));
            }
        }
    }
    found
}

/// The text of a string literal that starts at `literal` (after its
/// opening quote).
fn unescape(literal: &str) -> String {
    let mut text = String::new();
    let mut chars = literal.chars();
    while let Some(char) = chars.next() {
        match char {
            '"' => break,
            '\\' => match chars.next() {
                Some('n') => text.push('\n'),
                Some('t') => text.push('\t'),
                Some('\n') => {
                    // A line continuation skips the next line's indent.
                    let rest: String = chars.clone().collect();
                    let skipped = rest.len() - rest.trim_start().len();
                    for _ in 0..rest[..skipped].chars().count() {
                        chars.next();
                    }
                }
                Some(other) => text.push(other),
                None => break,
            },
            other => text.push(other),
        }
    }
    text
}

/// The texts of the ribbon and the menu, which are translated where they
/// are drawn.
fn texts_of_the_menus() -> BTreeSet<String> {
    let mut texts = BTreeSet::new();
    for tab in RibbonTab::ALL {
        texts.insert(tab.name().to_string());
        for group in tab.groups() {
            texts.insert(group.name.to_string());
        }
    }
    let items = RibbonTab::ALL
        .iter()
        .flat_map(|tab| tab.items())
        .chain(menu_items());
    for item in items {
        texts.insert(item.label.to_string());
        texts.insert(item.explanation.to_string());
    }
    // Both systems' texts, whichever this build shows.
    texts.extend(ALL_OCCURRENCES_EXPLANATIONS.map(String::from));
    texts
}

#[test]
fn values_fill_the_placeholders_in_order() {
    assert_eq!(fill("{} of {}", &[&3, &7]), "3 of 7");
}

#[test]
fn numbered_placeholders_may_change_the_order() {
    assert_eq!(fill("{1}: {0}", &[&"a", &"b"]), "b: a");
}

#[test]
fn a_placeholder_without_a_value_stays() {
    assert_eq!(fill("{} and {}", &[&1]), "1 and {}");
}

#[test]
fn placeholders_are_counted_by_place() {
    assert_eq!(placeholders("{} of {}"), [0, 1]);
    assert_eq!(placeholders("{1}: {0}"), [0, 1]);
}

#[test]
fn locale_names_give_their_language() {
    assert_eq!(
        language_of_locale("de_DE.UTF-8"),
        Some(InterfaceLanguage::German)
    );
    assert_eq!(language_of_locale("de-AT"), Some(InterfaceLanguage::German));
    assert_eq!(
        language_of_locale("en_GB"),
        Some(InterfaceLanguage::English)
    );
    assert_eq!(language_of_locale("fr_FR"), None);
    assert_eq!(language_of_locale("C"), None);
}

#[test]
fn the_german_catalog_is_sorted_without_duplicates() {
    for pair in GERMAN.windows(2) {
        assert!(
            pair[0].0 < pair[1].0,
            "{:?} before {:?}",
            pair[0].0,
            pair[1].0
        );
    }
}

#[test]
fn translations_keep_the_placeholders() {
    for (english, german) in GERMAN {
        assert_eq!(placeholders(english), placeholders(german), "{english:?}");
    }
}

#[test]
fn every_text_of_the_code_has_a_german_translation() {
    let missing: Vec<String> = translated_in_sources()
        .into_iter()
        .chain(texts_of_the_menus())
        .filter(|text| translation(GERMAN, text).is_none())
        .collect();
    assert!(
        missing.is_empty(),
        "{} missing:\n{}",
        missing.len(),
        missing.join("\n")
    );
}

#[test]
fn every_german_text_is_used() {
    let used: BTreeSet<String> = translated_in_sources()
        .into_iter()
        .chain(texts_of_the_menus())
        .collect();
    let unused: Vec<&str> = GERMAN
        .iter()
        .map(|(english, _)| *english)
        .filter(|english| !used.contains(*english))
        .collect();
    assert!(
        unused.is_empty(),
        "{} unused:\n{}",
        unused.len(),
        unused.join("\n")
    );
}

#[test]
fn the_key_names_are_sorted_without_duplicates() {
    for pair in GERMAN_KEYS.windows(2) {
        assert!(
            pair[0].0 < pair[1].0,
            "{:?} before {:?}",
            pair[0].0,
            pair[1].0
        );
    }
}

#[test]
fn german_shows_german_texts_and_key_names() {
    set_interface_language(InterfaceLanguage::German);
    assert_eq!(tr("Save"), "Speichern");
    assert_eq!(trf("Line {}, Column {}", &[&3, &7]), "Zeile 3, Spalte 7");
    let save_as = Shortcut {
        command: true,
        shift: true,
        alt: false,
        key: "S",
        after: None,
    };
    assert_eq!(save_as.label_for(false), "Strg+Umschalt+S");
    set_interface_language(InterfaceLanguage::English);
    assert_eq!(tr("Save"), "Save");
    assert_eq!(save_as.label_for(false), "Ctrl+Shift+S");
}
