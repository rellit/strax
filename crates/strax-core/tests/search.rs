//! Search and replace in a document.

mod common;

use common::{doc, render, run};
use strax_core::{Command, SearchError, SearchQuery};

fn text(pattern: &str) -> SearchQuery {
    SearchQuery {
        pattern: pattern.into(),
        ..SearchQuery::default()
    }
}

fn regex(pattern: &str) -> SearchQuery {
    SearchQuery {
        regex: true,
        ..text(pattern)
    }
}

#[test]
fn plain_text_search_ignores_case_by_default_and_counts_matches() {
    let document = doc("Rot rot ROT blau");
    assert_eq!(document.count_matches(&text("rot")), Ok(3));
    let case = SearchQuery {
        match_case: true,
        ..text("rot")
    };
    assert_eq!(document.count_matches(&case), Ok(1));
}

#[test]
fn plain_text_treats_regex_characters_literally() {
    let document = doc("a.b axb a.b");
    assert_eq!(document.find_all(&text("a.b")), Ok(vec![0..3, 8..11]));
}

#[test]
fn whole_word_skips_matches_inside_words() {
    let document = doc("cat concat cat_x cat.");
    let query = SearchQuery {
        whole_word: true,
        ..text("cat")
    };
    assert_eq!(document.find_all(&query), Ok(vec![0..3, 17..20]));
}

#[test]
fn match_positions_are_chars_not_bytes() {
    let document = doc("äöü x äöü x");
    assert_eq!(document.find_all(&text("x")), Ok(vec![4..5, 10..11]));
}

#[test]
fn a_regex_matches_per_line_with_crlf_endings() {
    let document = doc("eins\r\nzwei\r\ndrei");
    assert_eq!(
        document.find_all(&regex(r"^\w+$")),
        Ok(vec![0..4, 6..10, 12..16])
    );
}

#[test]
fn an_invalid_regex_is_reported() {
    let document = doc("abc");
    assert!(matches!(
        document.count_matches(&regex("(a")),
        Err(SearchError::InvalidPattern(_))
    ));
    assert_eq!(
        document.count_matches(&text("")),
        Err(SearchError::EmptyPattern)
    );
}

#[test]
fn find_next_selects_the_match_after_the_cursor_and_wraps() {
    let query = text("ab");
    assert_eq!(
        run("ab |x ab y ab", [Command::FindNext(query.clone())]),
        "ab x [ab| y ab"
    );
    assert_eq!(
        run("ab x ab y [ab|", [Command::FindNext(query)]),
        "[ab| x ab y ab"
    );
}

#[test]
fn find_previous_selects_the_match_before_the_selection_and_wraps() {
    let query = text("ab");
    assert_eq!(
        run("ab x [ab| y ab", [Command::FindPrevious(query.clone())]),
        "[ab| x ab y ab"
    );
    assert_eq!(
        run("[ab| x ab y ab", [Command::FindPrevious(query)]),
        "ab x ab y [ab|"
    );
}

#[test]
fn replace_next_replaces_a_selected_match_and_moves_on() {
    let replace = || Command::ReplaceNext {
        query: text("ab"),
        replacement: "X".into(),
    };
    // The cursor is not on a match: the first press only selects one.
    assert_eq!(run("|ab ab", [replace()]), "[ab| ab");
    assert_eq!(run("|ab ab", [replace(), replace()]), "X [ab|");
}

#[test]
fn replace_all_expands_groups_and_is_one_undo_step() {
    let mut document = doc("|a=1, b=22");
    let query = regex(r"(\w)=(\d+)");
    assert_eq!(document.replace_all(&query, "$2:$1"), Ok(2));
    assert_eq!(document.contents(), "1:a, 22:b");
    document.apply(Command::Undo);
    assert_eq!(render(&document), "|a=1, b=22");
    assert!(!document.is_dirty());
}

#[test]
fn plain_text_replacements_take_dollar_signs_literally() {
    let mut document = doc("price");
    assert_eq!(document.replace_all(&text("price"), "$1 USD"), Ok(1));
    assert_eq!(document.contents(), "$1 USD");
}

#[test]
fn replace_all_keeps_the_cursor_near_its_text() {
    let mut document = doc("aa x aa |y aa");
    document.replace_all(&text("aa"), "b").unwrap();
    assert_eq!(render(&document), "b x b |y b");
}

#[test]
fn replace_all_without_matches_changes_nothing() {
    let mut document = doc("abc");
    assert_eq!(document.replace_all(&text("x"), "y"), Ok(0));
    assert!(!document.is_dirty());
}
