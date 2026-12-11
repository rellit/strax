//! Cursors moved to places the view works out, such as the rows of
//! wrapped lines (GOAL.md, M27): the core does not know the rows.

mod common;

use common::{doc, render};
use strax_core::Command;

#[test]
fn every_cursor_moves_to_its_place_in_the_order_of_the_text() {
    let mut document = doc("a|bc\nd|ef");
    document.apply(Command::SetHeads {
        heads: vec![(0, 3), (1, 0)],
        extend: false,
    });
    assert_eq!(render(&document), "abc|\n|def");
}

#[test]
fn extending_keeps_the_anchors() {
    let mut document = doc("a|bc");
    document.apply(Command::SetHeads {
        heads: vec![(0, 3)],
        extend: true,
    });
    assert_eq!(render(&document), "a[bc|");
}

#[test]
fn places_beyond_the_text_are_clamped() {
    let mut document = doc("a|bc");
    document.apply(Command::SetHeads {
        heads: vec![(5, 9)],
        extend: false,
    });
    assert_eq!(render(&document), "abc|");
}

#[test]
fn a_list_of_another_length_changes_nothing() {
    let mut document = doc("a|b|c");
    assert!(!document.apply(Command::SetHeads {
        heads: vec![(0, 0)],
        extend: false,
    }));
    assert!(
        !Command::SetHeads {
            heads: Vec::new(),
            extend: false
        }
        .changes_text()
    );
}
