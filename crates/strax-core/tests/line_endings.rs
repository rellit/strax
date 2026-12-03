//! Line endings: counting, converting, pasting.

mod common;

use std::fs;

use common::{doc, render};
use strax_core::{Command, Document, LineEnding, LineEndingStats, Loaded, Paste};

fn from_bytes(bytes: &[u8]) -> Document {
    match Document::from_bytes(bytes) {
        Loaded::Text(document) => document,
        Loaded::Binary { .. } => panic!("detected as binary"),
    }
}

fn stats(lf: usize, crlf: usize, cr: usize) -> LineEndingStats {
    LineEndingStats { lf, crlf, cr }
}

#[test]
fn a_file_with_lf_and_crlf_is_mixed_with_the_right_counts() {
    let document = from_bytes(b"a\nb\r\nc\nd\n");
    assert_eq!(document.line_ending_stats(), stats(3, 1, 0));
    assert!(document.line_ending_stats().is_mixed());
}

#[test]
fn counts_follow_typing_and_undo() {
    let mut document = doc("a|b\nc");
    document.apply(Command::Newline);
    assert_eq!(document.line_ending_stats(), stats(2, 0, 0));
    document.apply(Command::Undo);
    assert_eq!(document.line_ending_stats(), stats(1, 0, 0));
}

#[test]
fn counts_see_a_crlf_formed_or_split_by_an_edit() {
    // Deleting the "x" between CR and LF joins them into one CRLF.
    let mut document = from_bytes(b"a\rx\nb");
    assert_eq!(document.line_ending_stats(), stats(1, 0, 1));
    document.set_selections(vec![strax_core::Selection {
        anchor: 2,
        head: 3,
        goal_column: None,
    }]);
    document.apply(Command::Delete);
    assert_eq!(document.contents(), "a\r\nb");
    assert_eq!(document.line_ending_stats(), stats(0, 1, 0));

    // Typing between CR and LF splits them again.
    document.set_selections(vec![strax_core::Selection::cursor(2)]);
    document.apply(Command::InsertText("y".into()));
    assert_eq!(document.contents(), "a\ry\nb");
    assert_eq!(document.line_ending_stats(), stats(1, 0, 1));
}

#[test]
fn crlf_to_lf_and_back_gives_the_original_bytes() {
    let original = b"eins\r\nzwei\r\ndrei\r\n".to_vec();
    let mut document = from_bytes(&original);
    assert!(document.apply(Command::ConvertLineEndings(LineEnding::Lf)));
    assert_eq!(document.to_bytes().unwrap(), b"eins\nzwei\ndrei\n");
    assert_eq!(document.line_ending(), LineEnding::Lf);
    assert!(document.is_dirty());

    assert!(document.apply(Command::ConvertLineEndings(LineEnding::CrLf)));
    assert_eq!(document.to_bytes().unwrap(), original);
}

#[test]
fn one_undo_restores_the_state_before_a_conversion() {
    let original = b"a\nb\r\nc\rd".to_vec();
    let mut document = from_bytes(&original);
    let line_ending = document.line_ending();
    document.apply(Command::ConvertLineEndings(LineEnding::CrLf));
    assert_eq!(document.to_bytes().unwrap(), b"a\r\nb\r\nc\r\nd");
    assert_eq!(document.line_ending_stats(), stats(0, 3, 0));

    assert!(document.apply(Command::Undo));
    assert_eq!(document.to_bytes().unwrap(), original);
    assert_eq!(document.line_ending(), line_ending);
    assert_eq!(document.line_ending_stats(), stats(1, 1, 1));
    assert!(!document.is_dirty());

    assert!(document.apply(Command::Redo));
    assert_eq!(document.to_bytes().unwrap(), b"a\r\nb\r\nc\r\nd");
    assert_eq!(document.line_ending(), LineEnding::CrLf);
}

#[test]
fn a_crlf_split_across_rope_chunks_converts_as_one_break() {
    // Long lines make the rope use several chunks; some chunk boundaries fall
    // on line breaks.
    let line = "x".repeat(997);
    let text: String = (0..400).map(|_| format!("{line}\r\n")).collect();
    let mut document = from_bytes(text.as_bytes());
    document.apply(Command::ConvertLineEndings(LineEnding::Lf));
    assert_eq!(document.contents(), text.replace("\r\n", "\n"));
    assert_eq!(document.line_ending_stats(), stats(400, 0, 0));
}

#[test]
fn cursors_keep_their_line_and_column_through_a_conversion() {
    let mut document = from_bytes(b"ab\r\ncd\r\nef");
    document.set_selections(vec![strax_core::Selection {
        anchor: 5,
        head: 9,
        goal_column: None,
    }]);
    document.apply(Command::ConvertLineEndings(LineEnding::Lf));
    assert_eq!(render(&document), "ab\nc[d\ne|f");
}

#[test]
fn converting_to_the_line_ending_the_file_has_changes_nothing() {
    let mut document = from_bytes(b"a\nb\n");
    assert!(!document.apply(Command::ConvertLineEndings(LineEnding::Lf)));
    assert!(!document.is_dirty());
}

#[test]
fn the_first_line_with_another_ending_is_found() {
    let document = from_bytes(b"a\nb\nc\r\nd\n");
    assert_eq!(document.first_deviating_line(), Some(2));
    let uniform = from_bytes(b"a\nb\n");
    assert_eq!(uniform.first_deviating_line(), None);
}

#[test]
fn pasting_crlf_text_into_an_lf_file_gives_only_lf() {
    let mut document = from_bytes(b"a\nb");
    document.apply(Command::Paste(Paste {
        text: "x\r\ny\r\n".into(),
        parts: None,
        whole_lines: false,
    }));
    assert_eq!(document.contents(), "x\ny\na\nb");
    assert_eq!(document.line_ending_stats(), stats(3, 0, 0));
}

/// The concept asks for under one second (release build):
/// `cargo test --release -p strax-core --test line_endings -- --ignored --nocapture`
#[test]
#[ignore = "large file; run in release mode"]
fn converting_a_100_mb_file_takes_under_a_second() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("big.log");
    strax_testdata::write_log(&path, 100 * 1024 * 1024).unwrap();
    let mut document = match Document::open(&path).unwrap() {
        Loaded::Text(document) => document,
        Loaded::Binary { .. } => panic!("binary"),
    };
    let lines = document.len_lines();
    let mut timings = Vec::new();
    for target in [LineEnding::CrLf, LineEnding::Lf, LineEnding::CrLf] {
        let start = std::time::Instant::now();
        document.apply(Command::ConvertLineEndings(target));
        timings.push(start.elapsed());
    }
    let start = std::time::Instant::now();
    document.apply(Command::Undo);
    let undo = start.elapsed();
    eprintln!("100 MB, {lines} lines: conversions {timings:?}, undo {undo:?}");
    assert_eq!(document.line_ending_stats().lf, lines - 1);
    for elapsed in timings {
        assert!(elapsed.as_secs_f64() < 1.0, "took {elapsed:?}");
    }
    let saved = dir.path().join("saved.log");
    document.save_as(&saved).unwrap();
    assert_eq!(
        fs::metadata(&saved).unwrap().len(),
        fs::metadata(&path).unwrap().len()
    );
}
