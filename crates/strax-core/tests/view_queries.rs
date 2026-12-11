//! What the editor view asks the document for each frame: where lines start
//! and which selections lie in the visible part.

mod common;

use common::doc;
use strax_core::{Command, Selection};

#[test]
fn line_starts_are_char_indices() {
    let document = doc("ab\r\nä\ncd|");
    assert_eq!(document.line_to_char(0), 0);
    assert_eq!(document.line_to_char(1), 4);
    assert_eq!(document.line_to_char(2), 6);
}

#[test]
fn lines_past_the_end_start_at_the_end_of_the_text() {
    let document = doc("ab\ncd|");
    assert_eq!(document.line_to_char(9), 5);
}

fn heads(selections: &[Selection]) -> Vec<usize> {
    selections.iter().map(|selection| selection.head).collect()
}

#[test]
fn only_selections_touching_a_range_are_returned() {
    let document = doc("|ab |cd |ef |gh");
    let selections = document.selections();
    assert_eq!(heads(selections.touching(3..6)), [3, 6]);
    assert_eq!(heads(selections.touching(4..5)), Vec::<usize>::new());
    assert_eq!(heads(selections.touching(0..11)), [0, 3, 6, 9]);
}

#[test]
fn a_selection_reaching_into_a_range_touches_it() {
    let document = doc("[abc| def [ghi|");
    let selections = document.selections();
    assert_eq!(heads(selections.touching(2..5)), [3]);
    assert_eq!(heads(selections.touching(5..8)), [11]);
}

#[test]
fn the_char_at_an_index_is_the_original_character() {
    let document = doc("a\u{a0}\u{1b}\nb|");
    assert_eq!(document.char_at(1), Some('\u{a0}'));
    assert_eq!(document.char_at(2), Some('\u{1b}'));
    assert_eq!(document.char_at(3), Some('\n'));
}

#[test]
fn there_is_no_char_at_the_end_of_the_text() {
    let document = doc("ab|");
    assert_eq!(document.char_at(2), None);
}

#[test]
fn documents_with_equal_text_revisions_are_told_apart() {
    let (first, second) = (doc("same|"), doc("same|"));
    assert_eq!(first.text_revision(), second.text_revision());
    assert_ne!(first.identity(), second.identity());
}

#[test]
fn a_document_keeps_its_identity_while_it_is_edited() {
    let mut document = doc("ab|");
    let identity = document.identity();
    document.apply(Command::InsertText("c".into()));
    assert_ne!(document.text_revision(), 0);
    assert_eq!(document.identity(), identity);
}

#[test]
fn the_start_of_a_line_has_at_most_the_asked_characters() {
    let document = doc("äbcdef\r\nxy|");
    assert_eq!(document.line_start(0, 3), "äbc");
    assert_eq!(document.line_start(1, 3), "xy");
}

#[test]
fn the_start_of_a_short_line_leaves_out_its_line_ending() {
    let document = doc("ab\r\ncd|");
    assert_eq!(document.line_start(0, 10), "ab");
}
