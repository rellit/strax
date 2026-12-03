//! Editing commands: typing, deleting, moving, undo/redo, several selections.
//!
//! These are the key sequences the window sends to the core, tested without a
//! window (docs/spike/GOAL-SPIKE.md, Z4).

use strax_core::{Command, Document, LineEnding, Loaded, Motion, Selection};

fn doc(text: &str) -> Document {
    match Document::from_bytes(text.as_bytes()) {
        Loaded::Text(document) => document,
        Loaded::Binary { .. } => panic!("binary"),
    }
}

fn type_text(document: &mut Document, text: &str) {
    for ch in text.chars() {
        document.apply(Command::InsertText(ch.to_string()));
    }
}

fn mv(document: &mut Document, motion: Motion) {
    document.apply(Command::Move {
        motion,
        extend: false,
    });
}

fn cursor(document: &Document) -> (usize, usize) {
    document.cursor_line_col()
}

#[test]
fn typing_inserts_at_the_cursor() {
    let mut document = doc("");
    type_text(&mut document, "Größe 👍🏽!");
    assert_eq!(document.contents(), "Größe 👍🏽!");
    assert_eq!(cursor(&document), (0, 9));
    assert!(document.is_dirty());
}

#[test]
fn enter_uses_the_dominant_line_ending_and_keeps_indentation() {
    let mut document = doc("a\r\n    b\r\nc\n");
    document.apply(Command::PlaceCursor {
        line: 1,
        column: 5,
        extend: false,
    });
    document.apply(Command::Newline);
    assert_eq!(document.contents(), "a\r\n    b\r\n    \r\nc\n");
    assert_eq!(cursor(&document), (2, 4));

    let mut empty = doc("");
    empty.apply(Command::Newline);
    assert_eq!(empty.contents(), LineEnding::native().as_str());
}

#[test]
fn tab_inserts_a_tab_character_when_indenting_with_tabs() {
    let mut document = doc("x");
    document.set_indentation(strax_core::Indentation::Tabs(4));
    document.apply(Command::Tab);
    assert_eq!(document.contents(), "\tx");
}

#[test]
fn backspace_and_delete_remove_whole_grapheme_clusters() {
    let mut document = doc("a👋🏽b\r\nc");
    document.apply(Command::PlaceCursor {
        line: 0,
        column: 3,
        extend: false,
    });
    document.apply(Command::Backspace);
    assert_eq!(document.contents(), "ab\r\nc");

    // CRLF is one line break: one Delete removes both characters.
    document.apply(Command::Move {
        motion: Motion::LineEnd,
        extend: false,
    });
    document.apply(Command::Delete);
    assert_eq!(document.contents(), "abc");

    // At the edges nothing happens and nothing is recorded.
    mv(&mut document, Motion::DocumentStart);
    assert!(!document.apply(Command::Backspace));
    mv(&mut document, Motion::DocumentEnd);
    assert!(!document.apply(Command::Delete));
    assert_eq!(document.contents(), "abc");
}

#[test]
fn arrows_move_over_clusters_and_line_breaks() {
    let mut document = doc("e\u{301}🇩🇪\r\nz");
    mv(&mut document, Motion::Right);
    assert_eq!(
        cursor(&document),
        (0, 2),
        "e + combining accent is one step"
    );
    mv(&mut document, Motion::Right);
    assert_eq!(cursor(&document), (0, 4), "a flag is one step");
    mv(&mut document, Motion::Right);
    assert_eq!(cursor(&document), (1, 0), "CRLF is one step");
    mv(&mut document, Motion::Left);
    assert_eq!(cursor(&document), (0, 4));
}

#[test]
fn up_and_down_keep_the_goal_column() {
    let mut document = doc("abcdefgh\nab\nabcdefgh\n\tx");
    document.apply(Command::PlaceCursor {
        line: 0,
        column: 6,
        extend: false,
    });
    mv(&mut document, Motion::Down);
    assert_eq!(cursor(&document), (1, 2), "clamped to the short line");
    mv(&mut document, Motion::Down);
    assert_eq!(cursor(&document), (2, 6), "goal column restored");
    mv(&mut document, Motion::Down);
    assert_eq!(
        cursor(&document),
        (3, 2),
        "a tab counts up to the next tab stop"
    );
    mv(&mut document, Motion::Down);
    assert_eq!(cursor(&document), (3, 2), "last line: stays");
    mv(&mut document, Motion::Up);
    mv(&mut document, Motion::Up);
    mv(&mut document, Motion::Up);
    mv(&mut document, Motion::Up);
    assert_eq!(
        cursor(&document),
        (0, 0),
        "first line: up goes to line start"
    );
}

#[test]
fn page_up_and_down_move_by_the_given_number_of_lines() {
    let text: String = (0..100).map(|n| format!("line {n}\n")).collect();
    let mut document = doc(&text);
    mv(&mut document, Motion::PageDown(30));
    assert_eq!(cursor(&document).0, 30);
    mv(&mut document, Motion::PageDown(90));
    assert_eq!(cursor(&document).0, 100);
    mv(&mut document, Motion::PageUp(40));
    assert_eq!(cursor(&document).0, 60);
}

#[test]
fn home_jumps_to_first_non_blank_then_to_column_zero() {
    let mut document = doc("    let x = 1;");
    mv(&mut document, Motion::LineEnd);
    assert_eq!(cursor(&document), (0, 14));
    mv(&mut document, Motion::LineStart);
    assert_eq!(cursor(&document), (0, 4));
    mv(&mut document, Motion::LineStart);
    assert_eq!(cursor(&document), (0, 0));
    mv(&mut document, Motion::LineStart);
    assert_eq!(cursor(&document), (0, 4));
}

#[test]
fn ctrl_home_and_end_go_to_document_edges() {
    let mut document = doc("one\ntwo\nthree");
    mv(&mut document, Motion::DocumentEnd);
    assert_eq!(cursor(&document), (2, 5));
    mv(&mut document, Motion::DocumentStart);
    assert_eq!(cursor(&document), (0, 0));
}

#[test]
fn typing_replaces_a_selection_and_shift_extends_it() {
    let mut document = doc("hello world");
    document.apply(Command::Move {
        motion: Motion::LineEnd,
        extend: true,
    });
    assert_eq!(document.selections().primary().range(), 0..11);
    document.apply(Command::InsertText("bye".into()));
    assert_eq!(document.contents(), "bye");
}

#[test]
fn undo_restores_text_and_cursor_and_typing_is_grouped_by_words() {
    let mut document = doc("start");
    mv(&mut document, Motion::LineEnd);
    type_text(&mut document, " eins zwei");
    assert_eq!(document.contents(), "start eins zwei");

    document.apply(Command::Undo);
    assert_eq!(document.contents(), "start eins");
    assert_eq!(cursor(&document), (0, 10));
    document.apply(Command::Undo);
    assert_eq!(document.contents(), "start");
    assert_eq!(cursor(&document), (0, 5));
    assert!(!document.is_dirty(), "back at the saved state");
    assert!(!document.apply(Command::Undo), "nothing left to undo");

    document.apply(Command::Redo);
    document.apply(Command::Redo);
    assert_eq!(document.contents(), "start eins zwei");
    assert!(document.is_dirty());
}

#[test]
fn moving_the_cursor_ends_an_undo_group() {
    let mut document = doc("");
    type_text(&mut document, "ab");
    mv(&mut document, Motion::Left);
    type_text(&mut document, "X");
    assert_eq!(document.contents(), "aXb");
    document.apply(Command::Undo);
    assert_eq!(document.contents(), "ab");
}

#[test]
fn a_new_edit_clears_redo() {
    let mut document = doc("");
    type_text(&mut document, "a");
    document.apply(Command::Undo);
    type_text(&mut document, "b");
    assert!(!document.apply(Command::Redo));
    assert_eq!(document.contents(), "b");
}

#[test]
fn edits_apply_to_every_selection_as_one_transaction() {
    let mut document = doc("a1\nb2\nc3");
    document.set_selections(vec![
        Selection::cursor(1),
        Selection::cursor(4),
        Selection::cursor(7),
    ]);
    type_text(&mut document, "x");
    assert_eq!(document.contents(), "ax1\nbx2\ncx3");
    document.apply(Command::Backspace);
    document.apply(Command::Backspace);
    assert_eq!(document.contents(), "1\n2\n3");
    assert_eq!(document.selections().len(), 3);

    document.apply(Command::Undo);
    assert_eq!(document.contents(), "ax1\nbx2\ncx3");
    let heads: Vec<_> = document.selections().iter().map(|s| s.head).collect();
    assert_eq!(heads, vec![2, 6, 10]);
}

#[test]
fn overlapping_selections_merge() {
    let mut document = doc("abcdef");
    document.set_selections(vec![
        Selection {
            anchor: 0,
            head: 3,
            goal_column: None,
        },
        Selection {
            anchor: 2,
            head: 5,
            goal_column: None,
        },
        Selection::cursor(5),
    ]);
    assert_eq!(document.selections().len(), 1);
    assert_eq!(document.selections().primary().range(), 0..5);
}

#[test]
fn every_change_bumps_the_revision() {
    let mut document = doc("abc");
    let start = document.revision();
    mv(&mut document, Motion::Right);
    assert!(document.revision() > start);
    let text_revision = document.text_revision();
    mv(&mut document, Motion::Right);
    assert_eq!(
        document.text_revision(),
        text_revision,
        "moving does not change the text"
    );
    type_text(&mut document, "x");
    assert!(document.text_revision() > text_revision);
}
