//! Files changed on disk (GOAL.md, M24): reading the new bytes into an
//! open document, and following a file that grows (`tail -f`).

mod common;

use common::{doc, render};
use strax_core::{Command, Document, Loaded, TailDecoder, TextEncoding};

fn from_bytes(bytes: &[u8]) -> Document {
    match Document::from_bytes(bytes) {
        Loaded::Text(document) => document,
        Loaded::Binary { .. } => panic!("binary"),
    }
}

#[test]
fn reloading_takes_the_new_text_and_counts_as_saved() {
    let mut document = doc("one\ntwo|");
    assert!(document.reload(b"one\nthree"));
    assert_eq!(document.contents(), "one\nthree");
    assert!(!document.is_dirty());
}

#[test]
fn reloading_keeps_cursors_before_the_change_where_they_are() {
    let mut document = doc("o|ne\ntwo\nthree");
    assert!(document.reload(b"one\ntwo\nthree\nfour"));
    assert_eq!(render(&document), "o|ne\ntwo\nthree\nfour");
}

#[test]
fn reloading_moves_cursors_after_the_change_with_their_text() {
    let mut document = doc("one\ntwo\nth|ree");
    assert!(document.reload(b"zero\none\ntwo\nthree"));
    assert_eq!(render(&document), "zero\none\ntwo\nth|ree");
}

#[test]
fn reloading_replaces_only_what_differs_so_undo_brings_back_the_old_text() {
    let mut document = doc("keep\nold\nkeep|");
    assert!(document.reload(b"keep\nnew\nkeep"));
    document.apply(Command::Undo);
    assert_eq!(document.contents(), "keep\nold\nkeep");
    assert!(document.is_dirty(), "the old text is no longer on disk");
}

#[test]
fn reloading_the_same_bytes_changes_nothing() {
    let mut document = doc("same|");
    assert!(document.reload(b"same"));
    assert!(!document.apply(Command::Undo), "no undo step was added");
}

#[test]
fn reloading_bytes_that_are_invalid_in_the_encoding_is_refused() {
    let mut document = doc("text|");
    assert!(!document.reload(b"\xff\xfe\xfd broken"));
    assert_eq!(document.contents(), "text");
}

#[test]
fn reloading_reads_the_bytes_in_the_documents_encoding() {
    let mut document = from_bytes(b"caf\xe9 ");
    assert!(document.reload(b"na\xefve"));
    assert_eq!(document.contents(), "naïve");
}

#[test]
fn reloading_works_in_a_read_only_document() {
    let mut document = doc("a|");
    document.set_read_only(true);
    assert!(document.reload(b"b"));
    assert_eq!(document.contents(), "b");
}

#[test]
fn appended_text_lands_at_the_end_and_counts_as_saved() {
    let mut document = doc("first\n|");
    document.set_read_only(true);
    document.append_from_disk("second\n");
    assert_eq!(document.contents(), "first\nsecond\n");
    assert!(!document.is_dirty());
}

#[test]
fn a_character_split_between_two_reads_is_decoded_once_complete() {
    let mut decoder = TailDecoder::new(TextEncoding::Utf8);
    let bytes = "é!".as_bytes();
    assert_eq!(decoder.decode(&bytes[..1]), "");
    assert_eq!(decoder.decode(&bytes[1..]), "é!");
}

#[test]
fn utf16_units_split_between_two_reads_are_decoded_once_complete() {
    let mut decoder = TailDecoder::new(TextEncoding::Utf16Le);
    assert_eq!(decoder.decode(&[b'a', 0, b'b']), "a");
    assert_eq!(decoder.decode(&[0]), "b");
}
