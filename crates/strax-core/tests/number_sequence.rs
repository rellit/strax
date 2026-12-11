//! Number sequences at every cursor (GOAL.md, M23), like the column
//! editor of Notepad++: a start, a step, how often each number repeats,
//! the base and how numbers are padded to the same width.

mod common;

use common::{render, run};
use strax_core::{Command, NumberBase, NumberPadding, NumberSequence};

fn sequence(start: i64, step: i64) -> NumberSequence {
    NumberSequence {
        start,
        step,
        ..NumberSequence::default()
    }
}

#[test]
fn every_cursor_gets_the_next_number() {
    let result = run("a|\nb|\nc|", [Command::InsertNumbers(sequence(1, 1))]);
    assert_eq!(result, "a1|\nb2|\nc3|");
}

#[test]
fn selections_are_replaced_by_their_numbers() {
    let result = run("[x|\n[y|", [Command::InsertNumbers(sequence(10, 5))]);
    assert_eq!(result, "10|\n15|");
}

#[test]
fn numbers_follow_the_cursors_in_document_order() {
    let mut document = common::doc("a|\nb|\nc|");
    // The primary cursor is the last one added, not the first in the text.
    document.apply(Command::AddCursorAbove);
    document.apply(Command::InsertNumbers(sequence(1, 1)));
    assert_eq!(document.contents(), "a1\nb2\nc3");
}

#[test]
fn a_negative_step_counts_down() {
    let numbers = sequence(2, -1).numbers(4);
    assert_eq!(numbers, ["2", "1", "0", "-1"]);
}

#[test]
fn each_number_can_repeat() {
    let numbers = NumberSequence {
        repeat: 2,
        ..sequence(1, 1)
    }
    .numbers(5);
    assert_eq!(numbers, ["1", "1", "2", "2", "3"]);
}

#[test]
fn zeros_pad_every_number_to_the_widest() {
    let numbers = NumberSequence {
        padding: NumberPadding::Zeros,
        ..sequence(8, 1)
    }
    .numbers(3);
    assert_eq!(numbers, ["08", "09", "10"]);
}

#[test]
fn spaces_pad_on_the_left_so_numbers_align_on_the_right() {
    let numbers = NumberSequence {
        padding: NumberPadding::Spaces,
        ..sequence(99, 1)
    }
    .numbers(2);
    assert_eq!(numbers, [" 99", "100"]);
}

#[test]
fn the_sign_stays_in_front_of_padding_zeros() {
    let numbers = NumberSequence {
        padding: NumberPadding::Zeros,
        ..sequence(-1, 10)
    }
    .numbers(2);
    assert_eq!(numbers, ["-1", "09"]);
}

#[test]
fn hexadecimal_octal_and_binary_numbers_are_written_in_their_base() {
    let in_base = |base| {
        NumberSequence {
            base,
            ..sequence(9, 1)
        }
        .numbers(2)
    };
    assert_eq!(in_base(NumberBase::Hexadecimal), ["9", "A"]);
    assert_eq!(in_base(NumberBase::Octal), ["11", "12"]);
    assert_eq!(in_base(NumberBase::Binary), ["1001", "1010"]);
}

#[test]
fn a_sequence_that_leaves_the_range_of_numbers_stops_growing() {
    let numbers = sequence(i64::MAX - 1, 1).numbers(3);
    assert_eq!(
        numbers,
        [
            (i64::MAX - 1).to_string(),
            i64::MAX.to_string(),
            i64::MAX.to_string()
        ]
    );
}

#[test]
fn inserting_numbers_is_one_undo_step() {
    let mut document = common::doc("|\n|");
    document.apply(Command::InsertNumbers(sequence(1, 1)));
    document.apply(Command::Undo);
    assert_eq!(render(&document), "|\n|");
}
