//! The syntax thread: one thread parses every open document with one
//! [`SyntaxParser`], so each grammar is loaded once, and sends back the
//! highlight spans of the visible lines and the syntax tree for typing
//! rules. The UI thread only sends text changes and visible line ranges; it
//! never parses and never waits for the thread.
//!
//! Requests are handled in batches: the thread takes everything that has
//! arrived, applies it, and only then parses and highlights each document
//! that changed, so a burst of keystrokes costs one parse.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use ropey::Rope;
use strax_core::{
    CustomHighlighter, GrammarError, Grammars, HighlightSpan, Language, Syntax, SyntaxError,
    SyntaxParser, SyntaxTree, TextChanges,
};

use crate::highlights::{HighlightedLine, Highlights};

/// Identifies a document for the syntax thread; the application numbers
/// its documents.
pub type DocumentKey = u64;

/// Lines highlighted above and below the visible ones, so that scrolling a
/// little shows colours at once.
const MARGIN_LINES: usize = 40;

/// What the application tells the syntax thread.
#[derive(Debug)]
pub enum Request {
    /// A document to parse, or a new start for one (other language, text
    /// replaced). `text` is the text at `text_revision`.
    Open {
        key: DocumentKey,
        language: Language,
        text: Rope,
        text_revision: u64,
        visible: Range<usize>,
    },
    /// The text changed: `changes` lead from the text the thread has to
    /// `text`, which is at `text_revision`.
    Change {
        key: DocumentKey,
        changes: TextChanges,
        text: Rope,
        text_revision: u64,
    },
    /// These lines are on screen now; `also` in a second view of the
    /// document (GOAL.md, M29).
    Show {
        key: DocumentKey,
        lines: Range<usize>,
        also: Option<Range<usize>>,
    },
    /// The document was closed.
    Close { key: DocumentKey },
}

/// The result of parsing a document.
#[derive(Debug)]
pub struct Parsed {
    pub key: DocumentKey,
    /// The text revision the tree and spans belong to.
    pub text_revision: u64,
    pub tree: SyntaxTree,
    /// Spans of the visible lines and a margin around them.
    pub highlights: Highlights,
}

/// What the syntax thread reports.
#[derive(Debug)]
pub enum Report {
    Parsed(Box<Parsed>),
    /// The document gets no colours: its language has no grammar, it is
    /// above the size limit, or its grammar failed to load.
    Plain {
        key: DocumentKey,
    },
    /// Colours of a document in an own language (GOAL.md, M32): read line
    /// by line, without a syntax tree.
    Lexed {
        key: DocumentKey,
        highlights: Highlights,
    },
    /// A grammar could not be loaded or built; the message says which and
    /// why. Reported once per grammar and document.
    Problem {
        key: DocumentKey,
        message: String,
    },
}

/// The handle of the running syntax thread. Dropping it ends the thread
/// once it has finished its current batch.
#[derive(Debug)]
pub struct SyntaxThread {
    requests: Sender<Request>,
}

impl SyntaxThread {
    /// Starts the thread with the grammar registry `grammars`. `deliver`
    /// runs on the syntax thread for every report; when it returns false
    /// (nobody listens any more) the thread ends.
    pub fn start(
        grammars: Grammars,
        deliver: impl FnMut(Report) -> bool + Send + 'static,
    ) -> std::io::Result<Self> {
        let (requests, receiver) = mpsc::channel();
        thread::Builder::new()
            .name("syntax".into())
            .spawn(move || run(grammars, &receiver, deliver))?;
        Ok(Self { requests })
    }

    /// Hands a request to the thread; false if the thread has ended.
    pub fn send(&self, request: Request) -> bool {
        self.requests.send(request).is_ok()
    }
}

/// One document on the syntax thread.
struct Entry {
    language: Language,
    /// `None` without colours (no grammar, too large, failed).
    syntax: Option<Syntax>,
    /// The colours of an own language, which has no grammar.
    custom: Option<CustomHighlighter>,
    text: Rope,
    text_revision: u64,
    visible: Range<usize>,
    /// The lines of a second view of the document.
    also: Option<Range<usize>>,
    /// The text changed since the last parse.
    parse: bool,
    /// The spans must be sent (new text or other visible lines).
    highlight: bool,
}

fn run(grammars: Grammars, requests: &Receiver<Request>, mut deliver: impl FnMut(Report) -> bool) {
    let mut parser = SyntaxParser::new(grammars);
    let mut documents: HashMap<DocumentKey, Entry> = HashMap::new();
    while let Ok(first) = requests.recv() {
        let mut touched = HashSet::new();
        let mut reports = Vec::new();
        for request in std::iter::once(first).chain(requests.try_iter()) {
            if let Some(key) = receive(&mut parser, &mut documents, request, &mut reports) {
                touched.insert(key);
            }
        }
        for key in touched {
            if let Some(entry) = documents.get_mut(&key) {
                update(&mut parser, key, entry, &mut reports);
            }
        }
        for report in reports {
            if !deliver(report) {
                return;
            }
        }
    }
}

/// Applies one request; the document it touched, if any is still open.
fn receive(
    parser: &mut SyntaxParser,
    documents: &mut HashMap<DocumentKey, Entry>,
    request: Request,
    reports: &mut Vec<Report>,
) -> Option<DocumentKey> {
    match request {
        Request::Open {
            key,
            language,
            text,
            text_revision,
            visible,
        } => {
            let syntax = new_syntax(parser, key, language, reports);
            let custom = new_custom(&syntax, language);
            let entry = Entry {
                language,
                syntax,
                custom,
                text,
                text_revision,
                visible,
                also: None,
                parse: true,
                highlight: true,
            };
            documents.insert(key, entry);
            Some(key)
        }
        Request::Change {
            key,
            changes,
            text,
            text_revision,
        } => {
            let entry = documents.get_mut(&key)?;
            match (changes, &mut entry.syntax) {
                (TextChanges::Edits(edits), Some(syntax)) => {
                    for edit in &edits {
                        syntax.edit(&entry.text, edit);
                        edit.apply(&mut entry.text);
                    }
                }
                (TextChanges::Reset, Some(_)) => {
                    // The old tree says nothing about the new text.
                    entry.syntax = new_syntax(parser, key, entry.language, reports);
                }
                (changes, None) => {
                    if let Some(custom) = &mut entry.custom {
                        changed_lines(custom, &entry.text, changes);
                    }
                }
            }
            // The application's text is the truth; the edits only move the
            // tree along.
            entry.text = text;
            entry.text_revision = text_revision;
            entry.parse = true;
            entry.highlight = true;
            Some(key)
        }
        Request::Show { key, lines, also } => {
            let entry = documents.get_mut(&key)?;
            if entry.visible != lines || entry.also != also {
                entry.visible = lines;
                entry.also = also;
                entry.highlight = true;
            }
            Some(key)
        }
        Request::Close { key } => {
            documents.remove(&key);
            None
        }
    }
}

/// Syntax state for a document in `language`, or `None` when it gets no
/// colours (a failed grammar is reported).
fn new_syntax(
    parser: &mut SyntaxParser,
    key: DocumentKey,
    language: Language,
    reports: &mut Vec<Report>,
) -> Option<Syntax> {
    match Syntax::new(parser, language) {
        Ok(syntax) => Some(syntax),
        Err(GrammarError::NotFound { .. }) => None,
        Err(error) => {
            reports.push(Report::Problem {
                key,
                message: error.to_string(),
            });
            None
        }
    }
}

/// The colours of an own language for a document without a grammar.
fn new_custom(syntax: &Option<Syntax>, language: Language) -> Option<CustomHighlighter> {
    if syntax.is_some() {
        return None;
    }
    language.definition().map(CustomHighlighter::new)
}

/// Tells `custom` where `changes` begin in `text`, the text before them.
/// Each change keeps the lines before its start, so the first line any of
/// them touches is the smallest of their start lines.
fn changed_lines(custom: &mut CustomHighlighter, text: &Rope, changes: TextChanges) {
    let first = match changes {
        TextChanges::Edits(edits) => {
            let mut text = text.clone();
            let mut first = usize::MAX;
            for edit in &edits {
                let at = edit.at.min(text.len_chars());
                first = first.min(text.char_to_line(at));
                edit.apply(&mut text);
            }
            first
        }
        TextChanges::Reset => 0,
    };
    custom.changed_from(first);
}

/// Parses the document if its text changed and reports its spans if they
/// are due.
fn update(
    parser: &mut SyntaxParser,
    key: DocumentKey,
    entry: &mut Entry,
    reports: &mut Vec<Report>,
) {
    let (parse, highlight) = (entry.parse, entry.highlight);
    entry.parse = false;
    entry.highlight = false;
    if let Some(custom) = &mut entry.custom {
        if parse || highlight {
            let highlights = highlights(
                |lines| custom.highlight_lines(&entry.text, lines),
                &entry.text,
                entry.text_revision,
                &entry.visible,
                entry.also.as_ref(),
            );
            reports.push(Report::Lexed { key, highlights });
        }
        return;
    }
    let Some(syntax) = &mut entry.syntax else {
        if parse {
            reports.push(Report::Plain { key });
        }
        return;
    };
    if parse {
        match syntax.parse(parser, &entry.text) {
            Ok(()) => {}
            Err(SyntaxError::TooLarge { .. } | SyntaxError::ParseFailed) => {
                entry.syntax = None;
                reports.push(Report::Plain { key });
                return;
            }
        }
        for error in syntax.take_grammar_errors() {
            reports.push(Report::Problem {
                key,
                message: error.to_string(),
            });
        }
    }
    if parse || highlight {
        reports.push(Report::Parsed(Box::new(Parsed {
            key,
            text_revision: entry.text_revision,
            tree: syntax.tree().clone(),
            highlights: highlights(
                |lines| syntax.highlight_lines(&entry.text, lines),
                &entry.text,
                entry.text_revision,
                &entry.visible,
                entry.also.as_ref(),
            ),
        })));
    }
}

/// Spans of the visible lines and [`MARGIN_LINES`] around them, and of
/// the lines of a second view: in one stretch when the two are close.
fn highlights(
    mut spans_of: impl FnMut(Range<usize>) -> Vec<Vec<HighlightSpan>>,
    text: &Rope,
    text_revision: u64,
    visible: &Range<usize>,
    also: Option<&Range<usize>>,
) -> Highlights {
    let len_lines = text.len_lines();
    let with_margin = |visible: &Range<usize>| {
        let first = visible.start.saturating_sub(MARGIN_LINES).min(len_lines);
        let end = visible
            .end
            .saturating_add(MARGIN_LINES)
            .min(len_lines)
            .max(first);
        first..end
    };
    let mut main = with_margin(visible);
    let mut also = also.map(with_margin);
    if let Some(other) = also.clone()
        && other.start <= main.end
        && main.start <= other.end
    {
        main = main.start.min(other.start)..main.end.max(other.end);
        also = None;
    }
    let mut lines_of = |range: Range<usize>| {
        let spans = spans_of(range.clone());
        range
            .zip(spans)
            .map(|(line, spans)| HighlightedLine {
                text: line_text(text, line),
                spans,
            })
            .collect::<Vec<_>>()
    };
    let first_line = main.start;
    let lines = lines_of(main);
    let also = also.map(|range| (range.start, lines_of(range)));
    Highlights {
        text_revision,
        len_lines,
        first_line,
        lines,
        also,
    }
}

/// The text of `line` without its line ending.
fn line_text(text: &Rope, line: usize) -> String {
    let mut content = text.line(line).to_string();
    while content.ends_with(['\n', '\r']) {
        content.pop();
    }
    content
}
