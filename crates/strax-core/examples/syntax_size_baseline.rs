//! Baseline for `syntax_size`: the same loop over all languages and the same
//! text, without syntax highlighting. The size difference of the two release
//! builds is what tree-sitter and the grammars cost.

use ropey::Rope;
use strax_core::Language;

fn main() {
    let rope = Rope::from_str("x = \"y\" # z\n");
    let mut chars = 0;
    for &language in Language::ALL {
        if language.comment_tokens().line.is_some() {
            chars += rope.line(0).len_chars();
        }
    }
    println!("{chars} chars");
}
