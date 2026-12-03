//! The parser that the syntax work of all documents runs on.

use ropey::Rope;
use tree_sitter::{Parser, Tree, WasmStore};

use super::folder;
use super::grammar::GrammarConfig;
use super::input;
use super::registry::{Built, GrammarError, Grammars};
use crate::language::Language;

/// The tree-sitter parser of the thread that does the syntax work of all
/// documents, with the WebAssembly store its grammars run in.
///
/// Every [`Syntax`](super::Syntax) is created and parsed with a
/// `SyntaxParser`, so all documents parsed with it share one store: a
/// grammar is loaded into the store once, and every further document in
/// that language, or with it embedded, runs it there without loading or
/// copying anything. The store is created with the first WebAssembly
/// grammar, never earlier; it costs 7.7 ms and 7.3 MB once (measured in
/// `docs/measurements/results-linux-syntax.md`).
///
/// Create one per syntax thread. `Send`, so it can be created elsewhere and
/// moved there.
pub struct SyntaxParser {
    grammars: Grammars,
    parser: Parser,
    /// Whether `parser` holds a WebAssembly store.
    has_store: bool,
    /// The serial of the grammar `parser` is set to; switching costs time,
    /// and Markdown parses thousands of inline layers in a row.
    grammar: Option<u32>,
}

impl SyntaxParser {
    /// A parser for the grammars of `grammars`. Takes no time: no grammar is
    /// loaded and no store created until a document needs one.
    pub fn new(grammars: Grammars) -> Self {
        SyntaxParser {
            grammars,
            parser: Parser::new(),
            has_store: false,
            grammar: None,
        }
    }

    /// The registry the parser takes its grammars from.
    pub fn grammars(&self) -> &Grammars {
        &self.grammars
    }

    /// The grammar for documents in `language`, loaded on first use.
    /// [`GrammarError::NotFound`] for plain text.
    pub(crate) fn grammar_for(&mut self, language: Language) -> Built {
        if language == Language::PlainText {
            return Err(GrammarError::NotFound {
                id: language.id().to_string(),
            });
        }
        self.grammar(language.id())
    }

    /// The grammar `id`, loaded on first use. A WebAssembly grammar is
    /// loaded into this parser's store, so it runs there without being
    /// instantiated a second time.
    pub(crate) fn grammar(&mut self, id: &str) -> Built {
        if let Some(built) = self.grammars.built(id) {
            return built;
        }
        // Loading needs the store; taking it out of the parser unsets the
        // parser's grammar.
        let mut store = self.parser.take_wasm_store();
        self.grammar = None;
        let built = self.grammars.get(id, &mut store);
        if let Some(store) = store {
            self.install(store);
        }
        built
    }

    /// Runs the parser with `config`'s grammar over `ranges` of `rope`, all
    /// of it if `ranges` is empty.
    pub(crate) fn parse(
        &mut self,
        config: &GrammarConfig,
        rope: &Rope,
        ranges: &[tree_sitter::Range],
        old_tree: Option<&Tree>,
    ) -> Option<Tree> {
        if self.grammar != Some(config.serial) {
            self.grammar = None;
            if config.ts_language.is_wasm() && !self.has_store {
                // Loaded without this parser (`Grammars::load`, another
                // thread's parser): it is instantiated in this store on
                // first use.
                self.install(folder::new_store().ok()?);
            }
            self.parser.set_language(&config.ts_language).ok()?;
            self.grammar = Some(config.serial);
        }
        self.parser.set_included_ranges(ranges).ok()?;
        self.parser
            .parse_with_options(&mut |byte, _| input::chunk_from(rope, byte), old_tree, None)
    }

    fn install(&mut self, store: WasmStore) {
        // `set_wasm_store` cannot fail in tree-sitter 0.27; if a later
        // version can, the next WebAssembly grammar gets a new store.
        self.has_store = self.parser.set_wasm_store(store).is_ok();
    }

    /// How many grammars the store holds, 0 without a store.
    #[cfg(test)]
    pub(crate) fn store_grammar_count(&mut self) -> usize {
        let Some(store) = self.parser.take_wasm_store() else {
            return 0;
        };
        self.grammar = None;
        let count = store.language_count();
        self.install(store);
        count
    }
}
