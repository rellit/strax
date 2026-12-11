//! A grammar with its queries compiled: everything parsing and highlighting
//! one language needs. Built once per process by the registry
//! ([`Grammars`](super::Grammars)) and shared by all documents.

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use tree_sitter::{Query, QueryError, QueryErrorKind};

use super::definitions::Tags;
use super::highlight::{CaptureEffect, capture_effect};
use super::predicates::portable_query;
use super::registry::GrammarError;
use crate::language::Language;

/// The text of a query file and where it came from, for error messages.
pub(crate) struct QuerySource<'a> {
    /// With Neovim's predicates in tree-sitter's form (`predicates.rs`);
    /// pattern positions of the compiled query refer to this text.
    pub text: Cow<'a, str>,
    pub path: PathBuf,
}

impl<'a> QuerySource<'a> {
    /// The query `text` of the file at `path`, ready for tree-sitter.
    pub fn new(text: &'a str, path: PathBuf) -> Self {
        Self {
            text: portable_query(text),
            path,
        }
    }
}

/// What a grammar is built from.
pub(crate) struct GrammarParts<'a> {
    pub serial: u32,
    pub language: Option<Language>,
    pub ts_language: tree_sitter::Language,
    pub highlights: QuerySource<'a>,
    pub injections: Option<QuerySource<'a>>,
    pub tags: Option<QuerySource<'a>>,
}

/// A grammar with its compiled queries.
pub(crate) struct GrammarConfig {
    /// Unique in the process, so parsers and layers can tell grammars
    /// apart.
    pub serial: u32,
    /// The language of the text the grammar parses; `None` for a language
    /// Strax does not know. Markdown's inline grammar parses Markdown.
    pub language: Option<Language>,
    pub ts_language: tree_sitter::Language,
    pub highlights: Query,
    /// What each capture of `highlights` does, by capture index.
    pub capture_effects: Vec<CaptureEffect>,
    /// How specific each pattern of `highlights` is, by pattern index.
    pub pattern_specificity: Vec<u32>,
    pub injections: Option<Injections>,
    /// The definitions query, for the function list.
    pub tags: Option<Tags>,
}

impl GrammarConfig {
    /// Compiles the queries. `resolve` turns a language name of the
    /// injection query into a grammar id, without loading that grammar.
    pub fn build(
        parts: GrammarParts<'_>,
        resolve: impl Fn(&str) -> Option<Arc<str>>,
    ) -> Result<Self, GrammarError> {
        let source = parts.highlights;
        let highlights = Query::new(&parts.ts_language, &source.text)
            .map_err(|error| query_error(&source.path, &error))?;
        let capture_effects = highlights
            .capture_names()
            .iter()
            .map(|name| capture_effect(name))
            .collect();
        let pattern_specificity = (0..highlights.pattern_count())
            .map(|index| {
                let start = highlights.start_byte_for_pattern(index);
                let end = highlights.end_byte_for_pattern(index);
                specificity(source.text.get(start..end).unwrap_or_default())
            })
            .collect();
        let injections = match parts.injections {
            Some(source) => Some(Injections::build(&parts.ts_language, &source, resolve)?),
            None => None,
        };
        let tags = match parts.tags {
            Some(source) => Some(Tags::build(&parts.ts_language, &source)?),
            None => None,
        };
        Ok(GrammarConfig {
            serial: parts.serial,
            language: parts.language,
            ts_language: parts.ts_language,
            highlights,
            capture_effects,
            pattern_specificity,
            injections,
            tags,
        })
    }

    /// The language for the syntactic context of the grammar's text: plain
    /// text for a language Strax does not know.
    pub fn context_language(&self) -> Language {
        self.language.unwrap_or(Language::PlainText)
    }

    /// Whether an injection pattern joins all its matches into one nested
    /// document, so finding it needs the whole tree.
    pub fn has_combined_injections(&self) -> bool {
        self.injections
            .as_ref()
            .is_some_and(|injections| injections.patterns.iter().any(|pattern| pattern.combined))
    }
}

/// A compiled injection query.
pub(crate) struct Injections {
    pub query: Query,
    pub content_capture: Option<u32>,
    pub language_capture: Option<u32>,
    /// Settings by pattern index.
    pub patterns: Vec<InjectionPattern>,
}

/// The `#set!` properties of one injection pattern.
#[derive(Debug, Clone, Default)]
pub(crate) struct InjectionPattern {
    /// The grammar id of a language fixed by `injection.language`; otherwise
    /// it comes from the `@injection.language` capture.
    pub grammar: Option<Arc<str>>,
    /// All matches of the pattern form one nested document.
    pub combined: bool,
    /// The content nodes' children belong to the nested document too.
    pub include_children: bool,
}

impl Injections {
    fn build(
        language: &tree_sitter::Language,
        source: &QuerySource<'_>,
        resolve: impl Fn(&str) -> Option<Arc<str>>,
    ) -> Result<Self, GrammarError> {
        let mut query = Query::new(language, &source.text)
            .map_err(|error| query_error(&source.path, &error))?;
        let mut patterns = Vec::with_capacity(query.pattern_count());
        let mut unsupported = Vec::new();
        for index in 0..query.pattern_count() {
            let mut pattern = InjectionPattern::default();
            for property in query.property_settings(index) {
                match (&*property.key, property.value.as_deref()) {
                    ("injection.language", Some(name)) => {
                        pattern.grammar = resolve(name);
                        if pattern.grammar.is_none() {
                            unsupported.push(index);
                        }
                    }
                    ("injection.combined", _) => pattern.combined = true,
                    ("injection.include-children", _) => pattern.include_children = true,
                    _ => {}
                }
            }
            patterns.push(pattern);
        }
        // Patterns for languages without a grammar (regex, JSDoc, LaTeX)
        // would only cost time.
        for index in unsupported {
            query.disable_pattern(index);
        }
        Ok(Injections {
            content_capture: query.capture_index_for_name("injection.content"),
            language_capture: query.capture_index_for_name("injection.language"),
            query,
            patterns,
        })
    }
}

/// A query that does not compile, with its file and position.
pub(crate) fn query_error(path: &Path, error: &QueryError) -> GrammarError {
    let kind = match error.kind {
        QueryErrorKind::Syntax => "invalid syntax: ",
        QueryErrorKind::NodeType => "invalid node type ",
        QueryErrorKind::Field => "invalid field name ",
        QueryErrorKind::Capture => "invalid capture name ",
        QueryErrorKind::Predicate => "invalid predicate: ",
        QueryErrorKind::Structure => "impossible pattern: ",
        QueryErrorKind::Language => "",
    };
    GrammarError::Query {
        path: path.to_path_buf(),
        line: error.row + 1,
        column: error.column + 1,
        message: format!("{kind}{}", error.message.trim()),
    }
}

/// The document language an injection names, such as the info string of a
/// Markdown code fence (`js`, `c++`, `golang`) or a PHP heredoc label, when
/// it is not a grammar id itself. `name` is lower case. Plain text if
/// nothing fits.
pub(crate) fn language_for_injection_name(name: &str) -> Language {
    match name {
        "bash" | "zsh" | "console" | "shellscript" => Language::Bash,
        "golang" => Language::Go,
        "c#" => Language::CSharp,
        "node" => Language::JavaScript,
        "python3" | "py3" => Language::Python,
        "mysql" | "postgresql" | "postgres" | "sqlite" | "plsql" => Language::Sql,
        _ => Language::from_id(name).unwrap_or_else(|| {
            // File extensions double as names: `rs`, `py`, `ts`, `yml`.
            Language::detect(Some(Path::new(&format!("injection.{name}"))), "")
        }),
    }
}

/// How specific a query pattern is: the number of nodes and predicates it
/// names. `(identifier) @variable` scores 1, `(call_expression function:
/// (identifier) @function)` 2. Grammars disagree on whether the first or
/// the last of two patterns for the same node wins; preferring the more
/// specific one, then the later one, reads both styles as intended.
fn specificity(pattern: &str) -> u32 {
    let mut count = 0;
    let mut in_string = false;
    let mut in_comment = false;
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        if in_comment {
            in_comment = c != '\n';
        } else if in_string {
            match c {
                '\\' => {
                    chars.next();
                }
                '"' => in_string = false,
                _ => {}
            }
        } else {
            match c {
                '"' => in_string = true,
                ';' => in_comment = true,
                '(' => count += 1,
                _ => {}
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn injection_names_resolve_aliases_and_extensions() {
        assert_eq!(language_for_injection_name("rs"), Language::Rust);
        assert_eq!(language_for_injection_name("js"), Language::JavaScript);
        assert_eq!(language_for_injection_name("c++"), Language::Cpp);
        assert_eq!(language_for_injection_name("sh"), Language::Bash);
        assert_eq!(language_for_injection_name("golang"), Language::Go);
        assert_eq!(language_for_injection_name("regex"), Language::PlainText);
    }

    #[test]
    fn nested_patterns_are_more_specific_than_bare_nodes() {
        let bare = specificity("(identifier) @variable");
        let nested = specificity("(call_expression function: (identifier) @function)");
        let quoted = specificity(r#"["(" ")"] @punctuation.bracket"#);
        assert!(bare < nested);
        assert_eq!(quoted, 0);
    }
}
