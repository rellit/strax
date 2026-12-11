//! Word completion from the document (GOAL.md, M26): no AI, no language
//! server, only the words that are already in the text.

mod common;

use common::{doc, render};
use strax_core::Command;

fn offered(text: &str, min_prefix: usize) -> Vec<String> {
    doc(text)
        .word_completion(min_prefix)
        .map(|completion| completion.words)
        .unwrap_or_default()
}

#[test]
fn words_that_start_with_the_typed_letters_are_offered_nearest_first() {
    let text = "println far away\nother\nprint_line near\npri|";
    assert_eq!(offered(text, 3), ["print_line", "println"]);
}

#[test]
fn the_typed_word_itself_is_not_offered() {
    assert_eq!(offered("pri prim\npri|", 3), ["prim"]);
}

#[test]
fn matching_ignores_case() {
    assert_eq!(offered("Printer\nprin|", 3), ["Printer"]);
}

#[test]
fn fewer_letters_than_asked_offer_nothing() {
    assert!(offered("println\npr|", 3).is_empty());
    assert_eq!(offered("println\npr|", 1), ["println"]);
}

#[test]
fn a_cursor_inside_a_word_offers_nothing() {
    assert!(offered("println\npri|nt", 3).is_empty());
}

#[test]
fn every_word_is_offered_once() {
    assert_eq!(offered("value value values\nval|", 3), ["value", "values"]);
}

#[test]
fn umlauts_and_underscores_are_part_of_words() {
    assert_eq!(offered("größe_gesamt\ngrö|", 3), ["größe_gesamt"]);
}

#[test]
fn the_typed_letters_are_reported() {
    let completion = doc("println\npri|").word_completion(3).expect("offered");
    assert_eq!(completion.prefix, "pri");
}

#[test]
fn completing_replaces_the_typed_letters_at_every_cursor() {
    let mut document = doc("println\npri|\nPRI|");
    document.apply(Command::CompleteWord("println".into()));
    assert_eq!(render(&document), "println\nprintln|\nprintln|");
}

#[test]
fn a_cursor_whose_letters_do_not_fit_the_word_is_left_alone() {
    let mut document = doc("println\npri|\nxyz|");
    document.apply(Command::CompleteWord("println".into()));
    assert_eq!(render(&document), "println\nprintln|\nxyz|");
}

#[test]
fn completing_is_one_undo_step() {
    let mut document = doc("println\npri|");
    document.apply(Command::CompleteWord("println".into()));
    document.apply(Command::Undo);
    assert_eq!(render(&document), "println\npri|");
}
