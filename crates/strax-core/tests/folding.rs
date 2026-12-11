//! Code folding (GOAL.md, M28): blocks by indentation, in Markdown by
//! headings. A folded block hides its lines; a cursor that lands in one
//! unfolds it.

mod common;

use common::{doc, render};
use strax_core::{Command, Document, Language, Motion};

const CODE: &str = "fn a() {\n    one\n    two\n}\nfn b() {\n    three\n}\n";

/// The hidden line ranges as (start, end) pairs.
fn hidden(document: &Document) -> Vec<(usize, usize)> {
    let ranges = document.hidden_lines().into_iter();
    ranges.map(|range| (range.start, range.end)).collect()
}

fn markdown(text: &str) -> Document {
    let mut document = doc(text);
    document.set_language(Language::Markdown);
    document
}

#[test]
fn a_line_followed_by_deeper_lines_starts_a_fold() {
    let document = doc(CODE);
    assert_eq!(document.fold_end(0), Some(2));
    assert_eq!(document.fold_end(1), None);
    assert_eq!(document.fold_end(3), None);
}

#[test]
fn blank_lines_inside_a_block_belong_to_it_but_not_those_after_it() {
    let document = doc("a\n  b\n\n  c\n\nd");
    assert_eq!(document.fold_end(0), Some(3));
}

#[test]
fn nested_blocks_fold_on_their_own() {
    let document = doc("a\n  b\n    c\n  d\ne");
    assert_eq!(document.fold_end(0), Some(3));
    assert_eq!(document.fold_end(1), Some(2));
}

#[test]
fn tabs_count_as_far_as_the_next_tab_stop() {
    let document = doc("a\n\tb\n    c\nd");
    assert_eq!(document.fold_end(1), None);
    assert_eq!(document.fold_end(0), Some(2));
}

#[test]
fn markdown_folds_from_a_heading_to_the_next_of_its_level_or_higher() {
    let document = markdown("# A\ntext\n## B\nmore\n\n# C\nend");
    assert_eq!(document.fold_end(0), Some(3));
    assert_eq!(document.fold_end(2), Some(3));
    assert_eq!(document.fold_end(5), Some(6));
    assert_eq!(document.fold_end(1), None);
}

#[test]
fn headings_in_code_fences_do_not_end_a_markdown_fold() {
    let document = markdown("# A\n```\n# not a heading\n```\ntext\n# B");
    assert_eq!(document.fold_end(0), Some(4));
}

#[test]
fn a_hash_line_in_a_code_fence_starts_no_markdown_fold() {
    let mut document = markdown("# A\n```\n# not a heading\ncode\n```\ntext");
    assert!(!document.starts_fold(2));
    document.apply(Command::FoldAll);
    assert_eq!(document.folds().iter().copied().collect::<Vec<_>>(), [0]);
}

#[test]
fn a_cursor_placed_below_a_code_fence_unfolds_every_heading_around_it() {
    let mut document = markdown("# A\n## B\n```\n# not a heading\n```\n## C\nneedle\n# D\nend");
    document.apply(Command::FoldAll);
    document.apply(Command::PlaceCursor {
        line: 6,
        column: 0,
        extend: false,
    });
    assert!(
        document
            .hidden_lines()
            .iter()
            .all(|hidden| !hidden.contains(&6))
    );
}

#[test]
fn folding_hides_the_lines_of_the_block() {
    let mut document = doc("fn a() {|\n    one\n    two\n}\n");
    document.apply(Command::ToggleFold);
    assert_eq!(hidden(&document), [(1, 3)]);
    assert!(document.folds().contains(&0));
}

#[test]
fn folding_inside_a_block_folds_it_and_moves_the_cursor_to_its_first_line() {
    let mut document = doc("fn a() {\n    o|ne\n    two\n}");
    document.apply(Command::ToggleFold);
    assert_eq!(hidden(&document), [(1, 3)]);
    assert_eq!(render(&document), "fn a() {|\n    one\n    two\n}");
}

#[test]
fn folding_a_folded_block_again_unfolds_it() {
    let mut document = doc("fn a() {|\n    one\n}");
    document.apply(Command::ToggleFold);
    document.apply(Command::ToggleFold);
    assert!(document.hidden_lines().is_empty());
}

#[test]
fn a_click_beside_a_line_folds_and_unfolds_it() {
    let mut document = doc("a\n  b\nc|");
    document.apply(Command::ToggleFoldAt(0));
    assert_eq!(hidden(&document), [(1, 2)]);
    document.apply(Command::ToggleFoldAt(0));
    assert!(document.hidden_lines().is_empty());
}

#[test]
fn a_line_that_starts_no_block_does_not_fold() {
    let mut document = doc("a\nb|");
    assert!(!document.apply(Command::ToggleFoldAt(1)));
    assert!(document.folds().is_empty());
}

#[test]
fn a_cursor_placed_in_a_folded_block_unfolds_it() {
    let mut document = doc("a|\n  b\nc");
    document.apply(Command::ToggleFold);
    document.apply(Command::PlaceCursor {
        line: 1,
        column: 1,
        extend: false,
    });
    assert!(document.hidden_lines().is_empty());
}

#[test]
fn up_and_down_step_over_folded_lines() {
    let mut document = doc("a|\n  b\n  c\nd");
    document.apply(Command::ToggleFold);
    document.apply(Command::Move {
        motion: Motion::Down,
        extend: false,
    });
    assert_eq!(render(&document), "a\n  b\n  c\nd|");
    document.apply(Command::Move {
        motion: Motion::Up,
        extend: false,
    });
    assert_eq!(render(&document), "a|\n  b\n  c\nd");
    assert_eq!(hidden(&document), [(1, 3)]);
}

#[test]
fn down_from_a_fold_at_the_end_goes_to_the_end_of_its_line() {
    let mut document = doc("|a\n  b");
    document.apply(Command::ToggleFold);
    document.apply(Command::Move {
        motion: Motion::Down,
        extend: false,
    });
    assert_eq!(render(&document), "a|\n  b");
    assert_eq!(hidden(&document), [(1, 2)]);
}

#[test]
fn folds_move_with_lines_inserted_above() {
    let mut document = doc("|x\na\n  b\nc");
    document.apply(Command::ToggleFoldAt(1));
    document.apply(Command::Newline);
    assert_eq!(document.folds().iter().copied().collect::<Vec<_>>(), [2]);
    assert_eq!(hidden(&document), [(3, 4)]);
}

#[test]
fn a_fold_whose_block_is_gone_is_dropped() {
    let mut document = doc("[a\n  b\nc|");
    document.apply(Command::ToggleFoldAt(0));
    document.apply(Command::InsertText("x".into()));
    assert!(document.folds().is_empty());
}

#[test]
fn folded_blocks_inside_a_folded_block_hide_nothing_more() {
    let mut document = doc("a\n  b\n    c\n  d\ne|");
    document.apply(Command::ToggleFoldAt(1));
    document.apply(Command::ToggleFoldAt(0));
    assert_eq!(hidden(&document), [(1, 4)]);
    document.apply(Command::ToggleFoldAt(0));
    assert_eq!(hidden(&document), [(2, 3)]);
}

#[test]
fn fold_all_folds_every_block_and_unfold_all_opens_them() {
    let mut document = doc(&format!("|{CODE}"));
    document.apply(Command::FoldAll);
    assert_eq!(hidden(&document), [(1, 3), (5, 6)]);
    document.apply(Command::UnfoldAll);
    assert!(document.hidden_lines().is_empty());
    assert!(document.folds().is_empty());
}

#[test]
fn fold_all_moves_hidden_cursors_to_the_first_line_of_their_block() {
    let mut document = doc("a\n  b\n    c|\nd");
    document.apply(Command::FoldAll);
    assert_eq!(render(&document), "a|\n  b\n    c\nd");
    assert_eq!(hidden(&document), [(1, 3)]);
}

#[test]
fn folding_changes_neither_the_text_nor_the_undo_history() {
    let mut document = doc("a|\n  b");
    document.apply(Command::ToggleFold);
    assert!(!document.is_dirty());
    assert!(!Command::ToggleFold.changes_text());
    assert!(!Command::FoldAll.changes_text());
}
