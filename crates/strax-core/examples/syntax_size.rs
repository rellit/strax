//! Binary size of the syntax highlighting: parses and highlights a line in
//! every language, so every grammar and query is linked in. Compare the
//! release build with `syntax_size_baseline`, which does the same without
//! syntax:
//!
//! ```text
//! cargo build --release -p strax-core --example syntax_size --example syntax_size_baseline
//! wc -c target/release/examples/syntax_size target/release/examples/syntax_size_baseline
//! ```
//!
//! Results: `docs/measurements/results-linux-syntax.md`.

use ropey::Rope;
use strax_core::{Grammars, Language, NativeGrammar, Syntax};

#[path = "../tests/support/native_grammars.rs"]
mod native_grammars;

fn main() {
    let grammars = Grammars::with_native(native_grammars::native_grammars());
    let rope = Rope::from_str("x = \"y\" # z\n");
    let mut spans = 0;
    for &language in Language::ALL {
        let Ok(mut syntax) = Syntax::new(&grammars, language) else {
            continue;
        };
        if syntax.parse(&rope).is_ok() {
            spans += syntax.highlight_lines(&rope, 0..1)[0].len();
            let _ = syntax.context_at(&rope, 3);
        }
    }
    println!("{spans} spans");
}
