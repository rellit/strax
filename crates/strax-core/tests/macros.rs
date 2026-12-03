//! Recording and playing macros.

mod common;

use common::{doc, render, typed};
use strax_core::{Command, MacroRecorder, Motion};

fn record(commands: Vec<Command>) -> strax_core::Macro {
    let mut recorder = MacroRecorder::default();
    recorder.start();
    for command in &commands {
        recorder.record(command);
    }
    recorder.stop().expect("commands were recorded")
}

#[test]
fn a_macro_replays_the_recorded_commands() {
    let recorded = record(
        [
            vec![Command::Move {
                motion: Motion::LineStart,
                extend: false,
            }],
            typed("- "),
            vec![Command::Move {
                motion: Motion::Down,
                extend: false,
            }],
        ]
        .concat(),
    );
    let mut document = doc("|a\nb\nc");
    document.play_macro(&recorded, 3);
    assert_eq!(document.contents(), "- a\n- b\n- c");
}

#[test]
fn a_macro_plays_at_every_cursor() {
    let recorded = record(typed("x"));
    let mut document = doc("a|\nb|");
    document.play_macro(&recorded, 2);
    assert_eq!(render(&document), "axx|\nbxx|");
}

#[test]
fn a_played_macro_is_one_undo_step() {
    let recorded = record(
        [
            typed("ab"),
            vec![Command::Newline, Command::TrimTrailingWhitespace],
        ]
        .concat(),
    );
    let mut document = doc("x |");
    document.apply(Command::InsertText("y".into()));
    document.play_macro(&recorded, 2);
    assert_eq!(document.contents(), "x yab\nab\n");
    document.apply(Command::Undo);
    assert_eq!(render(&document), "x y|");
    document.apply(Command::Redo);
    assert_eq!(document.contents(), "x yab\nab\n");
}

#[test]
fn undo_and_redo_are_not_recorded() {
    let mut recorder = MacroRecorder::default();
    recorder.start();
    recorder.record(&Command::InsertText("a".into()));
    recorder.record(&Command::Undo);
    let recorded = recorder.stop().unwrap();
    assert_eq!(recorded.commands, vec![Command::InsertText("a".into())]);
    assert!(!recorder.is_recording());
}

#[test]
fn an_empty_recording_is_no_macro() {
    let mut recorder = MacroRecorder::default();
    recorder.start();
    assert_eq!(recorder.stop(), None);
}
