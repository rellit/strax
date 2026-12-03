//! The log of text changes that keeps a copy of the text (the syntax tree
//! on a background thread) in step with the document.

mod common;

use common::{doc, typed};
use strax_core::{Command, Document, LineEnding, TextChanges};

/// Replays the changes since `copy` was taken and checks the result.
fn assert_replays(document: &mut Document, copy: &mut ropey::Rope) {
    match document.take_text_changes() {
        TextChanges::Edits(edits) => {
            for edit in &edits {
                edit.apply(copy);
            }
        }
        TextChanges::Reset => *copy = document.rope(),
    }
    assert_eq!(copy.to_string(), document.contents());
}

#[test]
fn typing_at_several_cursors_replays_on_a_copy() {
    let mut document = doc("a| b| c|\nd");
    document.record_text_changes();
    let mut copy = document.rope();
    for command in typed("(xy") {
        document.apply(command);
    }
    document.apply(Command::Backspace);
    document.apply(Command::Newline);
    assert_replays(&mut document, &mut copy);
}

#[test]
fn undo_and_redo_are_reported_too() {
    let mut document = doc("one|");
    document.record_text_changes();
    let mut copy = document.rope();
    for command in typed(" two") {
        document.apply(command);
    }
    document.apply(Command::Undo);
    assert_replays(&mut document, &mut copy);
    document.apply(Command::Redo);
    assert_replays(&mut document, &mut copy);
}

#[test]
fn edits_are_reported_once() {
    let mut document = doc("|");
    document.record_text_changes();
    document.apply(Command::InsertText("a".into()));
    let _ = document.take_text_changes();
    assert_eq!(document.take_text_changes(), TextChanges::Edits(Vec::new()));
}

#[test]
fn converting_line_endings_resets_the_copy() {
    let mut document = doc("a\nb|");
    document.record_text_changes();
    document.apply(Command::ConvertLineEndings(LineEnding::CrLf));
    assert_eq!(document.take_text_changes(), TextChanges::Reset);
    document.apply(Command::Undo);
    assert_eq!(document.take_text_changes(), TextChanges::Reset);
}

#[test]
fn without_recording_the_copy_must_start_over() {
    let mut document = doc("a|");
    assert_eq!(document.take_text_changes(), TextChanges::Reset);
    document.record_text_changes();
    document.apply(Command::InsertText("b".into()));
    assert!(matches!(
        document.take_text_changes(),
        TextChanges::Edits(edits) if edits.len() == 1
    ));
}

#[test]
fn a_long_backlog_becomes_a_reset() {
    let mut document = doc("|");
    document.record_text_changes();
    for _ in 0..20_000 {
        document.apply(Command::InsertText("x".into()));
    }
    assert_eq!(document.take_text_changes(), TextChanges::Reset);
    let mut copy = document.rope();
    document.apply(Command::InsertText("y".into()));
    assert_replays(&mut document, &mut copy);
}

#[test]
fn a_document_tells_whether_it_records_its_changes() {
    let mut document = doc("a|");
    assert!(!document.records_text_changes());
    document.record_text_changes();
    assert!(document.records_text_changes());
}
