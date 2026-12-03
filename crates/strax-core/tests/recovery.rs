//! Recovery copies: a snapshot of the text for writing in the background, and
//! unsaved text restored from such a copy (hot exit, crash recovery).

use strax_core::{Command, Document, LineEnding, Loaded};

fn doc(text: &str) -> Document {
    match Document::from_bytes(text.as_bytes()) {
        Loaded::Text(document) => document,
        Loaded::Binary { .. } => panic!("test text looks binary"),
    }
}

fn snapshot_text(document: &Document) -> String {
    document.text_snapshot().chunks().collect()
}

#[test]
fn a_snapshot_keeps_the_text_of_its_moment() {
    let mut document = doc("one\ntwo");
    let snapshot = document.text_snapshot();
    document.apply(Command::InsertText("zero ".into()));
    let then: String = snapshot.chunks().collect();
    assert_eq!(then, "one\ntwo");
    assert_eq!(snapshot.len_bytes(), 7);
    assert_eq!(snapshot_text(&document), "zero one\ntwo");
}

#[test]
fn a_snapshot_can_be_read_on_another_thread() {
    let document = doc(&"line\n".repeat(10_000));
    let snapshot = document.text_snapshot();
    let length = std::thread::spawn(move || snapshot.chunks().map(str::len).sum::<usize>())
        .join()
        .expect("thread");
    assert_eq!(length, 50_000);
}

#[test]
fn restored_text_counts_as_unsaved() {
    let mut document = doc("saved\n");
    assert!(document.restore_unsaved_text("unsaved\n"));
    assert_eq!(document.contents(), "unsaved\n");
    assert!(document.is_dirty());
}

#[test]
fn undo_after_restoring_returns_to_the_loaded_text() {
    let mut document = doc("saved\n");
    document.restore_unsaved_text("unsaved\n");
    document.apply(Command::Undo);
    assert_eq!(document.contents(), "saved\n");
    assert!(!document.is_dirty());
}

#[test]
fn restoring_keeps_mixed_line_endings_exactly() {
    let mut document = doc("a\nb\n");
    document.restore_unsaved_text("x\r\ny\nz\r");
    assert_eq!(document.contents(), "x\r\ny\nz\r");
    let stats = document.line_ending_stats();
    assert_eq!((stats.lf, stats.crlf, stats.cr), (1, 1, 1));
    assert_eq!(
        document.line_ending(),
        LineEnding::Lf,
        "new lines keep the file's ending"
    );
}

#[test]
fn restoring_the_same_text_changes_nothing() {
    let mut document = doc("same");
    assert!(!document.restore_unsaved_text("same"));
    assert!(!document.is_dirty());
}

#[test]
fn restoring_puts_the_cursor_at_the_start() {
    let mut document = doc("abc");
    document.apply(Command::Move {
        motion: strax_core::Motion::DocumentEnd,
        extend: false,
    });
    document.restore_unsaved_text("a single (");
    assert_eq!(document.cursor_line_col(), (0, 0));
    assert_eq!(document.contents(), "a single (", "no typing rules apply");
}
