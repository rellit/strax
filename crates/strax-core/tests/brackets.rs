//! The bracket that belongs to the one next to the cursor, for highlighting
//! both.

mod common;

use common::doc;

/// The pair next to the primary cursor of the marked text.
fn pair(marked: &str) -> Option<(usize, usize)> {
    let document = doc(marked);
    document.bracket_pair(document.selections().primary().head)
}

#[test]
fn a_closing_bracket_before_the_cursor_finds_its_opening_one() {
    assert_eq!(pair("f(a)|;"), Some((1, 3)));
}

#[test]
fn an_opening_bracket_after_the_cursor_finds_its_closing_one() {
    assert_eq!(pair("x = |\\[1, 2\\];"), Some((4, 9)));
}

#[test]
fn the_bracket_before_the_cursor_wins_over_the_one_after_it() {
    assert_eq!(pair("(a)|{b}"), Some((0, 2)));
}

#[test]
fn nested_brackets_of_the_same_kind_are_skipped() {
    assert_eq!(pair("|(a (b) (c (d)))"), Some((0, 14)));
    assert_eq!(pair("(a (b) (c (d)))|"), Some((0, 14)));
}

#[test]
fn brackets_of_another_kind_do_not_count() {
    assert_eq!(pair("{ \\[ ( }| \\]"), Some((0, 6)));
}

#[test]
fn pairs_span_lines() {
    assert_eq!(pair("fn main() {|\n    let x = 1;\n}\n"), Some((10, 27)));
}

#[test]
fn an_unbalanced_bracket_has_no_pair() {
    assert_eq!(pair("(a (b)|"), Some((3, 5)));
    assert_eq!(pair("|(a (b)"), None);
    assert_eq!(pair("a)|"), None);
}

#[test]
fn a_cursor_away_from_brackets_has_no_pair() {
    assert_eq!(pair("(a |b)"), None);
    assert_eq!(pair("|"), None);
}

#[test]
fn the_search_stops_after_a_limit() {
    let text = format!("|({}", "x".repeat(2_000_000));
    let document = doc(&format!("{text})"));
    assert_eq!(document.bracket_pair(0), None);
}
