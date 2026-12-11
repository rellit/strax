//! Own shortcuts from the `[keys]` table of settings.toml (GOAL.md, M31).

use std::collections::BTreeSet;

use strax_app::key_bindings::{ChordError, KeyBindings, KeyChord, command_names};
use strax_app::keymap::{Action, KeyPress, Modifiers, NamedKey};
use strax_app::ribbon::{RibbonTab, UiAction, menu_items};
use strax_core::{Command, KeyEntry, SETTINGS_TEMPLATE};

fn entry(keys: &str, command: &str, line: usize) -> KeyEntry {
    KeyEntry {
        keys: keys.into(),
        command: command.into(),
        line,
    }
}

fn bindings(entries: &[KeyEntry]) -> KeyBindings {
    let (bindings, problems) = KeyBindings::new(entries);
    assert!(problems.is_empty(), "{problems:?}");
    bindings
}

fn control(latin: char) -> KeyPress<'static> {
    KeyPress {
        latin: Some(latin),
        modifiers: Modifiers {
            control: true,
            ..Modifiers::default()
        },
        ..KeyPress::default()
    }
}

#[test]
fn modifiers_read_in_any_order_and_case() {
    assert_eq!(
        KeyChord::parse("shift+CTRL+p"),
        KeyChord::parse("Ctrl+Shift+P")
    );
}

#[test]
fn named_keys_read_by_their_names() {
    let chord = KeyChord::parse("Ctrl+PageDown").unwrap();
    assert_eq!(chord.label_for(false), "Ctrl+PageDown");
    assert_eq!(KeyChord::parse("F5").unwrap().label_for(false), "F5");
    assert_eq!(
        KeyChord::parse("alt+left").unwrap().label_for(false),
        "Alt+Left"
    );
}

#[test]
fn ctrl_plus_plus_is_the_plus_key() {
    assert_eq!(
        KeyChord::parse("Ctrl++").unwrap().label_for(false),
        "Ctrl++"
    );
}

#[test]
fn a_chord_shows_like_the_system_writes_shortcuts() {
    let chord = KeyChord::parse("Ctrl+Shift+Alt+P").unwrap();
    assert_eq!(chord.label_for(false), "Ctrl+Shift+Alt+P");
    assert_eq!(chord.label_for(true), "⌃⌥⇧P");
    assert_eq!(KeyChord::parse("Cmd+S").unwrap().label_for(true), "⌘S");
}

#[test]
fn keys_that_cannot_be_read_are_refused() {
    assert_eq!(KeyChord::parse("Ctrl+"), Err(ChordError::NoKey));
    assert_eq!(
        KeyChord::parse("Hyper+P"),
        Err(ChordError::Modifier("Hyper".into()))
    );
    assert_eq!(
        KeyChord::parse("Ctrl+Foo"),
        Err(ChordError::Key("Foo".into()))
    );
}

#[test]
fn a_letter_without_ctrl_alt_or_cmd_is_refused_because_it_types() {
    assert_eq!(KeyChord::parse("P"), Err(ChordError::TypesText));
    assert_eq!(KeyChord::parse("Shift+P"), Err(ChordError::TypesText));
    assert_eq!(KeyChord::parse("Space"), Err(ChordError::TypesText));
}

#[test]
fn an_own_shortcut_gives_its_command() {
    let bindings = bindings(&[entry("Ctrl+R", "print", 2)]);
    assert_eq!(
        bindings.action(&control('r')),
        Some(Some(Action::Ui(UiAction::Print)))
    );
    assert_eq!(bindings.action(&control('t')), None);
}

#[test]
fn keyboard_commands_can_be_bound_too() {
    let bindings = bindings(&[entry("Alt+B", "toggle_bookmark", 2)]);
    let press = KeyPress {
        latin: Some('b'),
        modifiers: Modifiers {
            alt: true,
            ..Modifiers::default()
        },
        ..KeyPress::default()
    };
    assert_eq!(
        bindings.action(&press),
        Some(Some(Action::Edit(Command::ToggleBookmark)))
    );
}

#[test]
fn a_function_key_matches_its_press() {
    let bindings = bindings(&[entry("F5", "insert_date_time", 2)]);
    let press = KeyPress {
        named: Some(NamedKey::F5),
        ..KeyPress::default()
    };
    assert_eq!(
        bindings.action(&press),
        Some(Some(Action::Ui(UiAction::InsertDateTime)))
    );
}

#[test]
fn none_switches_a_shortcut_off() {
    let bindings = bindings(&[entry("Ctrl+R", "none", 2)]);
    assert_eq!(bindings.action(&control('r')), Some(None));
}

#[test]
fn an_unknown_command_is_reported_with_its_line_and_a_suggestion() {
    let (bindings, problems) = KeyBindings::new(&[entry("Ctrl+R", "pritn", 7)]);
    assert_eq!(bindings.action(&control('r')), None);
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].line, 7);
    assert!(
        problems[0].message.contains("'print'"),
        "{}",
        problems[0].message
    );
}

#[test]
fn keys_that_cannot_be_read_are_reported_with_their_line() {
    let (_, problems) = KeyBindings::new(&[entry("Ctrl+Foo", "print", 4)]);
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].line, 4);
}

#[test]
fn the_same_keys_twice_keep_the_later_line_with_a_warning() {
    let (bindings, problems) = KeyBindings::new(&[
        entry("Ctrl+Shift+P", "print", 2),
        entry("Shift+Ctrl+P", "export_pdf", 3),
    ]);
    let mut press = control('p');
    press.modifiers.shift = true;
    assert_eq!(
        bindings.action(&press),
        Some(Some(Action::Ui(UiAction::ExportPdf)))
    );
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].line, 3);
}

#[test]
fn the_menu_shows_the_own_shortcut_of_a_command() {
    let bindings = bindings(&[entry("Ctrl+Alt+P", "print", 2)]);
    let label = bindings.label_for(UiAction::Print, None, false);
    assert_eq!(label.as_deref(), Some("Ctrl+Alt+P"));
}

#[test]
fn a_built_in_shortcut_taken_by_another_command_is_not_shown() {
    let save = menu_items()
        .find(|item| item.action == UiAction::Save)
        .and_then(|item| item.shortcut);
    let quick_open = menu_items()
        .find(|item| item.action == UiAction::QuickOpen)
        .and_then(|item| item.shortcut);
    let bindings = bindings(&[entry("Ctrl+S", "print", 2)]);
    assert_eq!(bindings.label_for(UiAction::Save, save, false), None);
    assert_eq!(
        bindings
            .label_for(UiAction::QuickOpen, quick_open, false)
            .as_deref(),
        Some("Ctrl+P")
    );
}

#[test]
fn every_button_and_menu_entry_has_a_command_name() {
    let named: BTreeSet<&str> = command_names().into_iter().collect();
    let actions = RibbonTab::ALL
        .iter()
        .flat_map(|tab| tab.items())
        .chain(menu_items())
        .map(|item| item.action);
    for action in actions {
        assert!(
            KeyBindings::name_of(action).is_some_and(|name| named.contains(name)),
            "{action:?} has no command name"
        );
    }
}

#[test]
fn every_built_in_shortcut_of_the_menus_can_be_read() {
    let shortcuts = RibbonTab::ALL
        .iter()
        .flat_map(|tab| tab.items())
        .chain(menu_items())
        .filter_map(|item| item.shortcut)
        .filter(|shortcut| shortcut.after.is_none());
    for shortcut in shortcuts {
        assert!(
            KeyChord::of_shortcut(&shortcut, false).is_some(),
            "{shortcut:?} cannot be read"
        );
    }
}

#[test]
fn the_settings_template_lists_exactly_the_commands() {
    let start = SETTINGS_TEMPLATE
        .find("# Commands:")
        .expect("the template lists the commands");
    let listed: BTreeSet<String> = SETTINGS_TEMPLATE[start + "# Commands:".len()..]
        .lines()
        .map(|line| line.trim_start_matches('#'))
        .collect::<Vec<_>>()
        .join(" ")
        .split(',')
        .map(|name| name.trim().trim_end_matches('.').to_string())
        .filter(|name| !name.is_empty())
        .collect();
    let known: BTreeSet<String> = command_names()
        .into_iter()
        .filter(|name| *name != "none")
        .map(String::from)
        .collect();
    assert_eq!(listed, known);
}
