//! Key sequences as the window delivers them, turned into commands for the
//! core, checked against the resulting document (docs/spike/GOAL-SPIKE.md, Z4). No window needed.

use strax_app::keymap::{
    Action, FieldKey, KeyPress, NamedKey, action, chord_action, chord_prefix, compare_action,
    field_key, terminal_action,
};
use strax_core::{Command, Document, Loaded};

const PAGE: usize = 20;

fn doc(text: &str) -> Document {
    match Document::from_bytes(text.as_bytes()) {
        Loaded::Text(document) => document,
        Loaded::Binary { .. } => panic!("binary"),
    }
}

fn text(text: &str) -> KeyPress<'_> {
    KeyPress {
        text: Some(text),
        latin: text.chars().next().filter(char::is_ascii),
        ..KeyPress::default()
    }
}

fn named(key: NamedKey) -> KeyPress<'static> {
    KeyPress {
        named: Some(key),
        ..KeyPress::default()
    }
}

fn shift(mut press: KeyPress<'_>) -> KeyPress<'_> {
    press.modifiers.shift = true;
    press
}

/// Ctrl on Windows and Linux, Cmd on macOS.
fn command(mut press: KeyPress<'_>) -> KeyPress<'_> {
    if cfg!(target_os = "macos") {
        press.modifiers.logo = true;
    } else {
        press.modifiers.control = true;
    }
    press
}

/// Ctrl+<letter> as the systems report it: the text is a control character.
fn shortcut(letter: char) -> KeyPress<'static> {
    command(KeyPress {
        latin: Some(letter),
        text: Some("\u{13}"),
        ..KeyPress::default()
    })
}

/// Applies the keys and returns the actions that were not edits.
fn press(document: &mut Document, keys: &[KeyPress<'_>]) -> Vec<Action> {
    let mut other = Vec::new();
    for key in keys {
        match action(key, PAGE) {
            Some(Action::Edit(command)) => {
                document.apply(command);
            }
            Some(action) => other.push(action),
            None => {}
        }
    }
    other
}

fn type_str<'a>(s: &'a str) -> Vec<KeyPress<'a>> {
    s.char_indices()
        .map(|(i, c)| text(&s[i..i + c.len_utf8()]))
        .collect()
}

#[test]
fn typing_umlauts_emoji_and_enter() {
    let mut document = doc("");
    let mut keys = type_str("Grüße");
    keys.push(named(NamedKey::Enter));
    // An emoji with skin tone arrives as one text of two characters.
    keys.push(text("👍🏽"));
    press(&mut document, &keys);
    let eol = strax_core::LineEnding::native().as_str();
    assert_eq!(document.contents(), format!("Grüße{eol}👍🏽"));
    assert!(document.is_dirty());
}

#[test]
fn backspace_delete_and_tab() {
    let mut document = doc("abc");
    press(
        &mut document,
        &[
            named(NamedKey::End),
            named(NamedKey::Backspace),
            named(NamedKey::Home),
            named(NamedKey::Delete),
            named(NamedKey::Tab),
        ],
    );
    // Tab indents with the default indentation: four spaces.
    assert_eq!(document.contents(), "    b");
}

#[test]
fn arrows_home_end_and_document_edges() {
    let mut document = doc("one\ntwo\nthree");
    press(
        &mut document,
        &[
            named(NamedKey::ArrowDown),
            named(NamedKey::ArrowRight),
            text("X"),
        ],
    );
    assert_eq!(document.contents(), "one\ntXwo\nthree");
    press(&mut document, &[command(named(NamedKey::End)), text("!")]);
    assert_eq!(document.contents(), "one\ntXwo\nthree!");
    press(&mut document, &[command(named(NamedKey::Home)), text("^")]);
    assert_eq!(document.contents(), "^one\ntXwo\nthree!");
    press(
        &mut document,
        &[
            named(NamedKey::ArrowUp),
            named(NamedKey::End),
            named(NamedKey::ArrowLeft),
            text("|"),
        ],
    );
    assert_eq!(document.contents(), "^on|e\ntXwo\nthree!");
}

#[test]
fn page_down_moves_by_the_page_size() {
    let lines: String = (0..100).map(|n| format!("{n}\n")).collect();
    let mut document = doc(&lines);
    press(&mut document, &[named(NamedKey::PageDown)]);
    assert_eq!(document.cursor_line_col(), (PAGE, 0));
    press(&mut document, &[named(NamedKey::PageUp)]);
    assert_eq!(document.cursor_line_col(), (0, 0));
}

#[test]
fn shift_selects_and_typing_replaces_the_selection() {
    let mut document = doc("hello world");
    press(&mut document, &[shift(named(NamedKey::End)), text("bye")]);
    assert_eq!(document.contents(), "bye");
}

#[test]
fn undo_and_redo_shortcuts() {
    let mut document = doc("");
    let mut keys = type_str("eins zwei");
    keys.push(shortcut('z'));
    press(&mut document, &keys);
    assert_eq!(document.contents(), "eins");
    press(&mut document, &[shortcut('y')]);
    assert_eq!(document.contents(), "eins zwei");
    press(&mut document, &[shortcut('z'), shift(shortcut('z'))]);
    assert_eq!(document.contents(), "eins zwei", "Ctrl+Shift+Z redoes too");
}

#[test]
fn ctrl_s_saves_and_shortcuts_never_type() {
    let mut document = doc("x");
    let other = press(&mut document, &[shortcut('s'), shortcut('q')]);
    assert_eq!(other, vec![Action::Save]);
    assert_eq!(document.contents(), "x", "no control characters typed");
}

#[test]
fn shortcuts_work_on_non_latin_layouts() {
    // Russian layout: the key labelled S types "ы"; the Latin letter decides.
    let press = command(KeyPress {
        latin: Some('s'),
        text: Some("ы"),
        ..KeyPress::default()
    });
    assert_eq!(action(&press, PAGE), Some(Action::Save));
}

#[test]
fn altgr_characters_are_typed() {
    // AltGr arrives as Ctrl+Alt on Windows; "@" must still be typed.
    let mut press = text("@");
    press.modifiers.control = true;
    press.modifiers.alt = true;
    assert_eq!(
        action(&press, PAGE),
        Some(Action::Edit(Command::InsertText("@".into())))
    );
}

#[test]
fn keys_without_meaning_do_nothing() {
    let escape = KeyPress::default();
    assert_eq!(action(&escape, PAGE), None);
    assert_eq!(
        action(&text("\u{1b}"), PAGE),
        None,
        "control text is not typed"
    );
}

#[test]
fn file_and_window_shortcuts() {
    let cases = [
        (shortcut('o'), Action::Open),
        (shift(shortcut('o')), Action::OpenFolder),
        (shift(shortcut('s')), Action::SaveAs),
        (shortcut('n'), Action::NewTab),
        (shift(shortcut('n')), Action::NewWindow),
        (shortcut('w'), Action::CloseTab),
        (shift(shortcut('t')), Action::ReopenClosedTab),
        (shortcut(','), Action::OpenSettings),
    ];
    for (press, expected) in cases {
        assert_eq!(action(&press, PAGE), Some(expected.clone()), "{expected:?}");
    }
}

#[test]
fn folder_shortcuts_open_quick_open_the_file_tree_and_find_in_files() {
    let cases = [
        (shortcut('p'), Action::QuickOpen),
        (shortcut('b'), Action::ToggleFileTree),
        (shift(shortcut('f')), Action::FindInFiles),
    ];
    for (press, expected) in cases {
        assert_eq!(action(&press, PAGE), Some(expected.clone()), "{expected:?}");
    }
}

/// Ctrl on every system, also on macOS (Cmd+Tab belongs to the system).
fn control(mut press: KeyPress<'_>) -> KeyPress<'_> {
    press.modifiers.control = true;
    press
}

#[test]
fn ctrl_tab_and_ctrl_page_keys_switch_tabs() {
    let cases = [
        (
            control(named(NamedKey::Tab)),
            Action::SwitchTabRecent { backward: false },
        ),
        (
            shift(control(named(NamedKey::Tab))),
            Action::SwitchTabRecent { backward: true },
        ),
        (
            control(named(NamedKey::PageDown)),
            Action::SwitchTabInBar { backward: false },
        ),
        (
            control(named(NamedKey::PageUp)),
            Action::SwitchTabInBar { backward: true },
        ),
    ];
    for (press, expected) in cases {
        assert_eq!(action(&press, PAGE), Some(expected.clone()), "{expected:?}");
    }
}

#[test]
fn plain_tab_and_page_keys_still_edit() {
    assert_eq!(
        action(&named(NamedKey::Tab), PAGE),
        Some(Action::Edit(Command::Tab))
    );
    assert!(matches!(
        action(&named(NamedKey::PageDown), PAGE),
        Some(Action::Edit(Command::Move { .. }))
    ));
}

fn alt(mut press: KeyPress<'_>) -> KeyPress<'_> {
    press.modifiers.alt = true;
    press
}

#[test]
fn zoom_shortcuts_work_with_plus_equals_minus_and_zero() {
    assert_eq!(action(&shortcut('+'), PAGE), Some(Action::ZoomIn));
    // Ctrl+Plus on a US layout is Ctrl+Shift+=.
    assert_eq!(action(&shift(shortcut('=')), PAGE), Some(Action::ZoomIn));
    assert_eq!(action(&shortcut('-'), PAGE), Some(Action::ZoomOut));
    assert_eq!(action(&shortcut('0'), PAGE), Some(Action::ZoomReset));
}

#[test]
fn search_shortcuts_open_the_search_bar() {
    assert_eq!(action(&shortcut('f'), PAGE), Some(Action::Find));
    assert_eq!(action(&shortcut('h'), PAGE), Some(Action::Replace));
    assert_eq!(action(&shortcut('g'), PAGE), Some(Action::GoToLine));
    assert_eq!(action(&named(NamedKey::F3), PAGE), Some(Action::FindNext));
    assert_eq!(
        action(&shift(named(NamedKey::F3)), PAGE),
        Some(Action::FindPrevious)
    );
}

#[test]
fn ctrl_shift_8_toggles_invisible_characters() {
    assert_eq!(
        action(&shift(shortcut('8')), PAGE),
        Some(Action::ToggleInvisibles)
    );
}

#[test]
fn multi_cursor_shortcuts_send_their_commands() {
    let cases = [
        (shortcut('a'), Command::SelectAll),
        (shortcut('d'), Command::AddNextOccurrence),
        (shift(shortcut('l')), Command::SelectAllOccurrences),
        (shortcut('u'), Command::UndoCursor),
        (shift(alt(text("I"))), Command::CursorsAtLineEnds),
        (named(NamedKey::Escape), Command::SingleCursor),
    ];
    for (press, command) in cases {
        assert_eq!(
            action(&press, PAGE),
            Some(Action::Edit(command)),
            "{press:?}"
        );
    }
}

#[test]
fn cursors_are_added_above_and_below_with_the_platform_keys() {
    let up = named(NamedKey::ArrowUp);
    let down = named(NamedKey::ArrowDown);
    let (up, down) = if cfg!(target_os = "linux") {
        (shift(alt(up)), shift(alt(down)))
    } else {
        (command(alt(up)), command(alt(down)))
    };
    assert_eq!(
        action(&up, PAGE),
        Some(Action::Edit(Command::AddCursorAbove))
    );
    assert_eq!(
        action(&down, PAGE),
        Some(Action::Edit(Command::AddCursorBelow))
    );
}

#[test]
fn lines_are_copied_down_with_the_platform_keys_of_vs_code() {
    let down = named(NamedKey::ArrowDown);
    // Linux gives Shift+Alt+Down to the cursors and adds Ctrl here.
    let copy_down = if cfg!(target_os = "linux") {
        control(shift(alt(down)))
    } else {
        shift(alt(down))
    };
    assert_eq!(
        action(&copy_down, PAGE),
        Some(Action::Edit(Command::DuplicateLines))
    );
}

#[test]
fn copy_cut_and_paste_shortcuts_go_to_the_clipboard() {
    assert_eq!(action(&shortcut('c'), PAGE), Some(Action::Copy));
    assert_eq!(action(&shortcut('x'), PAGE), Some(Action::Cut));
    assert_eq!(action(&shortcut('v'), PAGE), Some(Action::Paste));
}

#[test]
fn line_and_comment_shortcuts_send_their_commands() {
    let block_comment = if cfg!(target_os = "linux") {
        shift(shortcut('a'))
    } else {
        shift(alt(text("A")))
    };
    let cases = [
        (shift(shortcut('k')), Command::DeleteLines),
        (shortcut('/'), Command::ToggleLineComment),
        (block_comment, Command::ToggleBlockComment),
    ];
    for (press, command) in cases {
        assert_eq!(
            action(&press, PAGE),
            Some(Action::Edit(command)),
            "{press:?}"
        );
    }
}

#[test]
fn ctrl_k_then_ctrl_d_skips_an_occurrence() {
    let prefix = chord_prefix(&shortcut('k')).expect("Ctrl+K starts a chord");
    assert_eq!(
        chord_action(prefix, &shortcut('d')),
        Some(Action::Edit(Command::SkipOccurrence))
    );
    assert_eq!(chord_action(prefix, &shortcut('x')), None);
    assert_eq!(chord_prefix(&shortcut('d')), None);
}

#[test]
fn ctrl_1_and_ctrl_2_move_the_keyboard_between_the_sides() {
    assert_eq!(
        action(&shortcut('1'), 20),
        Some(Action::FocusSide { right: false })
    );
    assert_eq!(
        action(&shortcut('2'), 20),
        Some(Action::FocusSide { right: true })
    );
}

#[test]
fn ctrl_r_opens_the_function_list() {
    assert_eq!(action(&shortcut('r'), 20), Some(Action::FunctionList));
}

#[test]
fn ctrl_k_chords_fold_and_unfold() {
    let prefix = chord_prefix(&shortcut('k')).expect("Ctrl+K starts a chord");
    let cases = [
        ('l', Command::ToggleFold),
        ('0', Command::FoldAll),
        ('j', Command::UnfoldAll),
    ];
    for (key, command) in cases {
        assert_eq!(
            chord_action(prefix, &shortcut(key)),
            Some(Action::Edit(command)),
            "{key}"
        );
    }
}

#[test]
fn alt_typing_is_still_text() {
    assert_eq!(
        action(&alt(text("@")), PAGE),
        Some(Action::Edit(Command::InsertText("@".into())))
    );
}

#[test]
fn f7_goes_to_the_next_difference_and_shift_f7_to_the_previous_one() {
    assert_eq!(
        action(&named(NamedKey::F7), PAGE),
        Some(Action::NextDifference { backward: false })
    );
    assert_eq!(
        action(&shift(named(NamedKey::F7)), PAGE),
        Some(Action::NextDifference { backward: true })
    );
}

#[test]
fn ctrl_space_asks_for_completions_and_space_alone_types() {
    let space = |control: bool| KeyPress {
        named: Some(NamedKey::Space),
        text: Some(" "),
        modifiers: strax_app::keymap::Modifiers {
            control,
            ..Default::default()
        },
        ..KeyPress::default()
    };
    assert_eq!(action(&space(true), PAGE), Some(Action::Complete));
    assert_eq!(
        action(&space(false), PAGE),
        Some(Action::Edit(Command::InsertText(" ".into())))
    );
}

#[test]
fn ctrl_f2_toggles_a_bookmark_and_f2_and_shift_f2_go_between_bookmarks() {
    assert_eq!(
        action(&command(named(NamedKey::F2)), PAGE),
        Some(Action::Edit(Command::ToggleBookmark))
    );
    assert_eq!(
        action(&named(NamedKey::F2), PAGE),
        Some(Action::Edit(Command::NextBookmark))
    );
    assert_eq!(
        action(&shift(named(NamedKey::F2)), PAGE),
        Some(Action::Edit(Command::PreviousBookmark))
    );
}

#[test]
fn alt_arrows_take_a_block_over_only_in_a_comparison() {
    assert_eq!(
        compare_action(&alt(named(NamedKey::ArrowRight))),
        Some(Action::TakeBlock { to_right: true })
    );
    assert_eq!(
        compare_action(&alt(named(NamedKey::ArrowLeft))),
        Some(Action::TakeBlock { to_right: false })
    );
    assert_eq!(compare_action(&named(NamedKey::ArrowRight)), None);
    assert_eq!(
        compare_action(&shift(alt(named(NamedKey::ArrowLeft)))),
        None
    );
}

/// Ctrl (Cmd) with a key that types a character even with Ctrl held, as
/// X11 reports Ctrl+, or Ctrl+0.
fn command_text(text: &str) -> KeyPress<'_> {
    command(KeyPress {
        latin: text.chars().next(),
        text: Some(text),
        ..KeyPress::default()
    })
}

#[test]
fn ctrl_comma_and_zoom_keys_pass_a_text_field_instead_of_typing() {
    for key in [",", "0", "-", "=", "+"] {
        assert_eq!(
            field_key(&command_text(key)),
            FieldKey::Application,
            "Ctrl+{key}"
        );
    }
    assert_eq!(
        field_key(&shift(command_text("8"))),
        FieldKey::Application,
        "Ctrl+Shift+8"
    );
}

#[test]
fn window_tab_and_folder_shortcuts_pass_a_text_field() {
    let mut keys: Vec<_> = ['s', 'o', 'n', 'w', 'p', 'b', 'f', 'h', 'g']
        .into_iter()
        .map(shortcut)
        .collect();
    keys.extend([
        shift(shortcut('f')),
        shift(shortcut('t')),
        control(named(NamedKey::Tab)),
        shift(control(named(NamedKey::Tab))),
        control(named(NamedKey::PageDown)),
        named(NamedKey::F3),
    ]);
    for key in keys {
        assert_eq!(field_key(&key), FieldKey::Application, "{key:?}");
    }
}

#[test]
fn a_text_field_keeps_select_all_and_the_clipboard_keys() {
    for letter in ['a', 'c', 'x', 'v'] {
        assert_eq!(
            field_key(&shortcut(letter)),
            FieldKey::Field,
            "Ctrl+{letter}"
        );
    }
}

#[test]
fn typing_and_editing_keys_stay_in_a_text_field() {
    let keys = [
        text("a"),
        text(","),
        shift(text("*")),
        named(NamedKey::Enter),
        shift(named(NamedKey::Enter)),
        named(NamedKey::Tab),
        named(NamedKey::Backspace),
        named(NamedKey::Home),
        command(named(NamedKey::ArrowLeft)),
        named(NamedKey::Escape),
    ];
    for key in keys {
        assert_eq!(field_key(&key), FieldKey::Field, "{key:?}");
    }
}

#[test]
fn editing_shortcuts_in_a_text_field_are_for_the_field_not_the_text() {
    // The field has no use for them; they must not edit the text behind it.
    let keys = [
        shortcut('z'),
        shortcut('y'),
        shift(shortcut('z')),
        shortcut('d'),
        shortcut('u'),
        shift(shortcut('k')),
        shift(shortcut('l')),
        // Ctrl+/ as X11 reports it: a control character.
        command(KeyPress {
            latin: Some('/'),
            text: Some("\u{1f}"),
            ..KeyPress::default()
        }),
        named(NamedKey::PageDown),
        named(NamedKey::ArrowDown),
    ];
    for key in keys {
        assert_eq!(field_key(&key), FieldKey::Field, "{key:?}");
    }
}

#[test]
fn ctrl_k_in_a_text_field_starts_no_two_key_shortcut() {
    assert_eq!(field_key(&shortcut('k')), FieldKey::Field);
}

#[test]
fn keys_without_a_meaning_are_left_to_the_chrome() {
    let mut alt_alone = KeyPress::default();
    alt_alone.modifiers.alt = true;
    for key in [alt_alone, KeyPress::default(), shift(named(NamedKey::Tab))] {
        assert_eq!(field_key(&key), FieldKey::Other, "{key:?}");
    }
}

#[test]
fn altgr_characters_stay_in_a_text_field() {
    // AltGr arrives as Ctrl+Alt on Windows; "," on some layouts.
    let mut press = text(",");
    press.modifiers.control = true;
    press.modifiers.alt = true;
    assert_eq!(field_key(&press), FieldKey::Field);
}

#[test]
fn ctrl_j_and_ctrl_backquote_toggle_the_terminal() {
    assert_eq!(action(&shortcut('j'), PAGE), Some(Action::ToggleTerminal));
    if !cfg!(target_os = "macos") {
        assert_eq!(action(&shortcut('`'), PAGE), Some(Action::ToggleTerminal));
    }
}

/// Ctrl+<key> with Ctrl on every system, as the terminal sees it.
fn ctrl_key(latin: char) -> KeyPress<'static> {
    control(KeyPress {
        latin: Some(latin),
        text: Some("\u{13}"),
        ..KeyPress::default()
    })
}

#[test]
fn the_terminal_leaves_ctrl_letters_to_the_shell() {
    for letter in [
        'c', 'd', 'w', 'p', 'b', 'f', 'r', 'l', 'z', 's', 'v', 'k', 'n',
    ] {
        assert_eq!(terminal_action(&ctrl_key(letter)), None, "Ctrl+{letter}");
    }
    assert_eq!(terminal_action(&text("a")), None);
    assert_eq!(terminal_action(&named(NamedKey::Escape)), None);
}

#[test]
fn ctrl_tab_and_ctrl_page_keys_switch_tabs_from_the_terminal() {
    assert_eq!(
        terminal_action(&control(named(NamedKey::Tab))),
        Some(Action::SwitchTabRecent { backward: false })
    );
    assert_eq!(
        terminal_action(&control(named(NamedKey::PageUp))),
        Some(Action::SwitchTabInBar { backward: true })
    );
}

#[test]
fn the_terminal_gives_its_own_shortcuts_to_the_application() {
    if cfg!(target_os = "macos") {
        // Cmd keys never reach the shell there; Ctrl+letter all do.
        assert_eq!(terminal_action(&ctrl_key('j')), None);
        return;
    }
    let cases = [
        (ctrl_key('j'), Action::ToggleTerminal),
        (ctrl_key('`'), Action::ToggleTerminal),
        (ctrl_key(','), Action::OpenSettings),
        (ctrl_key('+'), Action::ZoomIn),
        (ctrl_key('-'), Action::ZoomOut),
        (ctrl_key('0'), Action::ZoomReset),
        (shift(ctrl_key('c')), Action::Copy),
        (shift(ctrl_key('v')), Action::Paste),
        (shift(ctrl_key('t')), Action::ReopenClosedTab),
        (shift(ctrl_key('n')), Action::NewWindow),
    ];
    for (press, expected) in cases {
        assert_eq!(
            terminal_action(&press),
            Some(expected.clone()),
            "{expected:?}"
        );
    }
}

#[test]
fn ctrl_shift_editing_keys_in_the_terminal_go_to_the_shell() {
    // Redo and delete lines in the text; the shell gets Ctrl+Z and Ctrl+K.
    assert_eq!(terminal_action(&shift(ctrl_key('z'))), None);
    assert_eq!(terminal_action(&shift(ctrl_key('k'))), None);
    assert_eq!(terminal_action(&alt(ctrl_key('j'))), None);
}
