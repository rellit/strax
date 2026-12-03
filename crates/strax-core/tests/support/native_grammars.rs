//! The grammars Strax ships, compiled into test and benchmark binaries from
//! the grammar crates (dev-dependencies of strax-core). The program itself
//! loads the same grammars at run time from folders that
//! `cargo xtask build-grammars` writes; the queries here are composed the
//! same way (xtask/src/grammars.rs).
//!
//! Included with `#[path]` by the syntax unit tests and the examples; the
//! including module must have `Language` and `NativeGrammar` in scope.

use super::{Language, NativeGrammar};

/// Injection of HTML into the text outside `<?php … ?>`. tree-sitter-php
/// 0.25.2 ships this as `queries/injections-text.scm` but does not export it
/// from the crate, so it is copied here verbatim. License: MIT, Copyright (c)
/// 2017 Josh Vera, GitHub; (c) 2019 Max Brunsfeld, Amaan Qureshi, Christian
/// Frøystad, Caleb White (tree-sitter-php's LICENSE).
const PHP_TEXT_INJECTION_QUERY: &str = r#"((text) @injection.content
 (#set! injection.language "html")
 (#set! injection.combined))
"#;

/// One grammar. Where a grammar extends another (C++ extends C, TypeScript
/// extends JavaScript), the base's queries come first, as in the grammars'
/// own `tree-sitter.json`. Injection queries only where an embedded language
/// matters for reading or typing: `<script>`/`<style>` in HTML, code blocks
/// and inline content in Markdown, HTML around PHP.
fn grammar(
    id: &str,
    language: Language,
    grammar: tree_sitter::Language,
    highlights: &[&str],
    injections: &[&str],
) -> NativeGrammar {
    NativeGrammar {
        id: id.to_string(),
        language,
        grammar,
        highlights: highlights.join("\n"),
        injections: injections.join("\n"),
    }
}

/// All 22 grammars of the 20 grammar crates.
pub fn native_grammars() -> Vec<NativeGrammar> {
    vec![
        grammar(
            "shell",
            Language::Bash,
            tree_sitter_bash::LANGUAGE.into(),
            &[tree_sitter_bash::HIGHLIGHT_QUERY],
            &[],
        ),
        grammar(
            "c",
            Language::C,
            tree_sitter_c::LANGUAGE.into(),
            &[tree_sitter_c::HIGHLIGHT_QUERY],
            &[],
        ),
        grammar(
            "cpp",
            Language::Cpp,
            tree_sitter_cpp::LANGUAGE.into(),
            &[
                tree_sitter_c::HIGHLIGHT_QUERY,
                tree_sitter_cpp::HIGHLIGHT_QUERY,
            ],
            &[],
        ),
        grammar(
            "csharp",
            Language::CSharp,
            tree_sitter_c_sharp::LANGUAGE.into(),
            &[tree_sitter_c_sharp::HIGHLIGHTS_QUERY],
            &[],
        ),
        grammar(
            "css",
            Language::Css,
            tree_sitter_css::LANGUAGE.into(),
            &[tree_sitter_css::HIGHLIGHTS_QUERY],
            &[],
        ),
        grammar(
            "go",
            Language::Go,
            tree_sitter_go::LANGUAGE.into(),
            &[tree_sitter_go::HIGHLIGHTS_QUERY],
            &[],
        ),
        grammar(
            "html",
            Language::Html,
            tree_sitter_html::LANGUAGE.into(),
            &[tree_sitter_html::HIGHLIGHTS_QUERY],
            &[tree_sitter_html::INJECTIONS_QUERY],
        ),
        grammar(
            "java",
            Language::Java,
            tree_sitter_java::LANGUAGE.into(),
            &[tree_sitter_java::HIGHLIGHTS_QUERY],
            &[],
        ),
        grammar(
            "javascript",
            Language::JavaScript,
            tree_sitter_javascript::LANGUAGE.into(),
            &[
                tree_sitter_javascript::HIGHLIGHT_QUERY,
                tree_sitter_javascript::JSX_HIGHLIGHT_QUERY,
            ],
            &[],
        ),
        grammar(
            "json",
            Language::Json,
            tree_sitter_json::LANGUAGE.into(),
            &[tree_sitter_json::HIGHLIGHTS_QUERY],
            &[],
        ),
        grammar(
            "markdown",
            Language::Markdown,
            tree_sitter_md::LANGUAGE.into(),
            &[tree_sitter_md::HIGHLIGHT_QUERY_BLOCK],
            &[tree_sitter_md::INJECTION_QUERY_BLOCK],
        ),
        grammar(
            "markdown_inline",
            Language::Markdown,
            tree_sitter_md::INLINE_LANGUAGE.into(),
            &[tree_sitter_md::HIGHLIGHT_QUERY_INLINE],
            &[tree_sitter_md::INJECTION_QUERY_INLINE],
        ),
        grammar(
            "php",
            Language::Php,
            tree_sitter_php::LANGUAGE_PHP.into(),
            &[tree_sitter_php::HIGHLIGHTS_QUERY],
            &[tree_sitter_php::INJECTIONS_QUERY, PHP_TEXT_INJECTION_QUERY],
        ),
        grammar(
            "python",
            Language::Python,
            tree_sitter_python::LANGUAGE.into(),
            &[tree_sitter_python::HIGHLIGHTS_QUERY],
            &[],
        ),
        grammar(
            "ruby",
            Language::Ruby,
            tree_sitter_ruby::LANGUAGE.into(),
            &[tree_sitter_ruby::HIGHLIGHTS_QUERY],
            &[],
        ),
        grammar(
            "rust",
            Language::Rust,
            tree_sitter_rust::LANGUAGE.into(),
            &[tree_sitter_rust::HIGHLIGHTS_QUERY],
            &[],
        ),
        grammar(
            "sql",
            Language::Sql,
            tree_sitter_sequel::LANGUAGE.into(),
            &[tree_sitter_sequel::HIGHLIGHTS_QUERY],
            &[],
        ),
        grammar(
            "toml",
            Language::Toml,
            tree_sitter_toml_ng::LANGUAGE.into(),
            &[tree_sitter_toml_ng::HIGHLIGHTS_QUERY],
            &[],
        ),
        grammar(
            "typescript",
            Language::TypeScript,
            tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            &[
                tree_sitter_javascript::HIGHLIGHT_QUERY,
                tree_sitter_typescript::HIGHLIGHTS_QUERY,
            ],
            &[],
        ),
        grammar(
            "tsx",
            Language::Tsx,
            tree_sitter_typescript::LANGUAGE_TSX.into(),
            &[
                tree_sitter_javascript::HIGHLIGHT_QUERY,
                tree_sitter_javascript::JSX_HIGHLIGHT_QUERY,
                tree_sitter_typescript::HIGHLIGHTS_QUERY,
            ],
            &[],
        ),
        grammar(
            "xml",
            Language::Xml,
            tree_sitter_xml::LANGUAGE_XML.into(),
            &[tree_sitter_xml::XML_HIGHLIGHT_QUERY],
            &[],
        ),
        grammar(
            "yaml",
            Language::Yaml,
            tree_sitter_yaml::LANGUAGE.into(),
            &[tree_sitter_yaml::HIGHLIGHTS_QUERY],
            &[],
        ),
    ]
}
