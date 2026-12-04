//! Test notation for text with cursors and selections.
//!
//! `|` is a cursor. A selection is written with its anchor as `[` before the
//! cursor (`[abc|`) or as `]` after it (`|abc]`). Tests describe the state
//! before and after a key sequence in this notation. In marked input a
//! literal bracket is written with a backslash: `\\[x\\]` in Rust source.

#![allow(dead_code)] // Each test file uses a different part of the helpers.

use strax_core::{Command, Document, LineEnding, Loaded, Selection};

/// A document with the text and selections the notation describes. The last
/// selection is primary. The notation writes line breaks as `\n`, so a text
/// without any line break gets LF as well, on every system: otherwise it
/// would take the native CRLF on Windows, and Enter would insert that.
pub fn doc(marked: &str) -> Document {
    let (text, selections) = parse(marked);
    let mut document = match Document::from_bytes(text.as_bytes()) {
        Loaded::Text(document) => document,
        Loaded::Binary { .. } => panic!("test text looks binary"),
    };
    if !text.contains(['\n', '\r']) {
        // Without line breaks in the text this only sets the line ending.
        document.apply(Command::ConvertLineEndings(LineEnding::Lf));
    }
    if !selections.is_empty() {
        document.set_selections(selections);
    }
    document
}

/// Splits marked text into plain text and selections (char indices).
pub fn parse(marked: &str) -> (String, Vec<Selection>) {
    let mut text = String::new();
    let mut selections = Vec::new();
    let mut anchor: Option<usize> = None;
    let mut open_head: Option<usize> = None;
    let mut chars = 0;
    let mut escaped = false;
    for ch in marked.chars() {
        if escaped || (ch == '\\' && !escaped) {
            if escaped {
                text.push(ch);
                chars += 1;
            }
            escaped = !escaped;
            continue;
        }
        match ch {
            '[' => anchor = Some(chars),
            '|' => {
                if let Some(head) = open_head.take() {
                    selections.push(Selection::cursor(head));
                }
                match anchor.take() {
                    Some(anchor) => selections.push(Selection {
                        anchor,
                        head: chars,
                        goal_column: None,
                    }),
                    None => open_head = Some(chars),
                }
            }
            ']' => {
                let head = open_head.take().expect("']' needs a '|' before it");
                selections.push(Selection {
                    anchor: chars,
                    head,
                    goal_column: None,
                });
            }
            _ => {
                text.push(ch);
                chars += 1;
            }
        }
    }
    if let Some(head) = open_head {
        selections.push(Selection::cursor(head));
    }
    (text, selections)
}

/// The document's text with its selections in the notation.
pub fn render(document: &Document) -> String {
    let text = document.contents();
    let mut marks: Vec<(usize, char)> = Vec::new();
    for selection in document.selections().iter() {
        if selection.is_empty() {
            marks.push((selection.head, '|'));
        } else if selection.anchor < selection.head {
            marks.push((selection.anchor, '['));
            marks.push((selection.head, '|'));
        } else {
            marks.push((selection.head, '|'));
            marks.push((selection.anchor, ']'));
        }
    }
    marks.sort_by_key(|&(at, mark)| (at, mark != ']'));
    let mut out = String::new();
    let mut marks = marks.into_iter().peekable();
    for (index, ch) in text.chars().enumerate() {
        while let Some(&(at, mark)) = marks.peek() {
            if at != index {
                break;
            }
            out.push(mark);
            marks.next();
        }
        out.push(ch);
    }
    for (_, mark) in marks {
        out.push(mark);
    }
    out
}

/// Runs commands and returns the result in the notation.
pub fn run(marked: &str, commands: impl IntoIterator<Item = Command>) -> String {
    let mut document = doc(marked);
    for command in commands {
        document.apply(command);
    }
    render(&document)
}

/// Types text character by character, like a person.
pub fn typed(text: &str) -> Vec<Command> {
    text.chars()
        .map(|ch| Command::InsertText(ch.to_string()))
        .collect()
}
