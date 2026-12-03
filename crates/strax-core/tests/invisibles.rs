//! Which characters of a line are drawn as symbols or boxes, and their
//! names for tooltips.

mod common;

use common::doc;
use strax_core::{
    InvisibleKind, InvisibleMarker, Invisibles, LineEnding, box_label, describe_char,
    invisible_markers,
};

fn kinds(line: &str, ending: Option<LineEnding>, mode: Invisibles) -> Vec<(usize, InvisibleKind)> {
    invisible_markers(line, ending, mode, &[])
        .into_iter()
        .map(|InvisibleMarker { column, kind }| (column, kind))
        .collect()
}

#[test]
fn every_sort_of_character_gets_its_own_marker() {
    assert_eq!(
        kinds("\t \u{a0}\0\u{1b}\u{200b}\u{202e}", None, Invisibles::All),
        [
            (0, InvisibleKind::Tab),
            (1, InvisibleKind::Space),
            (2, InvisibleKind::UnusualSpace),
            (3, InvisibleKind::Box("NUL")),
            (4, InvisibleKind::Box("ESC")),
            (5, InvisibleKind::Box("ZWSP")),
            (6, InvisibleKind::Box("RLO")),
        ]
    );
}

#[test]
fn control_and_invisible_characters_show_in_every_mode() {
    assert_eq!(
        kinds("a b\u{7}\u{feff}", Some(LineEnding::Lf), Invisibles::None),
        [
            (3, InvisibleKind::Box("BEL")),
            (4, InvisibleKind::Box("BOM"))
        ]
    );
}

#[test]
fn unicode_line_separators_and_form_feed_are_boxes() {
    assert_eq!(
        kinds("\u{2028}\u{2029}\u{85}\u{c}", None, Invisibles::None),
        [
            (0, InvisibleKind::Box("LSEP")),
            (1, InvisibleKind::Box("PSEP")),
            (2, InvisibleKind::Box("NEL")),
            (3, InvisibleKind::Box("FF")),
        ]
    );
}

#[test]
fn selection_mode_marks_only_selected_whitespace() {
    let markers = invisible_markers(
        "a b c",
        Some(LineEnding::Lf),
        Invisibles::Selection,
        std::slice::from_ref(&(1..3)),
    );
    assert_eq!(
        markers,
        [InvisibleMarker {
            column: 1,
            kind: InvisibleKind::Space
        }]
    );
}

#[test]
fn a_selection_past_the_end_of_the_line_marks_its_line_ending() {
    let markers = invisible_markers(
        "ab",
        Some(LineEnding::CrLf),
        Invisibles::Selection,
        std::slice::from_ref(&(1..3)),
    );
    assert_eq!(
        markers,
        [InvisibleMarker {
            column: 2,
            kind: InvisibleKind::LineEnding(LineEnding::CrLf)
        }]
    );
}

#[test]
fn trailing_mode_marks_whitespace_after_the_last_text() {
    assert_eq!(
        kinds("a b \t", Some(LineEnding::Lf), Invisibles::Trailing),
        [(3, InvisibleKind::Space), (4, InvisibleKind::Tab)]
    );
}

#[test]
fn all_mode_marks_the_line_ending_by_name() {
    assert_eq!(
        kinds("x", Some(LineEnding::Cr), Invisibles::All),
        [(1, InvisibleKind::LineEnding(LineEnding::Cr))]
    );
    assert_eq!(kinds("x", None, Invisibles::All), []);
}

#[test]
fn special_characters_have_a_name_and_code_point_for_the_tooltip() {
    assert_eq!(
        describe_char('\u{a0}').as_deref(),
        Some("U+00A0 NO-BREAK SPACE")
    );
    assert_eq!(
        describe_char('\u{202e}').as_deref(),
        Some("U+202E RIGHT-TO-LEFT OVERRIDE")
    );
    assert_eq!(describe_char('\0').as_deref(), Some("U+0000 NULL"));
    assert_eq!(describe_char('a'), None);
}

#[test]
fn a_unicode_line_separator_does_not_break_the_line() {
    let document = doc("a\u{2028}b\u{85}c\u{c}d|");
    assert_eq!(document.len_lines(), 1);
}

#[test]
fn boxed_characters_carry_their_abbreviation_without_a_line() {
    assert_eq!(box_label('\0'), Some("NUL"));
    assert_eq!(box_label('\u{1b}'), Some("ESC"));
    assert_eq!(box_label('\u{200b}'), Some("ZWSP"));
    assert_eq!(box_label('\u{2028}'), Some("LSEP"));
    assert_eq!(box_label('\t'), None);
    assert_eq!(box_label('\u{a0}'), None);
    assert_eq!(box_label('a'), None);
}
