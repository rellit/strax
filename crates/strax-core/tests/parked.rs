//! Parked cursors: the cursors of a second view of the same document
//! (GOAL.md, M29). They move with the text like the live ones and change
//! places with them when the other view takes the keyboard.

mod common;

use common::{doc, render};
use strax_core::{Command, Document, Language, Selection};

/// One live cursor at char `at`.
fn place(document: &mut Document, at: usize) {
    document.set_selections(vec![Selection::cursor(at)]);
}

/// The heads of the parked cursors.
fn parked_heads(document: &Document) -> Vec<usize> {
    let parked = document.parked_selections().expect("parked cursors");
    parked.iter().map(|selection| selection.head).collect()
}

#[test]
fn parking_keeps_a_copy_of_the_cursors() {
    let mut document = doc("ab|c");
    document.park_selections();
    assert_eq!(parked_heads(&document), [2]);
    assert_eq!(render(&document), "ab|c");
}

#[test]
fn parked_cursors_move_with_text_typed_before_them() {
    let mut document = doc("one\ntwo|");
    document.park_selections();
    place(&mut document, 0);
    document.apply(Command::InsertText("new ".into()));
    assert_eq!(parked_heads(&document), [11]);
}

#[test]
fn parked_cursors_stay_before_text_typed_after_them() {
    let mut document = doc("o|ne\ntwo");
    document.park_selections();
    place(&mut document, 8);
    document.apply(Command::InsertText("!".into()));
    assert_eq!(parked_heads(&document), [1]);
}

#[test]
fn parked_cursors_in_deleted_text_go_to_where_it_was() {
    let mut document = doc("abc|def");
    document.park_selections();
    document.set_selections(vec![Selection {
        anchor: 1,
        head: 5,
        goal_column: None,
    }]);
    document.apply(Command::Backspace);
    assert_eq!(parked_heads(&document), [1]);
}

#[test]
fn parked_cursors_follow_undo() {
    let mut document = doc("x|");
    document.park_selections();
    place(&mut document, 0);
    document.apply(Command::InsertText("ab".into()));
    assert_eq!(parked_heads(&document), [3]);
    document.apply(Command::Undo);
    assert_eq!(parked_heads(&document), [1]);
}

#[test]
fn swapping_exchanges_the_cursors_with_the_parked_ones() {
    let mut document = doc("a|bc");
    document.park_selections();
    place(&mut document, 3);
    assert!(document.swap_parked_selections());
    assert_eq!(render(&document), "a|bc");
    assert_eq!(parked_heads(&document), [3]);
}

#[test]
fn swapping_without_parked_cursors_changes_nothing() {
    let mut document = doc("a|bc");
    assert!(!document.swap_parked_selections());
    assert_eq!(render(&document), "a|bc");
}

#[test]
fn swapping_unfolds_the_block_around_the_cursor_it_brings() {
    let mut document = doc("a\n  b|\nc");
    document.set_language(Language::PlainText);
    document.park_selections();
    place(&mut document, 0);
    document.apply(Command::ToggleFold);
    assert!(!document.hidden_lines().is_empty());
    document.swap_parked_selections();
    assert!(document.hidden_lines().is_empty());
}

#[test]
fn dropping_forgets_the_parked_cursors() {
    let mut document = doc("a|bc");
    document.park_selections();
    document.drop_parked_selections();
    assert!(document.parked_selections().is_none());
}
