//! Binary size of the syntax highlighting as the program uses it: the
//! tree-sitter runtime with wasmtime and the query code, grammars loaded at
//! run time from folders (`cargo xtask build-grammars`). Parses and
//! highlights a line in every language, so every code path is linked in.
//! Compare the release build with `syntax_size_baseline`, which does the
//! same without syntax:
//!
//! ```text
//! cargo build --release -p strax-core --example syntax_size --example syntax_size_baseline
//! wc -c target/release/examples/syntax_size target/release/examples/syntax_size_baseline
//! ./target/release/examples/syntax_size target/grammars
//! ```
//!
//! Results: `docs/measurements/results-linux-syntax.md`.

use std::path::PathBuf;

use ropey::Rope;
use strax_core::{Grammars, Language, Syntax, SyntaxParser};

fn main() {
    let folder = std::env::args_os()
        .nth(1)
        .map_or_else(|| PathBuf::from("target/grammars"), PathBuf::from);
    let mut parser = SyntaxParser::new(Grammars::new(vec![folder]));
    let rope = Rope::from_str("x = \"y\" # z\n");
    let mut spans = 0;
    for &language in Language::ALL {
        let mut syntax = match Syntax::new(&mut parser, language) {
            Ok(syntax) => syntax,
            Err(error) => {
                println!("{}: {error}", language.name());
                continue;
            }
        };
        if syntax.parse(&mut parser, &rope).is_ok() {
            spans += syntax.highlight_lines(&rope, 0..1)[0].len();
            let _ = syntax.context_at(&rope, 3);
        }
        for error in syntax.take_grammar_errors() {
            println!("{error}");
        }
    }
    println!("{spans} spans");
}
