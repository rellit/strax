//! The registry of grammars: finds a grammar by its id, builds it on first
//! use and keeps it for the lifetime of the registry.

use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use tree_sitter::WasmStore;

use super::folder::{self, MANIFEST_FILE};
use super::grammar::{GrammarConfig, GrammarParts, QuerySource, language_for_injection_name};
use crate::language::Language;

/// Injection names longer than this are not looked up: no grammar id or
/// alias is that long, and each lookup is cached.
const MAX_INJECTION_NAME_LEN: usize = 32;
/// Longest grammar id, so a folder name can never be a long path.
const MAX_ID_LEN: usize = 64;

/// The serial of the next grammar built, in any registry: parsers and
/// layers tell grammars apart by it.
static NEXT_SERIAL: AtomicU32 = AtomicU32::new(0);

/// A grammar compiled into the program, such as a grammar crate's
/// `LANGUAGE`, with the text of its queries. Used by tests and benchmarks.
pub struct NativeGrammar {
    /// The grammar's id, as the name of a grammar folder would be.
    pub id: String,
    /// The language of the text the grammar parses.
    pub language: Language,
    /// The parser.
    pub grammar: tree_sitter::Language,
    /// The highlight query.
    pub highlights: String,
    /// The injection query; empty for none.
    pub injections: String,
    /// The definitions query for the function list; empty for none.
    pub tags: String,
}

/// Why a grammar is not available. Paths name the file at fault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrammarError {
    /// No grammar has this id.
    NotFound { id: String },
    /// A file of the grammar folder could not be read.
    Io { path: PathBuf, message: String },
    /// `grammar.toml` is not valid.
    Manifest { path: PathBuf, message: String },
    /// `grammar.wasm` is not a tree-sitter grammar that loads.
    Wasm { path: PathBuf, message: String },
    /// The grammar was generated for a tree-sitter ABI this version of
    /// Strax does not support.
    Abi { path: PathBuf, version: usize },
    /// A query does not compile. `line` and `column` count from 1.
    Query {
        path: PathBuf,
        line: usize,
        column: usize,
        message: String,
    },
    /// The WebAssembly runtime could not be set up.
    Runtime { message: String },
}

impl fmt::Display for GrammarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GrammarError::NotFound { id } => write!(f, "no grammar \"{id}\""),
            GrammarError::Io { path, message }
            | GrammarError::Manifest { path, message }
            | GrammarError::Wasm { path, message } => {
                write!(f, "{}: {message}", path.display())
            }
            GrammarError::Abi { path, version } => write!(
                f,
                "{}: grammar for tree-sitter ABI {version}, Strax loads {}–{}",
                path.display(),
                tree_sitter::MIN_COMPATIBLE_LANGUAGE_VERSION,
                tree_sitter::LANGUAGE_VERSION
            ),
            GrammarError::Query {
                path,
                line,
                column,
                message,
            } => write!(f, "{}:{line}:{column}: {message}", path.display()),
            GrammarError::Runtime { message } => {
                write!(f, "the WebAssembly runtime could not start: {message}")
            }
        }
    }
}

impl std::error::Error for GrammarError {}

/// The tree-sitter grammars [`Syntax`](super::Syntax) can use: grammar
/// folders under one or more root folders, or grammars compiled into the
/// program.
///
/// Creating a registry costs nothing: no file is touched until a document
/// needs a grammar. A grammar is then loaded (its WebAssembly compiled into
/// the store of the [`SyntaxParser`](super::SyntaxParser) that needs it, its
/// queries compiled) and kept, as is the answer that a grammar does not
/// exist; folders added later count after a restart. Create one registry
/// per process and clone it, the clones share everything. `Send` and `Sync`.
#[derive(Clone)]
pub struct Grammars {
    registry: Arc<Registry>,
}

/// A grammar as built by the registry, or why it is not available.
pub(crate) type Built = Result<Arc<GrammarConfig>, GrammarError>;

struct Registry {
    roots: Vec<PathBuf>,
    native: HashMap<String, NativeGrammar>,
    /// Built or failed grammars by id; the cell lets one thread build a
    /// grammar while others wait for it.
    built: Mutex<HashMap<String, Arc<OnceLock<Built>>>>,
    /// Grammar ids by injection name, `None` for names without a grammar.
    injection_names: Mutex<HashMap<String, Option<Arc<str>>>>,
}

impl Grammars {
    /// A registry of the grammar folders in `roots`. A grammar `id` is the
    /// folder `<root>/<id>` holding a `grammar.toml`; the first root that
    /// has one wins, so a user folder listed before the shipped one
    /// overrides or adds grammars. Ids are lower case: letters, digits,
    /// `_` and `-`.
    pub fn new(roots: Vec<PathBuf>) -> Self {
        Self::build_registry(roots, Vec::new())
    }

    /// A registry of the grammars compiled into the program.
    pub fn with_native(native: Vec<NativeGrammar>) -> Self {
        Self::build_registry(Vec::new(), native)
    }

    fn build_registry(roots: Vec<PathBuf>, native: Vec<NativeGrammar>) -> Self {
        Grammars {
            registry: Arc::new(Registry {
                roots,
                native: native
                    .into_iter()
                    .map(|grammar| (grammar.id.clone(), grammar))
                    .collect(),
                built: Mutex::default(),
                injection_names: Mutex::default(),
            }),
        }
    }

    /// The root folders, in the order they are searched.
    pub fn roots(&self) -> &[PathBuf] {
        &self.registry.roots
    }

    /// The ids of all grammars, sorted. Lists the root folders, so it is
    /// meant for settings pages and checks, not for the start-up path.
    pub fn ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.registry.native.keys().cloned().collect();
        for root in &self.registry.roots {
            let Ok(entries) = fs::read_dir(root) else {
                continue;
            };
            for entry in entries.flatten() {
                let name = entry.file_name();
                let Some(id) = name.to_str() else {
                    continue;
                };
                if is_valid_id(id) && entry.path().join(MANIFEST_FILE).is_file() {
                    ids.push(id.to_string());
                }
            }
        }
        ids.sort();
        ids.dedup();
        ids
    }

    /// Loads the grammar `id` now, if that has not happened yet, and tells
    /// whether it works. Meant for checks: a WebAssembly grammar is loaded
    /// into a store made for this call, and a parser that runs the grammar
    /// later instantiates it once more in its own store.
    pub fn load(&self, id: &str) -> Result<(), GrammarError> {
        self.get(id, &mut None).map(|_| ())
    }

    /// The grammar `id`, built on first use. A WebAssembly grammar is
    /// loaded into `store`, which is created if there is none.
    pub(crate) fn get(&self, id: &str, store: &mut Option<WasmStore>) -> Built {
        let cell = lock(&self.registry.built)
            .entry(id.to_string())
            .or_default()
            .clone();
        cell.get_or_init(|| self.build(id, store).map(Arc::new))
            .clone()
    }

    /// The grammar `id` if it has been built (or has failed) already.
    pub(crate) fn built(&self, id: &str) -> Option<Built> {
        lock(&self.registry.built).get(id)?.get().cloned()
    }

    /// The id of the grammar an injection names (`rust`, `js`, `c++`,
    /// `markdown_inline`), or `None` if there is none. Does not build it.
    pub(crate) fn injection_grammar(&self, name: &str) -> Option<Arc<str>> {
        let name = name.trim().to_ascii_lowercase();
        if name.is_empty() || name.len() > MAX_INJECTION_NAME_LEN {
            return None;
        }
        if let Some(found) = lock(&self.registry.injection_names).get(&name) {
            return found.clone();
        }
        let found = if self.exists(&name) {
            Some(Arc::from(name.as_str()))
        } else {
            let language = language_for_injection_name(&name);
            (language != Language::PlainText && self.exists(language.id()))
                .then(|| Arc::from(language.id()))
        };
        lock(&self.registry.injection_names).insert(name, found.clone());
        found
    }

    /// Whether there is a grammar with this id.
    fn exists(&self, id: &str) -> bool {
        self.registry.native.contains_key(id) || self.folder(id).is_some()
    }

    /// The grammar folder of `id` in the first root that has one.
    fn folder(&self, id: &str) -> Option<PathBuf> {
        if !is_valid_id(id) {
            return None;
        }
        self.registry
            .roots
            .iter()
            .map(|root| root.join(id))
            .find(|dir| dir.join(MANIFEST_FILE).is_file())
    }

    fn build(
        &self,
        id: &str,
        store: &mut Option<WasmStore>,
    ) -> Result<GrammarConfig, GrammarError> {
        let serial = NEXT_SERIAL.fetch_add(1, Ordering::Relaxed);
        if let Some(native) = self.registry.native.get(id) {
            let dir = Path::new(id);
            let parts = GrammarParts {
                serial,
                language: Some(native.language),
                ts_language: native.grammar.clone(),
                highlights: QuerySource {
                    text: &native.highlights,
                    path: folder::highlights_path(dir),
                },
                injections: (!native.injections.is_empty()).then(|| QuerySource {
                    text: &native.injections,
                    path: folder::injections_path(dir),
                }),
                tags: (!native.tags.is_empty()).then(|| QuerySource {
                    text: &native.tags,
                    path: folder::tags_path(dir),
                }),
            };
            return GrammarConfig::build(parts, |name| self.injection_grammar(name));
        }
        let Some(dir) = self.folder(id) else {
            return Err(GrammarError::NotFound { id: id.to_string() });
        };
        let loaded = folder::read(&dir, store)?;
        let parts = GrammarParts {
            serial,
            language: loaded.manifest.language,
            ts_language: loaded.ts_language,
            highlights: QuerySource {
                text: &loaded.highlights,
                path: folder::highlights_path(&dir),
            },
            injections: loaded.injections.as_deref().map(|text| QuerySource {
                text,
                path: folder::injections_path(&dir),
            }),
            tags: loaded.tags.as_deref().map(|text| QuerySource {
                text,
                path: folder::tags_path(&dir),
            }),
        };
        GrammarConfig::build(parts, |name| self.injection_grammar(name))
    }
}

/// Whether `id` can name a grammar folder: lower-case ASCII letters, digits,
/// `_` and `-`. Injection names come from the document (a code fence's info
/// string), so this also keeps them from reaching outside the roots.
fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_ID_LEN
        && id.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_' || byte == b'-'
        })
}

/// Locks a cache. A panic while it was held cannot leave it inconsistent
/// (entries are inserted whole), so a poisoned lock is used as it is.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
