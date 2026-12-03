//! The registry of grammars: finds a grammar by its id, builds it on first
//! use and keeps it for the lifetime of the registry.

use std::collections::HashMap;
use std::fmt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use super::grammar::{GrammarConfig, GrammarParts, QuerySource, language_for_injection_name};
use crate::language::Language;

/// Injection names longer than this are not looked up: no grammar id or
/// alias is that long, and each lookup is cached.
const MAX_INJECTION_NAME_LEN: usize = 32;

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
}

/// Why a grammar is not available.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrammarError {
    /// No grammar has this id.
    NotFound { id: String },
    /// A query does not compile. `line` and `column` count from 1.
    Query {
        path: PathBuf,
        line: usize,
        column: usize,
        message: String,
    },
}

impl fmt::Display for GrammarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GrammarError::NotFound { id } => write!(f, "no grammar \"{id}\""),
            GrammarError::Query {
                path,
                line,
                column,
                message,
            } => write!(f, "{}:{line}:{column}: {message}", path.display()),
        }
    }
}

impl std::error::Error for GrammarError {}

/// The tree-sitter grammars [`Syntax`](super::Syntax) can use. A grammar is
/// built when a document first needs it, then kept: create one registry per
/// process and clone it, the clones share everything. `Send` and `Sync`.
#[derive(Clone)]
pub struct Grammars {
    registry: Arc<Registry>,
}

type Built = Result<Arc<GrammarConfig>, GrammarError>;

struct Registry {
    native: HashMap<String, NativeGrammar>,
    /// Built or failed grammars by id; the cell lets one thread build a
    /// grammar while others wait for it.
    built: Mutex<HashMap<String, Arc<OnceLock<Built>>>>,
    /// Grammar ids by injection name, `None` for names without a grammar.
    injection_names: Mutex<HashMap<String, Option<Arc<str>>>>,
    next_serial: AtomicU32,
}

impl Grammars {
    /// A registry of the grammars compiled into the program.
    pub fn with_native(native: Vec<NativeGrammar>) -> Self {
        Grammars {
            registry: Arc::new(Registry {
                native: native
                    .into_iter()
                    .map(|grammar| (grammar.id.clone(), grammar))
                    .collect(),
                built: Mutex::default(),
                injection_names: Mutex::default(),
                next_serial: AtomicU32::new(0),
            }),
        }
    }

    /// The ids of all grammars, sorted.
    pub fn ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.registry.native.keys().cloned().collect();
        ids.sort();
        ids
    }

    /// Builds the grammar `id` now, if that has not happened yet, and tells
    /// whether it works.
    pub fn load(&self, id: &str) -> Result<(), GrammarError> {
        self.get(id).map(|_| ())
    }

    /// The grammar for documents in `language`.
    pub(crate) fn for_language(&self, language: Language) -> Built {
        if language == Language::PlainText {
            return Err(GrammarError::NotFound {
                id: language.id().to_string(),
            });
        }
        self.get(language.id())
    }

    /// The grammar `id`, built on first use.
    pub(crate) fn get(&self, id: &str) -> Built {
        if !self.exists(id) {
            return Err(GrammarError::NotFound { id: id.to_string() });
        }
        let cell = lock(&self.registry.built)
            .entry(id.to_string())
            .or_default()
            .clone();
        cell.get_or_init(|| self.build(id).map(Arc::new)).clone()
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
        self.registry.native.contains_key(id)
    }

    fn build(&self, id: &str) -> Result<GrammarConfig, GrammarError> {
        let serial = self.registry.next_serial.fetch_add(1, Ordering::Relaxed);
        let Some(native) = self.registry.native.get(id) else {
            return Err(GrammarError::NotFound { id: id.to_string() });
        };
        let parts = GrammarParts {
            serial,
            language: Some(native.language),
            ts_language: native.grammar.clone(),
            highlights: QuerySource {
                text: &native.highlights,
                path: PathBuf::from(id).join("highlights.scm"),
            },
            injections: (!native.injections.is_empty()).then(|| QuerySource {
                text: &native.injections,
                path: PathBuf::from(id).join("injections.scm"),
            }),
        };
        GrammarConfig::build(parts, |name| self.injection_grammar(name))
    }
}

/// Locks a cache. A panic while it was held cannot leave it inconsistent
/// (entries are inserted whole), so a poisoned lock is used as it is.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
