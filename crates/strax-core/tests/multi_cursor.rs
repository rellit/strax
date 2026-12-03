//! Several cursors, copy and paste like VS Code (docs/KONZEPT-LANG.md,
//! "Mehrfachcursor, Kopieren und Einfügen wie in VS Code"). One test per row
//! of the key table, then the behaviour rules.

mod common;

use common::{doc, render, run, typed};
use strax_core::{Command, Motion, Paste};

fn mv(motion: Motion) -> Command {
    Command::Move {
        motion,
        extend: false,
    }
}

fn extend(motion: Motion) -> Command {
    Command::Move {
        motion,
        extend: true,
    }
}

// Key table ------------------------------------------------------------------

#[test]
fn alt_click_adds_a_cursor() {
    let result = run("ab|c\ndef", [Command::ToggleCursor { line: 1, column: 1 }]);
    assert_eq!(result, "ab|c\nd|ef");
}

#[test]
fn alt_click_on_a_cursor_removes_it() {
    let result = run("ab|c\nd|ef", [Command::ToggleCursor { line: 0, column: 2 }]);
    assert_eq!(result, "abc\nd|ef");
}

#[test]
fn alt_click_never_removes_the_last_cursor() {
    let result = run("ab|c", [Command::ToggleCursor { line: 0, column: 2 }]);
    assert_eq!(result, "ab|c");
}

#[test]
fn a_cursor_is_added_below_in_the_same_column() {
    let result = run(
        "ab|cd\nx\nefgh",
        [Command::AddCursorBelow, Command::AddCursorBelow],
    );
    assert_eq!(result, "ab|cd\nx|\nef|gh");
}

#[test]
fn a_cursor_is_added_above() {
    let result = run("abcd\nab|cd", [Command::AddCursorAbove]);
    assert_eq!(result, "ab|cd\nab|cd");
}

#[test]
fn ctrl_d_without_selection_selects_the_word() {
    let result = run("foo b|ar bar", [Command::AddNextOccurrence]);
    assert_eq!(result, "foo [bar| bar");
}

#[test]
fn ctrl_d_adds_the_next_occurrence() {
    let result = run(
        "foo b|ar xbarx bar",
        [Command::AddNextOccurrence, Command::AddNextOccurrence],
    );
    // A word found without a selection matches whole words only.
    assert_eq!(result, "foo [bar| xbarx [bar|");
}

#[test]
fn ctrl_d_with_a_selection_matches_inside_words() {
    let result = run("[bar| xbarx", [Command::AddNextOccurrence]);
    assert_eq!(result, "[bar| x[bar|x");
}

#[test]
fn ctrl_d_wraps_around_to_the_start() {
    let result = run("ab x [ab|", [Command::AddNextOccurrence]);
    assert_eq!(result, "[ab| x [ab|");
}

#[test]
fn ctrl_k_ctrl_d_skips_the_last_occurrence() {
    let result = run(
        "[ab| ab ab",
        [Command::AddNextOccurrence, Command::SkipOccurrence],
    );
    assert_eq!(result, "[ab| ab [ab|");
}

#[test]
fn ctrl_shift_l_selects_all_occurrences() {
    let result = run("x a|b ab yab ab", [Command::SelectAllOccurrences]);
    assert_eq!(result, "x [ab| [ab| yab [ab|");
}

#[test]
fn shift_alt_i_puts_a_cursor_at_each_line_end() {
    let result = run("a[bc\ndef\ngh|i", [Command::CursorsAtLineEnds]);
    assert_eq!(result, "abc|\ndef|\nghi|");
}

#[test]
fn column_selection_spans_the_lines_between() {
    let result = run(
        "abcdef\na\nabc\nabcdef",
        [Command::ColumnSelect {
            anchor: (0, 2),
            head: (3, 4),
        }],
    );
    // A line shorter than the column gets a cursor at its end.
    assert_eq!(result, "ab[cd|ef\na|\nab[c|\nab[cd|ef");
}

#[test]
fn column_selection_follows_tab_stops() {
    let result = run(
        "\tx\n    y",
        [Command::ColumnSelect {
            anchor: (0, 4),
            head: (1, 5),
        }],
    );
    assert_eq!(result, "\t[x|\n    [y|");
}

#[test]
fn ctrl_u_takes_back_the_last_cursor_step() {
    let result = run(
        "ab ab ab|",
        [
            Command::AddNextOccurrence,
            Command::AddNextOccurrence,
            Command::AddNextOccurrence,
            Command::UndoCursor,
        ],
    );
    assert_eq!(result, "[ab| ab [ab|");
}

#[test]
fn escape_returns_to_the_primary_cursor() {
    let mut document = doc("a|b\nc|d");
    document.apply(Command::ToggleCursor { line: 0, column: 0 });
    document.apply(Command::SingleCursor);
    assert_eq!(render(&document), "|ab\ncd");
}

#[test]
fn escape_with_one_selection_clears_it() {
    let result = run("[ab|c", [Command::SingleCursor]);
    assert_eq!(result, "ab|c");
}

// Behaviour ------------------------------------------------------------------

#[test]
fn typing_works_at_every_cursor() {
    let result = run("|a\n|b\n|c", typed("x-"));
    assert_eq!(result, "x-|a\nx-|b\nx-|c");
}

#[test]
fn backspace_works_at_every_cursor() {
    let result = run("ab|\ncd|", [Command::Backspace]);
    assert_eq!(result, "a|\nc|");
}

#[test]
fn enter_keeps_the_indentation_at_every_cursor() {
    let result = run("  a|\n    b|", [Command::Newline]);
    assert_eq!(result, "  a\n  |\n    b\n    |");
}

#[test]
fn word_jumps_move_every_cursor() {
    let result = run(
        "|foo bar\n|baz.qux",
        [mv(Motion::WordRight), mv(Motion::WordRight)],
    );
    assert_eq!(result, "foo bar|\nbaz.|qux");
}

#[test]
fn word_jumps_left_stop_at_word_starts() {
    let result = run("foo bar|", [mv(Motion::WordLeft)]);
    assert_eq!(result, "foo |bar");
}

#[test]
fn a_word_jump_at_the_line_end_goes_to_the_next_line() {
    let result = run("ab|\ncd", [mv(Motion::WordRight)]);
    assert_eq!(result, "ab\n|cd");
}

#[test]
fn deleting_a_word_works_at_every_cursor() {
    let result = run("foo bar|\nbaz qux|", [Command::DeleteWordBackward]);
    assert_eq!(result, "foo |\nbaz |");
}

#[test]
fn extending_works_at_every_cursor() {
    let result = run("|ab\n|cd", [extend(Motion::LineEnd)]);
    assert_eq!(result, "[ab|\n[cd|");
}

#[test]
fn home_and_end_move_every_cursor() {
    let result = run("  a|b\n c|d", [mv(Motion::LineStart)]);
    assert_eq!(result, "  |ab\n |cd");
}

#[test]
fn indenting_works_for_every_selection() {
    let mut document = doc("[a\nb|\nc\n[d|");
    document.set_indentation(strax_core::Indentation::Spaces(2));
    document.apply(Command::Indent);
    assert_eq!(render(&document), "  [a\n  b|\nc\n  [d|");
    document.apply(Command::Outdent);
    assert_eq!(render(&document), "[a\nb|\nc\n[d|");
}

#[test]
fn tab_inserts_spaces_to_the_next_tab_stop() {
    let mut document = doc("a|\nabc|");
    document.set_indentation(strax_core::Indentation::Spaces(4));
    document.apply(Command::Tab);
    assert_eq!(render(&document), "a   |\nabc |");
}

#[test]
fn tab_with_a_multi_line_selection_indents() {
    let mut document = doc("[a\nb|");
    document.set_indentation(strax_core::Indentation::Tabs(4));
    document.apply(Command::Tab);
    assert_eq!(render(&document), "\t[a\n\tb|");
}

#[test]
fn overlapping_selections_merge() {
    let result = run("[ab|c\na[bc|", [extend(Motion::DocumentStart)]);
    assert_eq!(result, "|abc\na]bc");
}

#[test]
fn cursors_that_meet_merge() {
    let result = run("a|b|c", [mv(Motion::LineEnd)]);
    assert_eq!(result, "abc|");
}

#[test]
fn one_key_press_at_many_cursors_is_one_undo_step() {
    let mut document = doc("|a\n|b\n|c");
    document.apply(Command::InsertText("x".into()));
    document.apply(Command::Undo);
    assert_eq!(render(&document), "|a\n|b\n|c");
    assert!(!document.is_dirty());
}

#[test]
fn undo_restores_the_cursors() {
    let mut document = doc("a|b\nc|d");
    document.apply(Command::Backspace);
    document.apply(Command::SingleCursor);
    document.apply(Command::Undo);
    assert_eq!(render(&document), "a|b\nc|d");
}

// Copy and paste ---------------------------------------------------------------

fn paste(text: &str) -> Command {
    Command::Paste(Paste {
        text: text.into(),
        parts: None,
        whole_lines: false,
    })
}

#[test]
fn copying_several_selections_joins_them_by_lines() {
    let document = doc("[a|b [c|d\n[e|f");
    let copied = document.copy();
    assert_eq!(copied.text, "a\nc\ne");
    assert_eq!(copied.parts, vec!["a", "c", "e"]);
    assert!(!copied.whole_lines);
}

#[test]
fn three_copied_parts_go_one_to_each_of_three_cursors() {
    let copied = doc("[a|b [c|d [e|f").copy();
    let mut document = doc("1|\n2|\n3|");
    document.apply(Command::Paste(copied.into()));
    assert_eq!(render(&document), "1a|\n2c|\n3e|");
}

#[test]
fn three_copied_parts_go_whole_to_each_of_two_cursors() {
    let copied = doc("[a|b [c|d [e|f").copy();
    let mut document = doc("1|\n2|");
    document.apply(Command::Paste(copied.into()));
    assert_eq!(render(&document), "1a\nc\ne|\n2a\nc\ne|");
}

#[test]
fn three_lines_from_another_program_are_distributed_to_three_cursors() {
    let result = run("1|\n2|\n3|", [paste("x\ny\nz")]);
    assert_eq!(result, "1x|\n2y|\n3z|");
}

#[test]
fn text_from_another_program_goes_whole_to_a_single_cursor() {
    let result = run("1|", [paste("x\ny")]);
    assert_eq!(result, "1x\ny|");
}

#[test]
fn copying_without_selection_takes_the_whole_line() {
    let document = doc("ab\nc|d\nef");
    let copied = document.copy();
    assert_eq!(copied.text, "cd\n");
    assert!(copied.whole_lines);
}

#[test]
fn a_whole_copied_line_is_pasted_above_the_cursor_line() {
    let copied = doc("ab\nc|d").copy();
    let mut document = doc("xy|z");
    document.apply(Command::Paste(copied.into()));
    assert_eq!(render(&document), "cd\nxy|z");
}

#[test]
fn cutting_without_selection_removes_the_whole_line() {
    let result = run("ab\nc|d\nef", [Command::Cut]);
    assert_eq!(result, "ab\n|ef");
}

#[test]
fn cutting_the_last_line_removes_the_line_break_before_it() {
    let result = run("ab\nc|d", [Command::Cut]);
    assert_eq!(result, "ab|");
}

#[test]
fn pasted_line_endings_follow_the_document() {
    let result = run("a\nb|", [paste("x\r\ny\rz")]);
    assert_eq!(result, "a\nbx\ny\nz|");
}

#[test]
fn a_paste_is_one_undo_step() {
    let mut document = doc("1|\n2|");
    document.apply(paste("abc"));
    document.apply(Command::Undo);
    assert_eq!(render(&document), "1|\n2|");
}

#[test]
fn select_all_selects_the_whole_document() {
    let result = run("a|b\ncd", [Command::SelectAll]);
    assert_eq!(result, "[ab\ncd|");
}

// Measurement ------------------------------------------------------------------

/// docs/KONZEPT-LANG.md: 10 000 cursors (Ctrl+Shift+L), type one character.
/// Run with `cargo test --release -p strax-core --test multi_cursor -- --ignored --nocapture`.
#[test]
#[ignore = "measurement; run in release mode"]
fn typing_at_ten_thousand_cursors_is_fast() {
    use std::time::{Duration, Instant};

    let text: String = (0..10_000)
        .map(|line| format!("item {line} = value;\n"))
        .collect();
    let mut timings: Vec<Duration> = Vec::new();
    for _ in 0..21 {
        let mut document = common::doc(&format!("|{text}"));
        document.apply(Command::SelectAllOccurrences);
        assert_eq!(document.selections().len(), 10_000);
        let start = Instant::now();
        document.apply(Command::InsertText("x".into()));
        timings.push(start.elapsed());
        assert!(document.contents().starts_with("x 0 = value;"));
    }
    timings.sort();
    let select_start = Instant::now();
    let mut document = common::doc(&format!("|{text}"));
    document.apply(Command::SelectAllOccurrences);
    let select = select_start.elapsed();
    println!(
        "10 000 cursors: typing one char median {:?}, max {:?}; selecting all occurrences {:?}",
        timings[timings.len() / 2],
        timings[timings.len() - 1],
        select
    );
}
