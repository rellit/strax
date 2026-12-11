//! Read-only documents (GOAL.md, M23): no command changes the text, but
//! cursors and selections still move, so the text can be read, searched
//! and copied.

mod common;

use common::{doc, render};
use strax_core::{Command, LineEnding, Motion, Transform};

fn read_only(marked: &str) -> strax_core::Document {
    let mut document = doc(marked);
    document.set_read_only(true);
    document
}

#[test]
fn typing_changes_nothing_in_a_read_only_document() {
    let mut document = read_only("ab|c");
    assert!(!document.apply(Command::InsertText("x".into())));
    assert_eq!(render(&document), "ab|c");
    assert!(!document.is_dirty());
}

#[test]
fn deleting_and_pasting_change_nothing_while_read_only() {
    let mut document = read_only("[abc|\ndef");
    for command in [
        Command::Backspace,
        Command::Delete,
        Command::Cut,
        Command::DeleteLines,
        Command::DuplicateLines,
        Command::Newline,
        Command::Transform(Transform::Base64Encode),
    ] {
        document.apply(command);
    }
    assert_eq!(document.contents(), "abc\ndef");
}

#[test]
fn line_endings_are_not_converted_while_read_only() {
    let mut document = read_only("a\nb|");
    assert!(!document.apply(Command::ConvertLineEndings(LineEnding::CrLf)));
    assert_eq!(document.contents(), "a\nb");
}

#[test]
fn undo_waits_until_the_document_may_change_again() {
    let mut document = doc("a|");
    document.apply(Command::InsertText("b".into()));
    document.set_read_only(true);
    assert!(!document.apply(Command::Undo));
    assert_eq!(document.contents(), "ab");
    document.set_read_only(false);
    assert!(document.apply(Command::Undo));
    assert_eq!(document.contents(), "a");
}

#[test]
fn cursors_still_move_in_a_read_only_document() {
    let mut document = read_only("ab|c\ndef");
    document.apply(Command::Move {
        motion: Motion::Down,
        extend: true,
    });
    assert_eq!(render(&document), "ab[c\nde|f");
}

#[test]
fn a_document_may_be_changed_unless_it_is_made_read_only() {
    let mut document = doc("a|");
    assert!(!document.is_read_only());
    document.set_read_only(true);
    assert!(document.is_read_only());
}

#[test]
fn reading_the_file_again_still_replaces_a_read_only_text() {
    let mut document = read_only("old|");
    assert!(document.replace_with_bytes(b"new"));
    assert_eq!(document.contents(), "new");
    assert!(document.is_read_only());
}

#[test]
fn only_commands_that_change_the_text_are_refused() {
    let document = read_only("a|");
    assert!(document.refuses(&Command::InsertText("x".into())));
    assert!(document.refuses(&Command::Undo));
    assert!(!document.refuses(&Command::SelectAll));
    assert!(!doc("a|").refuses(&Command::InsertText("x".into())));
}
