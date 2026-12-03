//! The tree-sitter grammars Strax ships, and their queries compiled once per
//! process.

use std::path::Path;
use std::sync::OnceLock;

use tree_sitter::{Query, QueryError};

use super::highlight::{CaptureEffect, capture_effect};
use crate::language::Language;

/// Injection of HTML into the text outside `<?php … ?>`. tree-sitter-php
/// 0.25.2 ships this as `queries/injections-text.scm` but does not export it
/// from the crate, so it is copied here verbatim. License: MIT, Copyright (c)
/// 2017 Josh Vera, GitHub; (c) 2019 Max Brunsfeld, Amaan Qureshi, Christian
/// Frøystad, Caleb White (tree-sitter-php's LICENSE, shipped with the crate
/// and listed in THIRD-PARTY-LICENSES.html).
const PHP_TEXT_INJECTION_QUERY: &str = r#"((text) @injection.content
 (#set! injection.language "html")
 (#set! injection.combined))
"#;

/// A parser Strax can run. Mostly one per [`Language`]; Markdown needs a
/// second grammar for inline content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Grammar {
    Bash,
    C,
    Cpp,
    CSharp,
    Css,
    Go,
    Html,
    Java,
    JavaScript,
    Json,
    Markdown,
    /// Emphasis, links and code spans inside Markdown blocks.
    MarkdownInline,
    Php,
    Python,
    Ruby,
    Rust,
    Sql,
    Toml,
    TypeScript,
    Tsx,
    Xml,
    Yaml,
}

impl Grammar {
    const COUNT: usize = 22;

    #[cfg(test)]
    pub const ALL: [Grammar; Grammar::COUNT] = [
        Grammar::Bash,
        Grammar::C,
        Grammar::Cpp,
        Grammar::CSharp,
        Grammar::Css,
        Grammar::Go,
        Grammar::Html,
        Grammar::Java,
        Grammar::JavaScript,
        Grammar::Json,
        Grammar::Markdown,
        Grammar::MarkdownInline,
        Grammar::Php,
        Grammar::Python,
        Grammar::Ruby,
        Grammar::Rust,
        Grammar::Sql,
        Grammar::Toml,
        Grammar::TypeScript,
        Grammar::Tsx,
        Grammar::Xml,
        Grammar::Yaml,
    ];

    /// The grammar for a document language; `None` for plain text and INI.
    pub fn for_language(language: Language) -> Option<Self> {
        Some(match language {
            Language::PlainText | Language::Ini => return None,
            Language::Bash => Grammar::Bash,
            Language::C => Grammar::C,
            Language::Cpp => Grammar::Cpp,
            Language::CSharp => Grammar::CSharp,
            Language::Css => Grammar::Css,
            Language::Go => Grammar::Go,
            Language::Html => Grammar::Html,
            Language::Java => Grammar::Java,
            Language::JavaScript => Grammar::JavaScript,
            Language::Json => Grammar::Json,
            Language::Markdown => Grammar::Markdown,
            Language::Php => Grammar::Php,
            Language::Python => Grammar::Python,
            Language::Ruby => Grammar::Ruby,
            Language::Rust => Grammar::Rust,
            Language::Sql => Grammar::Sql,
            Language::Toml => Grammar::Toml,
            Language::TypeScript => Grammar::TypeScript,
            Language::Tsx => Grammar::Tsx,
            Language::Xml => Grammar::Xml,
            Language::Yaml => Grammar::Yaml,
        })
    }

    /// The document language this grammar belongs to.
    pub fn language(self) -> Language {
        match self {
            Grammar::Bash => Language::Bash,
            Grammar::C => Language::C,
            Grammar::Cpp => Language::Cpp,
            Grammar::CSharp => Language::CSharp,
            Grammar::Css => Language::Css,
            Grammar::Go => Language::Go,
            Grammar::Html => Language::Html,
            Grammar::Java => Language::Java,
            Grammar::JavaScript => Language::JavaScript,
            Grammar::Json => Language::Json,
            Grammar::Markdown | Grammar::MarkdownInline => Language::Markdown,
            Grammar::Php => Language::Php,
            Grammar::Python => Language::Python,
            Grammar::Ruby => Language::Ruby,
            Grammar::Rust => Language::Rust,
            Grammar::Sql => Language::Sql,
            Grammar::Toml => Language::Toml,
            Grammar::TypeScript => Language::TypeScript,
            Grammar::Tsx => Language::Tsx,
            Grammar::Xml => Language::Xml,
            Grammar::Yaml => Language::Yaml,
        }
    }

    /// The grammar an injection query names, such as the info string of a
    /// Markdown code fence (`rust`, `js`, `c++`) or a PHP heredoc label.
    pub fn from_injection_name(name: &str) -> Option<Self> {
        let name = name.trim().to_ascii_lowercase();
        if name == "markdown_inline" {
            return Some(Grammar::MarkdownInline);
        }
        let language = match name.as_str() {
            "bash" | "zsh" | "console" | "shellscript" => Language::Bash,
            "golang" => Language::Go,
            "c#" => Language::CSharp,
            "node" => Language::JavaScript,
            "python3" | "py3" => Language::Python,
            "mysql" | "postgresql" | "postgres" | "sqlite" | "plsql" => Language::Sql,
            _ => Language::from_id(&name).unwrap_or_else(|| {
                // File extensions double as names: `rs`, `py`, `ts`, `yml`.
                Language::detect(Some(Path::new(&format!("injection.{name}"))), "")
            }),
        };
        Self::for_language(language)
    }

    fn ts_language(self) -> tree_sitter::Language {
        match self {
            Grammar::Bash => tree_sitter_bash::LANGUAGE.into(),
            Grammar::C => tree_sitter_c::LANGUAGE.into(),
            Grammar::Cpp => tree_sitter_cpp::LANGUAGE.into(),
            Grammar::CSharp => tree_sitter_c_sharp::LANGUAGE.into(),
            Grammar::Css => tree_sitter_css::LANGUAGE.into(),
            Grammar::Go => tree_sitter_go::LANGUAGE.into(),
            Grammar::Html => tree_sitter_html::LANGUAGE.into(),
            Grammar::Java => tree_sitter_java::LANGUAGE.into(),
            Grammar::JavaScript => tree_sitter_javascript::LANGUAGE.into(),
            Grammar::Json => tree_sitter_json::LANGUAGE.into(),
            Grammar::Markdown => tree_sitter_md::LANGUAGE.into(),
            Grammar::MarkdownInline => tree_sitter_md::INLINE_LANGUAGE.into(),
            Grammar::Php => tree_sitter_php::LANGUAGE_PHP.into(),
            Grammar::Python => tree_sitter_python::LANGUAGE.into(),
            Grammar::Ruby => tree_sitter_ruby::LANGUAGE.into(),
            Grammar::Rust => tree_sitter_rust::LANGUAGE.into(),
            Grammar::Sql => tree_sitter_sequel::LANGUAGE.into(),
            Grammar::Toml => tree_sitter_toml_ng::LANGUAGE.into(),
            Grammar::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            Grammar::Tsx => tree_sitter_typescript::LANGUAGE_TSX.into(),
            Grammar::Xml => tree_sitter_xml::LANGUAGE_XML.into(),
            Grammar::Yaml => tree_sitter_yaml::LANGUAGE.into(),
        }
    }

    /// Highlight queries, joined in this order. Where a grammar extends
    /// another (C++ extends C, TypeScript extends JavaScript), the base comes
    /// first, as in the grammars' own `tree-sitter.json`.
    fn highlight_queries(self) -> &'static [&'static str] {
        match self {
            Grammar::Bash => &[tree_sitter_bash::HIGHLIGHT_QUERY],
            Grammar::C => &[tree_sitter_c::HIGHLIGHT_QUERY],
            Grammar::Cpp => &[
                tree_sitter_c::HIGHLIGHT_QUERY,
                tree_sitter_cpp::HIGHLIGHT_QUERY,
            ],
            Grammar::CSharp => &[tree_sitter_c_sharp::HIGHLIGHTS_QUERY],
            Grammar::Css => &[tree_sitter_css::HIGHLIGHTS_QUERY],
            Grammar::Go => &[tree_sitter_go::HIGHLIGHTS_QUERY],
            Grammar::Html => &[tree_sitter_html::HIGHLIGHTS_QUERY],
            Grammar::Java => &[tree_sitter_java::HIGHLIGHTS_QUERY],
            Grammar::JavaScript => &[
                tree_sitter_javascript::HIGHLIGHT_QUERY,
                tree_sitter_javascript::JSX_HIGHLIGHT_QUERY,
            ],
            Grammar::Json => &[tree_sitter_json::HIGHLIGHTS_QUERY],
            Grammar::Markdown => &[tree_sitter_md::HIGHLIGHT_QUERY_BLOCK],
            Grammar::MarkdownInline => &[tree_sitter_md::HIGHLIGHT_QUERY_INLINE],
            Grammar::Php => &[tree_sitter_php::HIGHLIGHTS_QUERY],
            Grammar::Python => &[tree_sitter_python::HIGHLIGHTS_QUERY],
            Grammar::Ruby => &[tree_sitter_ruby::HIGHLIGHTS_QUERY],
            Grammar::Rust => &[tree_sitter_rust::HIGHLIGHTS_QUERY],
            Grammar::Sql => &[tree_sitter_sequel::HIGHLIGHTS_QUERY],
            Grammar::Toml => &[tree_sitter_toml_ng::HIGHLIGHTS_QUERY],
            Grammar::TypeScript => &[
                tree_sitter_javascript::HIGHLIGHT_QUERY,
                tree_sitter_typescript::HIGHLIGHTS_QUERY,
            ],
            Grammar::Tsx => &[
                tree_sitter_javascript::HIGHLIGHT_QUERY,
                tree_sitter_javascript::JSX_HIGHLIGHT_QUERY,
                tree_sitter_typescript::HIGHLIGHTS_QUERY,
            ],
            Grammar::Xml => &[tree_sitter_xml::XML_HIGHLIGHT_QUERY],
            Grammar::Yaml => &[tree_sitter_yaml::HIGHLIGHTS_QUERY],
        }
    }

    /// Injection queries. Only where an embedded language matters for
    /// reading or typing: `<script>`/`<style>` in HTML, code blocks and
    /// inline content in Markdown, HTML around PHP. Injections into Rust
    /// macros or JavaScript template strings would cost a parse per
    /// occurrence and are left out.
    fn injection_queries(self) -> &'static [&'static str] {
        match self {
            Grammar::Html => &[tree_sitter_html::INJECTIONS_QUERY],
            Grammar::Markdown => &[tree_sitter_md::INJECTION_QUERY_BLOCK],
            Grammar::MarkdownInline => &[tree_sitter_md::INJECTION_QUERY_INLINE],
            Grammar::Php => &[tree_sitter_php::INJECTIONS_QUERY, PHP_TEXT_INJECTION_QUERY],
            _ => &[],
        }
    }
}

/// A grammar with its compiled queries. Built on first use and kept for the
/// lifetime of the process, shared by all documents.
pub(crate) struct GrammarConfig {
    pub grammar: Grammar,
    pub language: tree_sitter::Language,
    pub highlights: Query,
    /// What each capture of `highlights` does, by capture index.
    pub capture_effects: Vec<CaptureEffect>,
    /// How specific each pattern of `highlights` is, by pattern index.
    pub pattern_specificity: Vec<u32>,
    pub injections: Option<Injections>,
}

impl GrammarConfig {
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
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct InjectionPattern {
    /// A language fixed by `injection.language`; otherwise it comes from the
    /// `@injection.language` capture.
    pub language: Option<Grammar>,
    /// All matches of the pattern form one nested document.
    pub combined: bool,
    /// The content nodes' children belong to the nested document too.
    pub include_children: bool,
}

/// The compiled configuration of a grammar, or `None` if its queries do not
/// compile (a packaging error the tests catch).
pub(crate) fn config(grammar: Grammar) -> Option<&'static GrammarConfig> {
    static CONFIGS: [OnceLock<Option<GrammarConfig>>; Grammar::COUNT] =
        [const { OnceLock::new() }; Grammar::COUNT];
    CONFIGS[grammar as usize]
        .get_or_init(|| GrammarConfig::build(grammar).ok())
        .as_ref()
}

impl GrammarConfig {
    pub fn build(grammar: Grammar) -> Result<Self, QueryError> {
        let language = grammar.ts_language();
        let source = grammar.highlight_queries().join("\n");
        let highlights = Query::new(&language, &source)?;
        let capture_effects = highlights
            .capture_names()
            .iter()
            .map(|name| capture_effect(name))
            .collect();
        let pattern_specificity = (0..highlights.pattern_count())
            .map(|index| {
                let start = highlights.start_byte_for_pattern(index);
                let end = highlights.end_byte_for_pattern(index);
                specificity(source.get(start..end).unwrap_or_default())
            })
            .collect();
        let injections = match grammar.injection_queries() {
            [] => None,
            sources => Some(Injections::build(&language, &sources.join("\n"))?),
        };
        Ok(GrammarConfig {
            grammar,
            language,
            highlights,
            capture_effects,
            pattern_specificity,
            injections,
        })
    }
}

impl Injections {
    fn build(language: &tree_sitter::Language, source: &str) -> Result<Self, QueryError> {
        let mut query = Query::new(language, source)?;
        let mut patterns = Vec::with_capacity(query.pattern_count());
        let mut unsupported = Vec::new();
        for index in 0..query.pattern_count() {
            let mut pattern = InjectionPattern::default();
            for property in query.property_settings(index) {
                match (&*property.key, property.value.as_deref()) {
                    ("injection.language", Some(name)) => {
                        pattern.language = Grammar::from_injection_name(name);
                        if pattern.language.is_none() {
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
        // Patterns for languages Strax has no grammar for (regex, JSDoc,
        // LaTeX) would only cost time.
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
    fn every_grammar_compiles_its_queries() {
        for grammar in Grammar::ALL {
            if let Err(error) = GrammarConfig::build(grammar) {
                panic!("{grammar:?}: {error}");
            }
        }
    }

    #[test]
    fn every_language_except_plain_text_and_ini_has_a_grammar() {
        for &language in Language::ALL {
            let expected = !matches!(language, Language::PlainText | Language::Ini);
            assert_eq!(
                Grammar::for_language(language).is_some(),
                expected,
                "{language:?}"
            );
        }
    }

    #[test]
    fn injection_names_resolve_ids_extensions_and_aliases() {
        assert_eq!(Grammar::from_injection_name("rust"), Some(Grammar::Rust));
        assert_eq!(Grammar::from_injection_name("rs"), Some(Grammar::Rust));
        assert_eq!(
            Grammar::from_injection_name("JS"),
            Some(Grammar::JavaScript)
        );
        assert_eq!(Grammar::from_injection_name("c++"), Some(Grammar::Cpp));
        assert_eq!(Grammar::from_injection_name("sh"), Some(Grammar::Bash));
        assert_eq!(Grammar::from_injection_name("SQL"), Some(Grammar::Sql));
        assert_eq!(Grammar::from_injection_name("regex"), None);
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
