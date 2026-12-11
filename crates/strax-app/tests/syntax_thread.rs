//! The syntax thread parses documents in the background and reports spans
//! for the visible lines; tested with the small JSON grammar the core keeps
//! as test data.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use ropey::Rope;
use strax_app::syntax_thread::{Parsed, Report, Request, SyntaxThread};
use strax_core::{Document, Grammars, Highlight, Language, Loaded, Syntax};

const WAIT: Duration = Duration::from_secs(20);

fn start() -> (SyntaxThread, Receiver<Report>) {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../strax-core/testdata/grammars");
    let (sender, receiver) = mpsc::channel();
    let thread = SyntaxThread::start(Grammars::new(vec![folder]), move |report| {
        sender.send(report).is_ok()
    })
    .expect("thread starts");
    (thread, receiver)
}

fn open(thread: &SyntaxThread, key: u64, language: Language, text: &str) {
    assert!(thread.send(Request::Open {
        key,
        language,
        text: Rope::from_str(text),
        text_revision: 0,
        visible: 0..10,
    }));
}

fn next(receiver: &Receiver<Report>) -> Report {
    receiver.recv_timeout(WAIT).expect("a report")
}

fn parsed(receiver: &Receiver<Report>) -> Parsed {
    match next(receiver) {
        Report::Parsed(parsed) => *parsed,
        other => panic!("expected spans, got {other:?}"),
    }
}

fn document(text: &str) -> Document {
    match Document::from_bytes(text.as_bytes()) {
        Loaded::Text(document) => document,
        Loaded::Binary { .. } => panic!("test text looks binary"),
    }
}

#[test]
fn an_opened_document_gets_spans_for_its_visible_lines() {
    let (thread, receiver) = start();
    open(&thread, 1, Language::Json, "{\"a\": 12}\n");
    let parsed = parsed(&receiver);
    assert_eq!(parsed.key, 1);
    let line = &parsed.highlights.lines[0];
    assert_eq!(line.text, "{\"a\": 12}");
    assert!(
        line.spans
            .iter()
            .any(|span| span.highlight == Highlight::Number && span.start == 6)
    );
    assert!(!parsed.tree.is_empty());
}

#[test]
fn edits_reach_the_thread_and_bring_spans_of_the_new_text() {
    let (thread, receiver) = start();
    let mut document = document("[1]");
    document.record_text_changes();
    open(&thread, 7, Language::Json, &document.contents());
    let _ = parsed(&receiver);
    document.apply(strax_core::Command::Move {
        motion: strax_core::Motion::DocumentEnd,
        extend: false,
    });
    document.apply(strax_core::Command::InsertText(" \"x\"".into()));
    assert!(thread.send(Request::Change {
        key: 7,
        changes: document.take_text_changes(),
        text: document.rope(),
        text_revision: document.text_revision(),
    }));
    let parsed = parsed(&receiver);
    assert_eq!(parsed.text_revision, document.text_revision());
    let line = &parsed.highlights.lines[0];
    assert_eq!(line.text, "[1] \"x\"");
    assert!(
        line.spans
            .iter()
            .any(|span| span.highlight == Highlight::String && span.start == 4)
    );
}

#[test]
fn showing_other_lines_brings_their_spans() {
    let (thread, receiver) = start();
    let text = "[\n".to_string() + &"1,\n".repeat(500) + "2]\n";
    open(&thread, 3, Language::Json, &text);
    assert_eq!(parsed(&receiver).highlights.first_line, 0);
    assert!(thread.send(Request::Show {
        key: 3,
        lines: 300..320,
        also: None,
    }));
    let parsed = parsed(&receiver);
    assert!(parsed.highlights.first_line <= 300);
    assert!(parsed.highlights.first_line + parsed.highlights.lines.len() >= 320);
}

#[test]
fn a_second_view_far_away_gets_spans_of_its_own() {
    let (thread, receiver) = start();
    let text = "[\n".to_string() + &"1,\n".repeat(500) + "2]\n";
    open(&thread, 5, Language::Json, &text);
    parsed(&receiver);
    assert!(thread.send(Request::Show {
        key: 5,
        lines: 0..20,
        also: Some(400..420),
    }));
    let highlights = parsed(&receiver).highlights;
    assert_eq!(highlights.first_line, 0);
    let (first, lines) = highlights.also.expect("a second stretch");
    assert!(first <= 400 && first + lines.len() >= 420);
}

#[test]
fn a_second_view_close_by_widens_the_one_stretch() {
    let (thread, receiver) = start();
    let text = "[\n".to_string() + &"1,\n".repeat(500) + "2]\n";
    open(&thread, 6, Language::Json, &text);
    parsed(&receiver);
    assert!(thread.send(Request::Show {
        key: 6,
        lines: 100..120,
        also: Some(130..150),
    }));
    let highlights = parsed(&receiver).highlights;
    assert!(highlights.also.is_none());
    assert!(highlights.first_line <= 100);
    assert!(highlights.first_line + highlights.lines.len() >= 150);
}

#[test]
fn a_language_without_grammar_stays_plain() {
    let (thread, receiver) = start();
    open(&thread, 2, Language::PlainText, "hello");
    assert!(matches!(next(&receiver), Report::Plain { key: 2 }));
}

#[test]
fn a_document_above_the_size_limit_stays_plain() {
    let (thread, receiver) = start();
    let text = "[".to_string() + &"1,".repeat(Syntax::MAX_BYTES / 2) + "1]";
    open(&thread, 4, Language::Json, &text);
    assert!(matches!(next(&receiver), Report::Plain { key: 4 }));
}
