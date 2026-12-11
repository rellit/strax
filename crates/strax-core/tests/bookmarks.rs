//! Bookmarks (GOAL.md, M25): marked lines that follow editing, jumping
//! between them, marking lines with matches and working on the marked or
//! unmarked lines, as in Notepad++.

mod common;

use common::{doc, render};
use strax_core::{Command, Document, SearchQuery};

fn marked(document: &Document) -> Vec<usize> {
    document.bookmarks().iter().copied().collect()
}

fn bookmark(document: &mut Document, lines: &[usize]) {
    document.set_bookmarks(lines.iter().copied());
}

fn query(text: &str) -> SearchQuery {
    SearchQuery {
        pattern: text.into(),
        ..SearchQuery::default()
    }
}

#[test]
fn toggling_bookmarks_the_cursor_line_and_toggling_again_removes_it() {
    let mut document = doc("one\nt|wo\nthree");
    assert!(document.apply(Command::ToggleBookmark));
    assert_eq!(marked(&document), [1]);
    document.apply(Command::ToggleBookmark);
    assert!(marked(&document).is_empty());
}

#[test]
fn a_click_beside_a_line_number_toggles_that_line_and_leaves_the_cursor() {
    let mut document = doc("|a\nb\nc");
    document.apply(Command::ToggleBookmarkOn(2));
    assert_eq!(marked(&document), [2]);
    assert_eq!(render(&document), "|a\nb\nc");
    document.apply(Command::ToggleBookmarkOn(2));
    assert!(marked(&document).is_empty());
    assert!(!document.apply(Command::ToggleBookmarkOn(9)));
}

#[test]
fn every_cursor_line_is_toggled_once() {
    let mut document = doc("o|n|e\ntw|o\nthree");
    document.apply(Command::ToggleBookmark);
    assert_eq!(marked(&document), [0, 1]);
}

#[test]
fn bookmarks_move_down_when_lines_are_inserted_above() {
    let mut document = doc("|one\ntwo\nthree");
    bookmark(&mut document, &[2]);
    document.apply(Command::InsertText("zero\n".into()));
    assert_eq!(marked(&document), [3]);
}

#[test]
fn bookmarks_move_up_when_lines_above_are_deleted() {
    let mut document = doc("[one\n|two\nthree");
    bookmark(&mut document, &[2]);
    document.apply(Command::Backspace);
    assert_eq!(marked(&document), [1]);
}

#[test]
fn a_bookmark_follows_its_text_when_enter_is_pressed_at_the_line_start() {
    let mut document = doc("one\n|two");
    bookmark(&mut document, &[1]);
    document.apply(Command::Newline);
    assert_eq!(marked(&document), [2]);
}

#[test]
fn a_bookmark_stays_when_its_line_is_split_in_the_middle() {
    let mut document = doc("on|e\ntwo");
    bookmark(&mut document, &[0, 1]);
    document.apply(Command::Newline);
    assert_eq!(marked(&document), [0, 2]);
}

#[test]
fn a_bookmark_on_a_line_joined_into_the_one_above_moves_with_it() {
    let mut document = doc("one\n|two");
    bookmark(&mut document, &[1]);
    document.apply(Command::Backspace);
    assert_eq!(marked(&document), [0]);
}

#[test]
fn undo_brings_bookmarks_back_to_their_lines() {
    let mut document = doc("|one\ntwo\nthree");
    bookmark(&mut document, &[2]);
    document.apply(Command::InsertText("zero\n".into()));
    document.apply(Command::Undo);
    assert_eq!(marked(&document), [2]);
}

#[test]
fn next_and_previous_bookmark_wrap_around() {
    let mut document = doc("a\nb|\nc\nd");
    bookmark(&mut document, &[0, 2]);
    document.apply(Command::NextBookmark);
    assert_eq!(render(&document), "a\nb\n|c\nd");
    document.apply(Command::NextBookmark);
    assert_eq!(render(&document), "|a\nb\nc\nd");
    document.apply(Command::PreviousBookmark);
    assert_eq!(render(&document), "a\nb\n|c\nd");
}

#[test]
fn lines_with_matches_are_bookmarked() {
    let mut document = doc("|error one\nfine\nan error\nerror error");
    document.apply(Command::BookmarkMatches(query("error")));
    assert_eq!(marked(&document), [0, 2, 3]);
}

#[test]
fn bookmarks_can_be_inverted_and_cleared() {
    let mut document = doc("|a\nb\nc");
    bookmark(&mut document, &[1]);
    document.apply(Command::InvertBookmarks);
    assert_eq!(marked(&document), [0, 2]);
    document.apply(Command::ClearBookmarks);
    assert!(marked(&document).is_empty());
}

#[test]
fn the_bookmarked_lines_are_copied_with_their_line_endings() {
    let mut document = doc("|a\nb\nc");
    bookmark(&mut document, &[0, 2]);
    assert_eq!(document.bookmarked_text(), "a\nc\n");
}

#[test]
fn deleting_bookmarked_lines_keeps_the_others_in_one_undo_step() {
    let mut document = doc("|a\nb\nc\nd");
    bookmark(&mut document, &[1, 3]);
    document.apply(Command::DeleteBookmarkedLines);
    assert_eq!(document.contents(), "a\nc");
    assert!(marked(&document).is_empty());
    document.apply(Command::Undo);
    assert_eq!(document.contents(), "a\nb\nc\nd");
}

#[test]
fn deleting_unbookmarked_lines_keeps_only_the_bookmarked_ones() {
    let mut document = doc("|a\nb\nc\nd");
    bookmark(&mut document, &[1, 2]);
    document.apply(Command::DeleteUnbookmarkedLines);
    assert_eq!(document.contents(), "b\nc");
    assert_eq!(marked(&document), [0, 1]);
}

#[test]
fn deleting_unbookmarked_lines_keeps_the_final_line_break() {
    let mut document = doc("|a\nb\nc\n");
    bookmark(&mut document, &[1, 2]);
    document.apply(Command::DeleteUnbookmarkedLines);
    assert_eq!(document.contents(), "b\nc\n");
}

#[test]
fn reopening_with_another_encoding_keeps_the_bookmarks() {
    let mut document = doc("|a\nb\nc");
    bookmark(&mut document, &[2]);
    assert!(document.replace_with_bytes(b"a\nb\nc"));
    assert_eq!(marked(&document), [2]);
}

#[test]
fn bookmarks_beyond_the_text_are_dropped() {
    let mut document = doc("|a\nb");
    bookmark(&mut document, &[1, 7]);
    assert_eq!(marked(&document), [1]);
}

#[test]
fn bookmarks_do_not_change_the_text_or_the_saved_state() {
    let mut document = doc("|a");
    document.apply(Command::ToggleBookmark);
    assert!(!document.is_dirty());
    assert!(!Command::ToggleBookmark.changes_text());
    assert!(!Command::ToggleBookmarkOn(0).changes_text());
    assert!(Command::DeleteBookmarkedLines.changes_text());
}
