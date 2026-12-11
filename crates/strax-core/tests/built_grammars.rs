//! Checks a folder of grammars built by `cargo xtask build-grammars`: every
//! grammar loads, its queries compile, and every language highlights a
//! comment, all languages with one parser and so in one store, as on the
//! syntax thread. Needs the built folder, named by `STRAX_GRAMMARS`, so it
//! is ignored by default:
//!
//! ```text
//! cargo xtask build-grammars
//! STRAX_GRAMMARS=target/grammars cargo test -p strax-core --test built_grammars -- --ignored
//! ```
//!
//! With `STRAX_GRAMMARS` set, the syntax unit tests run on the built
//! grammars as well (`cargo test -p strax-core --lib syntax`).

use std::path::PathBuf;

use ropey::Rope;
use strax_core::{Grammars, Highlight, Language, Syntax, SyntaxParser};

/// A line with a comment saying `note`, and the highlight of that word.
fn sample(language: Language) -> (String, Highlight) {
    match language {
        Language::Json => ("{\"note\": 1}\n".into(), Highlight::Property),
        // A patch has no comments; an added line is painted as a string.
        Language::Diff => ("+note\n".into(), Highlight::String),
        // Outside `<?php` everything is HTML text.
        Language::Php => ("<?php // note\n".into(), Highlight::Comment),
        _ => {
            let tokens = language.comment_tokens();
            let text = match (tokens.line, tokens.block) {
                (Some(line), _) => format!("{line} note\n"),
                (None, Some((open, close))) => format!("{open} note {close}\n"),
                (None, None) => panic!("{language:?} has no comment tokens"),
            };
            (text, Highlight::Comment)
        }
    }
}

#[test]
#[ignore = "needs grammars built by `cargo xtask build-grammars`, named by STRAX_GRAMMARS"]
fn every_built_grammar_loads_and_highlights_a_sample() {
    let dir = std::env::var_os("STRAX_GRAMMARS").expect("STRAX_GRAMMARS names the grammar folder");
    let grammars = Grammars::new(vec![PathBuf::from(dir)]);
    let ids = grammars.ids();
    assert_eq!(ids.len(), 36, "{ids:?}");
    for id in &ids {
        if let Err(error) = grammars.load(id) {
            panic!("{error}");
        }
    }
    let mut parser = SyntaxParser::new(grammars);
    for &language in Language::ALL {
        if language == Language::PlainText {
            continue;
        }
        let mut syntax =
            Syntax::new(&mut parser, language).unwrap_or_else(|error| panic!("{error}"));
        let (text, expected) = sample(language);
        let rope = Rope::from_str(&text);
        syntax.parse(&mut parser, &rope).expect("parses");
        assert!(syntax.take_grammar_errors().is_empty(), "{language:?}");
        let column = text.find("note").expect("sample says note");
        let highlighted = syntax.highlight_lines(&rope, 0..1)[0]
            .iter()
            .find(|span| span.start <= column && column < span.end)
            .map(|span| span.highlight);
        assert_eq!(highlighted, Some(expected), "{language:?}: {text:?}");
    }
}
