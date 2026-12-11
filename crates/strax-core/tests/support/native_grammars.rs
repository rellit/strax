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
        tags: String::new(),
    }
}

/// The grammar with the tags queries for the function list, joined like
/// the highlight queries.
fn with_tags(mut grammar: NativeGrammar, tags: &[&str]) -> NativeGrammar {
    grammar.tags = tags.join("\n");
    grammar
}

/// The highlights of tree-sitter-pascal 0.10.2, which the crate does not
/// export; a verbatim copy (MIT, see the file's header).
const PASCAL_HIGHLIGHTS_QUERY: &str = include_str!("pascal-highlights.scm");

/// Strax's own tags queries for grammars that ship none.
const MARKDOWN_TAGS_QUERY: &str = include_str!("../../../../grammars/queries/markdown/tags.scm");
const SHELL_TAGS_QUERY: &str = include_str!("../../../../grammars/queries/shell/tags.scm");
const RUST_TAGS_QUERY: &str = include_str!("../../../../grammars/queries/rust/tags.scm");

/// All 36 grammars of the 34 grammar crates.
pub fn native_grammars() -> Vec<NativeGrammar> {
    vec![
        with_tags(
            grammar(
                "shell",
                Language::Bash,
                tree_sitter_bash::LANGUAGE.into(),
                &[tree_sitter_bash::HIGHLIGHT_QUERY],
                &[],
            ),
            &[SHELL_TAGS_QUERY],
        ),
        with_tags(
            grammar(
                "c",
                Language::C,
                tree_sitter_c::LANGUAGE.into(),
                &[tree_sitter_c::HIGHLIGHT_QUERY],
                &[],
            ),
            &[tree_sitter_c::TAGS_QUERY],
        ),
        with_tags(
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
            &[tree_sitter_cpp::TAGS_QUERY],
        ),
        with_tags(
            grammar(
                "csharp",
                Language::CSharp,
                tree_sitter_c_sharp::LANGUAGE.into(),
                &[tree_sitter_c_sharp::HIGHLIGHTS_QUERY],
                &[],
            ),
            &[tree_sitter_c_sharp::TAGS_QUERY],
        ),
        grammar(
            "css",
            Language::Css,
            tree_sitter_css::LANGUAGE.into(),
            &[tree_sitter_css::HIGHLIGHTS_QUERY],
            &[],
        ),
        with_tags(
            grammar(
                "go",
                Language::Go,
                tree_sitter_go::LANGUAGE.into(),
                &[tree_sitter_go::HIGHLIGHTS_QUERY],
                &[],
            ),
            &[tree_sitter_go::TAGS_QUERY],
        ),
        grammar(
            "html",
            Language::Html,
            tree_sitter_html::LANGUAGE.into(),
            &[tree_sitter_html::HIGHLIGHTS_QUERY],
            &[tree_sitter_html::INJECTIONS_QUERY],
        ),
        with_tags(
            grammar(
                "java",
                Language::Java,
                tree_sitter_java::LANGUAGE.into(),
                &[tree_sitter_java::HIGHLIGHTS_QUERY],
                &[],
            ),
            &[tree_sitter_java::TAGS_QUERY],
        ),
        with_tags(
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
            &[tree_sitter_javascript::TAGS_QUERY],
        ),
        grammar(
            "json",
            Language::Json,
            tree_sitter_json::LANGUAGE.into(),
            &[tree_sitter_json::HIGHLIGHTS_QUERY],
            &[],
        ),
        with_tags(
            grammar(
                "markdown",
                Language::Markdown,
                tree_sitter_md::LANGUAGE.into(),
                &[tree_sitter_md::HIGHLIGHT_QUERY_BLOCK],
                &[tree_sitter_md::INJECTION_QUERY_BLOCK],
            ),
            &[MARKDOWN_TAGS_QUERY],
        ),
        grammar(
            "markdown_inline",
            Language::Markdown,
            tree_sitter_md::INLINE_LANGUAGE.into(),
            &[tree_sitter_md::HIGHLIGHT_QUERY_INLINE],
            &[tree_sitter_md::INJECTION_QUERY_INLINE],
        ),
        with_tags(
            grammar(
                "php",
                Language::Php,
                tree_sitter_php::LANGUAGE_PHP.into(),
                &[tree_sitter_php::HIGHLIGHTS_QUERY],
                &[tree_sitter_php::INJECTIONS_QUERY, PHP_TEXT_INJECTION_QUERY],
            ),
            &[tree_sitter_php::TAGS_QUERY],
        ),
        with_tags(
            grammar(
                "python",
                Language::Python,
                tree_sitter_python::LANGUAGE.into(),
                &[tree_sitter_python::HIGHLIGHTS_QUERY],
                &[],
            ),
            &[tree_sitter_python::TAGS_QUERY],
        ),
        with_tags(
            grammar(
                "ruby",
                Language::Ruby,
                tree_sitter_ruby::LANGUAGE.into(),
                &[tree_sitter_ruby::HIGHLIGHTS_QUERY],
                &[],
            ),
            &[tree_sitter_ruby::TAGS_QUERY],
        ),
        with_tags(
            grammar(
                "rust",
                Language::Rust,
                tree_sitter_rust::LANGUAGE.into(),
                &[tree_sitter_rust::HIGHLIGHTS_QUERY],
                &[],
            ),
            &[tree_sitter_rust::TAGS_QUERY, RUST_TAGS_QUERY],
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
        with_tags(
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
            &[
                tree_sitter_javascript::TAGS_QUERY,
                tree_sitter_typescript::TAGS_QUERY,
            ],
        ),
        with_tags(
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
            &[
                tree_sitter_javascript::TAGS_QUERY,
                tree_sitter_typescript::TAGS_QUERY,
            ],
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
        // GOAL.md, M32.
        grammar(
            "batch",
            Language::Batch,
            tree_sitter_batch::LANGUAGE.into(),
            &[tree_sitter_batch::HIGHLIGHTS_QUERY],
            &[],
        ),
        grammar(
            "cmake",
            Language::CMake,
            tree_sitter_cmake::LANGUAGE.into(),
            &[tree_sitter_cmake::HIGHLIGHTS_QUERY],
            &[],
        ),
        with_tags(
            grammar(
                "dart",
                Language::Dart,
                tree_sitter_dart::LANGUAGE.into(),
                &[tree_sitter_dart::HIGHLIGHTS_QUERY],
                &[],
            ),
            &[tree_sitter_dart::TAGS_QUERY],
        ),
        grammar(
            "diff",
            Language::Diff,
            tree_sitter_diff::LANGUAGE.into(),
            &[tree_sitter_diff::HIGHLIGHTS_QUERY],
            &[],
        ),
        with_tags(
            grammar(
                "elixir",
                Language::Elixir,
                tree_sitter_elixir::LANGUAGE.into(),
                &[tree_sitter_elixir::HIGHLIGHTS_QUERY],
                &[],
            ),
            &[tree_sitter_elixir::TAGS_QUERY],
        ),
        grammar(
            "haskell",
            Language::Haskell,
            tree_sitter_haskell::LANGUAGE.into(),
            &[tree_sitter_haskell::HIGHLIGHTS_QUERY],
            &[],
        ),
        grammar(
            "ini",
            Language::Ini,
            tree_sitter_ini::LANGUAGE.into(),
            &[tree_sitter_ini::HIGHLIGHTS_QUERY],
            &[],
        ),
        with_tags(
            grammar(
                "lua",
                Language::Lua,
                tree_sitter_lua::LANGUAGE.into(),
                &[tree_sitter_lua::HIGHLIGHTS_QUERY],
                &[],
            ),
            &[tree_sitter_lua::TAGS_QUERY],
        ),
        grammar(
            "makefile",
            Language::Makefile,
            tree_sitter_make::LANGUAGE.into(),
            &[tree_sitter_make::HIGHLIGHTS_QUERY],
            &[],
        ),
        grammar(
            "pascal",
            Language::Pascal,
            tree_sitter_pascal::LANGUAGE.into(),
            &[PASCAL_HIGHLIGHTS_QUERY],
            &[],
        ),
        grammar(
            "powershell",
            Language::PowerShell,
            tree_sitter_powershell::LANGUAGE.into(),
            &[tree_sitter_powershell::HIGHLIGHTS_QUERY],
            &[],
        ),
        with_tags(
            grammar(
                "r",
                Language::R,
                tree_sitter_r::LANGUAGE.into(),
                &[tree_sitter_r::HIGHLIGHTS_QUERY],
                &[],
            ),
            &[tree_sitter_r::TAGS_QUERY],
        ),
        with_tags(
            grammar(
                "swift",
                Language::Swift,
                tree_sitter_swift::LANGUAGE.into(),
                &[tree_sitter_swift::HIGHLIGHTS_QUERY],
                &[],
            ),
            &[tree_sitter_swift::TAGS_QUERY],
        ),
        grammar(
            "zig",
            Language::Zig,
            tree_sitter_zig::LANGUAGE.into(),
            &[tree_sitter_zig::HIGHLIGHTS_QUERY],
            &[],
        ),
    ]
}
