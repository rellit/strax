//! Grammar folders and their WebAssembly parsers.
//!
//! A grammar folder is named after the grammar's id and holds:
//!
//! - `grammar.toml`: which function `grammar.wasm` exports (`symbol`) and
//!   which language the grammar parses (`[language] id`). Unknown keys are
//!   ignored, so later versions can declare more there (a language's name,
//!   file extensions, file names, comment tokens) without breaking this one.
//! - `grammar.wasm`: the parser, compiled for tree-sitter's Wasm loader
//!   (`cargo xtask build-grammars`).
//! - `highlights.scm` and optionally `injections.scm` and `tags.scm` (the
//!   definitions for the function list): the queries.
//!
//! The parser runs in wasmtime. One engine serves the whole process; it is
//! created when the first WebAssembly grammar is loaded, never earlier. A
//! grammar is loaded into the store of the parser that first needs it, and
//! runs in that store from then on; all grammars of a store share its
//! memory.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use tree_sitter::wasmtime::{Config, Engine, Strategy};
use tree_sitter::{LANGUAGE_VERSION, MIN_COMPATIBLE_LANGUAGE_VERSION, WasmStore};

use super::registry::GrammarError;
use crate::config::Reader;
use crate::language::Language;

/// The file that makes a folder a grammar folder.
pub(crate) const MANIFEST_FILE: &str = "grammar.toml";
const MODULE_FILE: &str = "grammar.wasm";
const HIGHLIGHTS_FILE: &str = "highlights.scm";
const INJECTIONS_FILE: &str = "injections.scm";
const TAGS_FILE: &str = "tags.scm";

/// tree-sitter names a grammar's language function `tree_sitter_<name>`
/// and loads it by `<name>`.
const SYMBOL_PREFIX: &str = "tree_sitter_";

/// What `grammar.toml` says.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Manifest {
    /// The function `grammar.wasm` exports, `tree_sitter_<name>`.
    pub symbol: String,
    /// The language of the grammar's text; `None` for a language id Strax
    /// does not know.
    pub language: Option<Language>,
}

/// The contents of a grammar folder, with the parser loaded.
pub(crate) struct Folder {
    pub manifest: Manifest,
    pub ts_language: tree_sitter::Language,
    pub highlights: String,
    pub injections: Option<String>,
    pub tags: Option<String>,
}

/// Reads the grammar folder `dir` and loads its parser into `store`,
/// creating the store if there is none. Reads the small files first, so a
/// broken one fails before the parser is compiled.
pub(crate) fn read(dir: &Path, store: &mut Option<WasmStore>) -> Result<Folder, GrammarError> {
    let manifest_path = dir.join(MANIFEST_FILE);
    let manifest = Manifest::parse(&read_text(&manifest_path)?, &manifest_path)?;
    let highlights = read_text(&dir.join(HIGHLIGHTS_FILE))?;
    let injections = read_optional(&dir.join(INJECTIONS_FILE))?;
    let tags = read_optional(&dir.join(TAGS_FILE))?;
    let module_path = dir.join(MODULE_FILE);
    let bytes = fs::read(&module_path).map_err(|error| io_error(&module_path, &error))?;
    let ts_language = load_language(&module_path, &manifest.symbol, &bytes, store)?;
    Ok(Folder {
        manifest,
        ts_language,
        highlights,
        injections,
        tags,
    })
}

/// The text of a query file a grammar folder may leave out.
fn read_optional(path: &Path) -> Result<Option<String>, GrammarError> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(io_error(path, &error)),
    }
}

/// The path of a query file in the grammar folder `dir`, for messages.
pub(crate) fn highlights_path(dir: &Path) -> PathBuf {
    dir.join(HIGHLIGHTS_FILE)
}

/// See [`highlights_path`].
pub(crate) fn injections_path(dir: &Path) -> PathBuf {
    dir.join(INJECTIONS_FILE)
}

/// See [`highlights_path`].
pub(crate) fn tags_path(dir: &Path) -> PathBuf {
    dir.join(TAGS_FILE)
}

impl Manifest {
    fn parse(text: &str, path: &Path) -> Result<Self, GrammarError> {
        let invalid = |message: String| GrammarError::Manifest {
            path: path.to_path_buf(),
            message,
        };
        let (mut reader, document) =
            Reader::parse(text).map_err(|problem| invalid(problem.to_string()))?;
        let mut table = reader.table(&document);
        let symbol = table.string("symbol");
        let language_id = table
            .table("language")
            .and_then(|mut language| language.string("id"));
        if let Some(problem) = reader.problems.first() {
            return Err(invalid(problem.to_string()));
        }
        let symbol = symbol.ok_or_else(|| invalid("'symbol' is missing".into()))?;
        if !is_symbol(&symbol) {
            return Err(invalid(format!(
                "'symbol' must look like tree_sitter_<name>, found \"{symbol}\""
            )));
        }
        let language_id = language_id.ok_or_else(|| invalid("'language.id' is missing".into()))?;
        Ok(Manifest {
            symbol,
            language: Language::from_id(&language_id),
        })
    }
}

/// `tree_sitter_` and a name of ASCII letters, digits and underscores; also
/// keeps NUL bytes away from tree-sitter's C API.
fn is_symbol(symbol: &str) -> bool {
    symbol.strip_prefix(SYMBOL_PREFIX).is_some_and(|name| {
        !name.is_empty()
            && name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    })
}

/// The wasmtime engine of the process, created on first use.
fn engine() -> Result<&'static Engine, GrammarError> {
    static ENGINE: OnceLock<Result<Engine, String>> = OnceLock::new();
    ENGINE
        .get_or_init(|| {
            // Winch instead of Cranelift: the first file of a language opens
            // two to five times faster and with far less memory (Markdown
            // 88 → 30 MB); a full parse is up to a third slower, re-parsing
            // after a keystroke is unchanged. docs/measurements/results-linux-syntax.md
            let mut config = Config::new();
            config.strategy(Strategy::Winch);
            Engine::new(&config).map_err(|error| error.to_string())
        })
        .as_ref()
        .map_err(|message| GrammarError::Runtime {
            message: message.clone(),
        })
}

/// A store for a parser to run WebAssembly grammars in. A store is mutable
/// state (the grammars' memory); it belongs to one parser and moves with it
/// to other threads, but is never used by two threads at once.
pub(crate) fn new_store() -> Result<WasmStore, GrammarError> {
    WasmStore::new(engine()?).map_err(|error| GrammarError::Runtime {
        message: error.to_string(),
    })
}

/// Compiles the parser in `bytes` and instantiates it in `store`. The
/// language does not depend on that store: any other store of the same
/// engine can run it too, after instantiating it once more.
fn load_language(
    path: &Path,
    symbol: &str,
    bytes: &[u8],
    store: &mut Option<WasmStore>,
) -> Result<tree_sitter::Language, GrammarError> {
    let name = symbol.strip_prefix(SYMBOL_PREFIX).unwrap_or(symbol);
    let store = match store {
        Some(store) => store,
        None => store.insert(new_store()?),
    };
    let language = store
        .load_language(name, bytes)
        .map_err(|error| GrammarError::Wasm {
            path: path.to_path_buf(),
            message: error.to_string(),
        })?;
    let version = language.abi_version();
    if !(MIN_COMPATIBLE_LANGUAGE_VERSION..=LANGUAGE_VERSION).contains(&version) {
        return Err(GrammarError::Abi {
            path: path.to_path_buf(),
            version,
        });
    }
    Ok(language)
}

fn read_text(path: &Path) -> Result<String, GrammarError> {
    fs::read_to_string(path).map_err(|error| io_error(path, &error))
}

fn io_error(path: &Path, error: &io::Error) -> GrammarError {
    GrammarError::Io {
        path: path.to_path_buf(),
        message: error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Result<Manifest, GrammarError> {
        Manifest::parse(text, Path::new("rust/grammar.toml"))
    }

    fn message(result: Result<Manifest, GrammarError>) -> String {
        match result {
            Err(GrammarError::Manifest { message, .. }) => message,
            other => panic!("expected a manifest error, got {other:?}"),
        }
    }

    #[test]
    fn a_manifest_names_the_symbol_and_the_language() {
        let manifest = parse("symbol = \"tree_sitter_rust\"\n[language]\nid = \"rust\"\n");
        assert_eq!(
            manifest,
            Ok(Manifest {
                symbol: "tree_sitter_rust".into(),
                language: Some(Language::Rust),
            })
        );
    }

    #[test]
    fn a_language_strax_does_not_know_and_unknown_keys_are_accepted() {
        let text = "symbol = \"tree_sitter_zig\"\n\
                    [language]\nid = \"zig\"\nname = \"Zig\"\nextensions = [\"zig\"]\n";
        assert_eq!(parse(text).map(|manifest| manifest.language), Ok(None));
    }

    #[test]
    fn a_missing_symbol_or_language_is_an_error() {
        assert_eq!(
            message(parse("[language]\nid = \"rust\"\n")),
            "'symbol' is missing"
        );
        assert_eq!(
            message(parse("symbol = \"tree_sitter_rust\"\n")),
            "'language.id' is missing"
        );
    }

    #[test]
    fn a_symbol_must_be_a_tree_sitter_language_function() {
        for symbol in [
            "rust",
            "tree_sitter_",
            "tree_sitter_a\\u0000b",
            "tree_sitter_ä",
        ] {
            let text = format!("symbol = \"{symbol}\"\n[language]\nid = \"rust\"\n");
            assert!(
                message(parse(&text)).starts_with("'symbol' must look like"),
                "{symbol}"
            );
        }
    }

    #[test]
    fn errors_in_the_manifest_name_the_line() {
        assert_eq!(
            message(parse("\nsymbol = 1\n[language]\nid = \"rust\"\n")),
            "line 2: 'symbol' must be a string, found integer"
        );
        assert!(message(parse("symbol = \n")).starts_with("line 1: "));
    }
}
