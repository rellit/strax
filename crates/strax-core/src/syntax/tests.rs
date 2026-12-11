use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use super::*;

#[path = "../../tests/support/native_grammars.rs"]
mod native_grammars;

/// The grammars all syntax tests share, so each is built once per run:
/// compiled in from the grammar crates, or, if the environment variable
/// `STRAX_GRAMMARS` names a folder built by `cargo xtask build-grammars`,
/// the WebAssembly grammars from there. CI runs the tests both ways.
pub(crate) fn grammars() -> &'static Grammars {
    static GRAMMARS: OnceLock<Grammars> = OnceLock::new();
    GRAMMARS.get_or_init(|| match std::env::var_os("STRAX_GRAMMARS") {
        Some(dir) => Grammars::new(vec![PathBuf::from(dir)]),
        None => Grammars::with_native(native_grammars::native_grammars()),
    })
}

/// A parser for the shared grammars, as the syntax thread has one.
fn parser() -> SyntaxParser {
    SyntaxParser::new(grammars().clone())
}

/// `text` parsed in `language`, with a parser of its own.
fn parsed(language: Language, text: &str) -> (Syntax, Rope) {
    let rope = Rope::from_str(text);
    let mut parser = parser();
    let mut syntax = Syntax::new(&mut parser, language).expect("language has a grammar");
    syntax
        .parse(&mut parser, &rope)
        .expect("small documents parse");
    (syntax, rope)
}

/// The highlight of each char of the first occurrence of `needle`.
fn highlights_of(syntax: &Syntax, rope: &Rope, needle: &str) -> Vec<Option<Highlight>> {
    let text = rope.to_string();
    let byte = text
        .find(needle)
        .unwrap_or_else(|| panic!("{needle:?} not in text"));
    let start = rope.byte_to_char(byte);
    let line = rope.char_to_line(start);
    let column = start - rope.line_to_char(line);
    let spans = syntax.highlight_lines(rope, line..line + 1).remove(0);
    (column..column + needle.chars().count())
        .map(|column| {
            spans
                .iter()
                .find(|span| span.start <= column && column < span.end)
                .map(|span| span.highlight)
        })
        .collect()
}

fn assert_highlighted(language: Language, text: &str, needle: &str, expected: Highlight) {
    let (syntax, rope) = parsed(language, text);
    let found = highlights_of(&syntax, &rope, needle);
    assert!(
        found.iter().all(|highlight| *highlight == Some(expected)),
        "{language:?}: {needle:?} should be {expected:?}, is {found:?}"
    );
}

fn context(language: Language, text_with_cursor: &str) -> Context {
    let cursor = text_with_cursor
        .find('|')
        .expect("text marks the cursor with |");
    let text = text_with_cursor.replacen('|', "", 1);
    let (syntax, rope) = parsed(language, &text);
    syntax.context_at(&rope, rope.byte_to_char(cursor))
}

fn code(language: Language) -> Context {
    Context {
        language,
        scope: Scope::Code,
    }
}

fn in_scope(language: Language, scope: Scope) -> Context {
    Context { language, scope }
}

// Highlighting

/// A language, a text in it, and pieces of the text with their highlight.
type HighlightCase = (Language, &'static str, &'static [(&'static str, Highlight)]);

#[test]
fn keywords_strings_and_comments_are_highlighted_in_every_language() {
    use Highlight::{Comment, Keyword, String as Str};
    let cases: &[HighlightCase] = &[
        (
            Language::Bash,
            "# note\nif true; then echo \"hi\"; fi\n",
            &[("# note", Comment), ("if", Keyword), ("\"hi\"", Str)],
        ),
        (
            Language::C,
            "/* note */\nint main(void) { return \"x\"[0]; }\n",
            &[("/* note */", Comment), ("return", Keyword), ("\"x\"", Str)],
        ),
        (
            Language::Cpp,
            "// note\nnamespace a { auto s = \"x\"; }\n",
            &[("// note", Comment), ("namespace", Keyword), ("\"x\"", Str)],
        ),
        (
            Language::CSharp,
            "// note\nclass A { string s = \"x\"; }\n",
            &[("// note", Comment), ("class", Keyword), ("\"x\"", Str)],
        ),
        (
            Language::Css,
            "/* note */\n@media screen { a::before { content: \"x\"; } }\n",
            &[("/* note */", Comment), ("@media", Keyword), ("\"x\"", Str)],
        ),
        (
            Language::Go,
            "// note\npackage main\nvar s = \"x\"\n",
            &[("// note", Comment), ("package", Keyword), ("\"x\"", Str)],
        ),
        (
            Language::Html,
            "<!-- note -->\n<p class=\"xy\">hi</p>\n",
            // tree-sitter-html highlights the value without its quotes.
            &[("<!-- note -->", Comment), ("xy", Str)],
        ),
        (
            Language::Java,
            "// note\nclass A { String s = \"x\"; }\n",
            &[("// note", Comment), ("class", Keyword), ("\"x\"", Str)],
        ),
        (
            Language::JavaScript,
            "// note\nconst s = \"x\";\n",
            &[("// note", Comment), ("const", Keyword), ("\"x\"", Str)],
        ),
        (Language::Json, "{\"key\": \"x\"}\n", &[("\"x\"", Str)]),
        (
            Language::Php,
            "<?php\n// note\necho \"x\";\n",
            &[("// note", Comment), ("echo", Keyword), ("\"x\"", Str)],
        ),
        (
            Language::Python,
            "# note\ndef f():\n    return 'x'\n",
            &[("# note", Comment), ("def", Keyword), ("'x'", Str)],
        ),
        (
            Language::Ruby,
            "# note\ndef f\n  \"x\"\nend\n",
            &[("# note", Comment), ("def", Keyword), ("\"x\"", Str)],
        ),
        (
            Language::Rust,
            "// note\nfn main() { let s = \"x\"; }\n",
            &[("// note", Comment), ("fn", Keyword), ("\"x\"", Str)],
        ),
        (
            Language::Sql,
            "-- note\nSELECT 'x' FROM t;\n",
            &[("-- note", Comment), ("SELECT", Keyword), ("'x'", Str)],
        ),
        (
            Language::Toml,
            "# note\nkey = \"x\"\n",
            &[("# note", Comment), ("\"x\"", Str)],
        ),
        (
            Language::TypeScript,
            "// note\ninterface A { s: string }\nconst x = \"y\";\n",
            &[("// note", Comment), ("interface", Keyword), ("\"y\"", Str)],
        ),
        (
            Language::Tsx,
            "// note\nconst a = <div className=\"x\">hi</div>;\n",
            &[("// note", Comment), ("const", Keyword), ("\"x\"", Str)],
        ),
        (
            Language::Xml,
            "<?xml version=\"1.0\"?>\n<!-- note -->\n<a href=\"xy\"/>\n",
            // tree-sitter-xml highlights quotes as punctuation.
            &[("<!-- note -->", Comment), ("xy", Str)],
        ),
        (
            Language::Yaml,
            "# note\nkey: \"x\"\n",
            &[("# note", Comment), ("\"x\"", Str)],
        ),
    ];
    for (language, text, expectations) in cases {
        for (needle, highlight) in *expectations {
            assert_highlighted(*language, text, needle, *highlight);
        }
    }
}

#[test]
fn markup_tags_and_attributes_are_highlighted() {
    let text = "<p class=\"x\">hi</p>\n";
    assert_highlighted(Language::Html, text, "p", Highlight::Tag);
    assert_highlighted(Language::Html, text, "class", Highlight::Attribute);
    let jsx = "const a = <div className=\"x\">hi</div>;\n";
    assert_highlighted(Language::JavaScript, jsx, "div", Highlight::Tag);
    assert_highlighted(Language::JavaScript, jsx, "className", Highlight::Attribute);
}

#[test]
fn markdown_headings_emphasis_and_links_are_highlighted() {
    let text = "# Title\n\nSome *word* and [link](https://example.org).\n";
    assert_highlighted(Language::Markdown, text, "Title", Highlight::Heading);
    assert_highlighted(Language::Markdown, text, "word", Highlight::Emphasis);
    assert_highlighted(Language::Markdown, text, "link", Highlight::Link);
}

#[test]
fn an_escape_inside_a_string_keeps_its_own_highlight() {
    let text = "fn main() { let s = \"a\\nb\"; }\n";
    assert_highlighted(Language::Rust, text, "\\n", Highlight::Escape);
    assert_highlighted(Language::Rust, text, "\"a", Highlight::String);
}

#[test]
fn a_specific_pattern_wins_over_a_generic_one() {
    // Go lists `(identifier) @variable` after the call pattern, JavaScript
    // before it; in both a called name is a function.
    let go = "package main\nfunc main() { work() }\n";
    assert_highlighted(Language::Go, go, "work", Highlight::Function);
    let javascript = "work();\n";
    assert_highlighted(
        Language::JavaScript,
        javascript,
        "work",
        Highlight::Function,
    );
}

#[test]
fn spans_count_columns_in_chars() {
    let (syntax, rope) = parsed(Language::Rust, "let ä = \"ö\"; // ü\n");
    let spans = syntax.highlight_lines(&rope, 0..1).remove(0);
    let string = spans
        .iter()
        .find(|span| span.highlight == Highlight::String)
        .expect("a string span");
    assert_eq!((string.start, string.end), (8, 11));
}

#[test]
fn spans_leave_out_line_endings() {
    let (syntax, rope) = parsed(Language::Rust, "/* a\r\nb */\r\n");
    let lines = syntax.highlight_lines(&rope, 0..2);
    assert_eq!(lines[0].last().map(|span| span.end), Some(4));
    assert_eq!(lines[1].last().map(|span| span.end), Some(4));
}

#[test]
fn lines_past_the_end_are_left_out() {
    let (syntax, rope) = parsed(Language::Rust, "fn a() {}\nfn b() {}");
    assert_eq!(syntax.highlight_lines(&rope, 1..50).len(), 1);
    assert!(syntax.highlight_lines(&rope, 7..9).is_empty());
}

#[test]
fn a_rope_that_does_not_match_the_tree_does_not_panic() {
    let (syntax, _) = parsed(Language::Rust, "fn main() { let s = \"äöü\"; }\n// end\n");
    let other = Rope::from_str("ä");
    syntax.highlight_lines(&other, 0..10);
    syntax.context_at(&other, 5);
}

// Embedded languages

#[test]
fn javascript_in_a_script_element_is_highlighted() {
    let text = "<p>x</p>\n<script>\nconst a = 'x';\n</script>\n";
    assert_highlighted(Language::Html, text, "const", Highlight::Keyword);
    assert_highlighted(Language::Html, text, "'x'", Highlight::String);
}

#[test]
fn css_in_a_style_element_is_highlighted() {
    let text = "<style>\n/* note */ a { color: red; }\n</style>\n";
    assert_highlighted(Language::Html, text, "/* note */", Highlight::Comment);
    assert_highlighted(Language::Html, text, "color", Highlight::Property);
}

#[test]
fn a_fenced_code_block_in_markdown_is_highlighted() {
    let text = "# Code\n\n```rust\nfn main() {}\n```\n";
    assert_highlighted(Language::Markdown, text, "fn", Highlight::Keyword);
}

#[test]
fn html_around_php_is_highlighted() {
    let text = "<p class=\"x\"><?php echo 'y'; ?></p>\n";
    assert_highlighted(Language::Php, text, "class", Highlight::Attribute);
    assert_highlighted(Language::Php, text, "echo", Highlight::Keyword);
}

// Incremental parsing

/// Types `snippet` char by char at `at`, then deletes it again with
/// backspace, re-parsing after every key and comparing with a fresh parse.
fn type_and_delete(language: Language, text: &str, at: &str, snippet: &str) {
    let mut rope = Rope::from_str(text);
    let mut parser = parser();
    let mut syntax = Syntax::new(&mut parser, language).expect("language has a grammar");
    syntax.parse(&mut parser, &rope).expect("parses");
    let start = rope.byte_to_char(text.find(at).expect("insertion point"));
    for (offset, c) in snippet.chars().enumerate() {
        let change = TextChange {
            at: start + offset,
            removed: 0,
            inserted: c.to_string(),
        };
        edit_and_compare(&mut parser, &mut syntax, &mut rope, &change);
    }
    for offset in (0..snippet.chars().count()).rev() {
        let change = TextChange {
            at: start + offset,
            removed: 1,
            inserted: String::new(),
        };
        edit_and_compare(&mut parser, &mut syntax, &mut rope, &change);
    }
    assert_eq!(rope.to_string(), text);
}

/// Records `change`, applies it and re-parses, then compares with a fresh
/// parse by a parser of its own.
fn edit_and_compare(
    parser: &mut SyntaxParser,
    syntax: &mut Syntax,
    rope: &mut Rope,
    change: &TextChange,
) {
    syntax.edit(rope, change);
    change.apply(rope);
    syntax.parse(parser, rope).expect("parses");
    assert_same_as_fresh_parse(syntax, rope);
}

fn assert_same_as_fresh_parse(syntax: &Syntax, rope: &Rope) {
    let (fresh, _) = parsed(syntax.language(), &rope.to_string());
    let sexp = |syntax: &Syntax| {
        syntax
            .tree
            .layers
            .iter()
            .map(|layer| {
                let ranges: Vec<_> = layer
                    .ranges
                    .iter()
                    .map(|r| r.start_byte..r.end_byte)
                    .collect();
                (
                    layer.grammar.serial,
                    ranges,
                    layer.tree.root_node().to_sexp(),
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        sexp(syntax),
        sexp(&fresh),
        "after editing to {:?}",
        rope.to_string()
    );
    let lines = 0..rope.len_lines();
    assert_eq!(
        syntax.highlight_lines(rope, lines.clone()),
        fresh.highlight_lines(rope, lines)
    );
}

#[test]
fn incremental_parsing_gives_the_same_result_as_a_fresh_parse() {
    let text = "fn a() {\r\n    let x = \"ä\";\r\n}\r\n\r\nfn b() {}\r\n";
    let snippet = "\n// Grüße 🦀\nfn c(y: u8) -> &'static str {\n    \"é\\n\"\n}\n";
    type_and_delete(Language::Rust, text, "\r\nfn b", snippet);
}

#[test]
fn incremental_parsing_keeps_embedded_languages_in_step() {
    let text = "<p>a</p>\n<script>\nlet x = 1;\n</script>\n<p>b</p>\n";
    type_and_delete(Language::Html, text, "let", "const ä = 'ö'; ");
    type_and_delete(
        Language::Html,
        text,
        "<p>b",
        "<style>a { color: red; }</style>\n",
    );
    type_and_delete(Language::Html, text, "script>\nlet", "x");
}

#[test]
fn incremental_parsing_follows_markdown_code_blocks() {
    let text = "# A\n\nText *one*.\n\n```rust\nfn x() {}\n```\n";
    type_and_delete(
        Language::Markdown,
        text,
        "Text",
        "```js\nlet a = 1;\n```\n\n",
    );
}

#[test]
fn changing_the_language_of_a_code_block_changes_its_grammar() {
    let text = "Text\n\n```rust\nfn x() {}\n```\n";
    let (mut syntax, mut rope) = parsed(Language::Markdown, text);
    let change = TextChange {
        at: rope.byte_to_char(text.find("rust").expect("fence language")),
        removed: "rust".len(),
        inserted: "python".into(),
    };
    edit_and_compare(&mut parser(), &mut syntax, &mut rope, &change);
    assert_eq!(
        syntax
            .context_at(&rope, rope.len_chars() - "x() {}\n```\n".len())
            .language,
        Language::Python
    );
}

#[test]
fn several_changes_can_be_recorded_before_a_parse() {
    let mut rope = Rope::from_str("fn a() {}\nfn b() {}\n");
    let mut parser = parser();
    let mut syntax = Syntax::new(&mut parser, Language::Rust).expect("Rust has a grammar");
    syntax.parse(&mut parser, &rope).expect("parses");
    for change in [
        TextChange {
            at: 0,
            removed: 0,
            inserted: "pub ".into(),
        },
        TextChange {
            at: 14,
            removed: 9,
            inserted: "const C: u8 = 1;".into(),
        },
    ] {
        syntax.edit(&rope, &change);
        change.apply(&mut rope);
    }
    syntax.parse(&mut parser, &rope).expect("parses");
    assert_eq!(rope.to_string(), "pub fn a() {}\nconst C: u8 = 1;\n");
    assert_same_as_fresh_parse(&syntax, &rope);
}

#[test]
fn a_change_that_does_not_fit_the_text_is_ignored() {
    let (mut syntax, rope) = parsed(Language::Rust, "fn a() {}\n");
    let change = TextChange {
        at: 5,
        removed: 100,
        inserted: "x".into(),
    };
    syntax.edit(&rope, &change);
    syntax.parse(&mut parser(), &rope).expect("parses");
    assert_same_as_fresh_parse(&syntax, &rope);
}

// Context

#[test]
fn context_inside_a_string_is_string() {
    let rust = in_scope(Language::Rust, Scope::String);
    assert_eq!(context(Language::Rust, "let s = \"ab|c\";"), rust);
    assert_eq!(context(Language::Rust, "let s = \"|\";"), rust);
    assert_eq!(
        context(Language::Python, "s = 'a|'"),
        in_scope(Language::Python, Scope::String)
    );
}

#[test]
fn context_next_to_the_quotes_of_a_string_is_code() {
    assert_eq!(
        context(Language::Rust, "let s = |\"abc\";"),
        code(Language::Rust)
    );
    assert_eq!(
        context(Language::Rust, "let s = \"abc\"|;"),
        code(Language::Rust)
    );
}

#[test]
fn context_inside_a_comment_is_comment() {
    let comment = in_scope(Language::Rust, Scope::Comment);
    assert_eq!(context(Language::Rust, "// a|b\nfn x() {}"), comment);
    assert_eq!(context(Language::Rust, "/* a|b */"), comment);
}

#[test]
fn context_at_the_end_of_a_line_comment_is_comment() {
    assert_eq!(
        context(Language::Rust, "fn x() {} // note|\nfn y() {}"),
        in_scope(Language::Rust, Scope::Comment)
    );
    assert_eq!(
        context(Language::Python, "x = 1  # note|"),
        in_scope(Language::Python, Scope::Comment)
    );
}

#[test]
fn context_after_a_block_comment_is_code() {
    assert_eq!(context(Language::Rust, "/* note */|"), code(Language::Rust));
}

#[test]
fn context_inside_a_markup_tag_is_tag() {
    let tag = in_scope(Language::Html, Scope::Tag);
    assert_eq!(context(Language::Html, "<div |class=\"a\"></div>"), tag);
    assert_eq!(context(Language::Html, "<div|></div>"), tag);
    assert_eq!(
        context(Language::Xml, "<a |x=\"1\"/>"),
        in_scope(Language::Xml, Scope::Tag)
    );
    assert_eq!(
        context(Language::Tsx, "const a = <div |className=\"x\" />;"),
        in_scope(Language::Tsx, Scope::Tag)
    );
}

#[test]
fn context_between_markup_tags_is_code() {
    assert_eq!(
        context(Language::Html, "<div>|</div>"),
        code(Language::Html)
    );
    assert_eq!(context(Language::Html, "<p>a|b</p>"), code(Language::Html));
}

#[test]
fn context_inside_an_attribute_value_is_string() {
    assert_eq!(
        context(Language::Html, "<div class=\"a|\"></div>"),
        in_scope(Language::Html, Scope::String)
    );
}

#[test]
fn context_inside_a_script_element_is_javascript() {
    assert_eq!(
        context(Language::Html, "<script>\nif (a |) {}\n</script>"),
        code(Language::JavaScript)
    );
    assert_eq!(
        context(Language::Html, "<script>let s = 'a|';</script>"),
        in_scope(Language::JavaScript, Scope::String)
    );
}

#[test]
fn context_inside_an_empty_script_element_is_javascript() {
    assert_eq!(
        context(Language::Html, "<script>|</script>"),
        code(Language::JavaScript)
    );
}

#[test]
fn context_inside_a_style_element_is_css() {
    assert_eq!(
        context(Language::Html, "<style>a { color: |red; }</style>"),
        code(Language::Css)
    );
    assert_eq!(
        context(Language::Html, "<style>|</style>"),
        code(Language::Css)
    );
}

#[test]
fn context_in_code_embedded_in_a_string_is_code() {
    assert_eq!(
        context(Language::JavaScript, "let s = `a ${b|} c`;"),
        code(Language::JavaScript)
    );
    assert_eq!(
        context(Language::Python, "s = f'a {b|} c'"),
        code(Language::Python)
    );
}

#[test]
fn context_in_a_markdown_code_block_is_its_language() {
    assert_eq!(
        context(Language::Markdown, "# A\n\n```python\nx = '|'\n```\n"),
        in_scope(Language::Python, Scope::String)
    );
}

#[test]
fn context_without_a_parse_is_the_document_language() {
    let syntax = Syntax::new(&mut parser(), Language::Rust).expect("Rust has a grammar");
    let rope = Rope::from_str("\"abc\"");
    assert_eq!(syntax.context_at(&rope, 2), code(Language::Rust));
}

// Limits and threads

#[test]
fn plain_text_and_ini_have_no_syntax() {
    for (language, id) in [(Language::PlainText, "text"), (Language::Ini, "ini")] {
        assert_eq!(
            Syntax::new(&mut parser(), language).err(),
            Some(GrammarError::NotFound { id: id.into() })
        );
    }
}

#[test]
fn documents_above_the_size_limit_get_no_tree() {
    let line = "let x = 1; // filler line for the size limit test\n";
    let text = line.repeat(Syntax::MAX_BYTES / line.len() + 1);
    let rope = Rope::from_str(&text);
    let mut parser = parser();
    let mut syntax = Syntax::new(&mut parser, Language::Rust).expect("Rust has a grammar");
    assert_eq!(
        syntax.parse(&mut parser, &rope),
        Err(SyntaxError::TooLarge {
            bytes: rope.len_bytes()
        })
    );
    assert!(syntax.tree().is_empty());
    assert!(
        syntax
            .highlight_lines(&rope, 0..10)
            .iter()
            .all(Vec::is_empty)
    );
}

#[test]
fn a_document_shrinking_below_the_size_limit_is_parsed_again() {
    let mut rope = Rope::from_str(&"x".repeat(Syntax::MAX_BYTES + 1));
    let mut parser = parser();
    let mut syntax = Syntax::new(&mut parser, Language::Rust).expect("Rust has a grammar");
    assert!(syntax.parse(&mut parser, &rope).is_err());
    let change = TextChange {
        at: 0,
        removed: rope.len_chars(),
        inserted: "fn a() {}".into(),
    };
    syntax.edit(&rope, &change);
    change.apply(&mut rope);
    syntax.parse(&mut parser, &rope).expect("parses");
    assert_eq!(
        highlights_of(&syntax, &rope, "fn"),
        vec![Some(Highlight::Keyword); 2]
    );
}

// Threads

#[test]
fn syntax_can_parse_on_a_background_thread() {
    let rope = Rope::from_str("fn a() {}\n");
    let mut parser = parser();
    let mut syntax = Syntax::new(&mut parser, Language::Rust).expect("Rust has a grammar");
    let worker_rope = rope.clone();
    let syntax = std::thread::spawn(move || {
        syntax.parse(&mut parser, &worker_rope).expect("parses");
        syntax
    })
    .join()
    .expect("worker finishes");
    assert_eq!(
        highlights_of(&syntax, &rope, "fn"),
        vec![Some(Highlight::Keyword); 2]
    );
}

#[test]
fn a_parse_result_and_the_grammars_can_be_shared_between_threads() {
    fn shareable<T: Send + Sync + Clone>() {}
    shareable::<SyntaxTree>();
    shareable::<Grammars>();
}

// Grammars

#[test]
fn every_grammar_compiles_its_queries() {
    let ids = grammars().ids();
    assert_eq!(ids.len(), 22);
    for id in ids {
        if let Err(error) = grammars().load(&id) {
            panic!("{error}");
        }
    }
}

#[test]
fn every_language_except_plain_text_and_ini_has_a_grammar() {
    for &language in Language::ALL {
        let expected = !matches!(language, Language::PlainText | Language::Ini);
        assert_eq!(
            Syntax::new(&mut parser(), language).is_ok(),
            expected,
            "{language:?}"
        );
    }
}

#[test]
fn injection_names_resolve_ids_extensions_and_aliases() {
    let resolve = |name: &str| grammars().injection_grammar(name).map(|id| id.to_string());
    assert_eq!(resolve("rust").as_deref(), Some("rust"));
    assert_eq!(resolve("rs").as_deref(), Some("rust"));
    assert_eq!(resolve("JS").as_deref(), Some("javascript"));
    assert_eq!(resolve("c++").as_deref(), Some("cpp"));
    assert_eq!(resolve("sh").as_deref(), Some("shell"));
    assert_eq!(resolve("SQL").as_deref(), Some("sql"));
    assert_eq!(
        resolve("markdown_inline").as_deref(),
        Some("markdown_inline")
    );
    assert_eq!(resolve("regex"), None);
    assert_eq!(resolve("../rust"), None);
}

#[test]
fn a_query_error_names_the_file_line_and_column() {
    let broken = NativeGrammar {
        id: "broken".into(),
        language: Language::Rust,
        grammar: tree_sitter_rust::LANGUAGE.into(),
        highlights: "(identifier) @variable\n\n  (no_such_node) @keyword\n".into(),
        injections: String::new(),
        tags: String::new(),
    };
    let grammars = Grammars::with_native(vec![broken]);
    let Err(GrammarError::Query {
        path, line, column, ..
    }) = grammars.load("broken")
    else {
        panic!("the query should not compile");
    };
    assert_eq!(path, std::path::Path::new("broken/highlights.scm"));
    assert_eq!((line, column), (3, 4));
}

#[test]
fn a_broken_embedded_grammar_is_reported_once_and_left_out() {
    let mut native = native_grammars::native_grammars();
    for grammar in &mut native {
        if grammar.id == "javascript" {
            grammar.highlights = "(no_such_node) @keyword".into();
        }
    }
    let mut parser = SyntaxParser::new(Grammars::with_native(native));
    let mut syntax = Syntax::new(&mut parser, Language::Html).expect("HTML has a grammar");
    let text = "<script>let a;</script>\n<script>let b;</script>\n";
    let rope = Rope::from_str(text);
    syntax
        .parse(&mut parser, &rope)
        .expect("the document still parses");
    let errors = syntax.take_grammar_errors();
    assert!(
        matches!(errors.as_slice(), [GrammarError::Query { path, .. }] if path.starts_with("javascript")),
        "{errors:?}"
    );
    assert_eq!(syntax.tree().layers.len(), 1);
    syntax.parse(&mut parser, &rope).expect("parses again");
    assert!(syntax.take_grammar_errors().is_empty());
}

// Grammar folders (WebAssembly)

/// The JSON grammar as `cargo xtask build-grammars --only json --out
/// crates/strax-core/testdata/grammars` writes it.
const JSON_GRAMMAR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/grammars/json");

/// Copies the JSON grammar folder to `root/id`, so a test can change it.
fn json_folder(root: &Path, id: &str) -> PathBuf {
    let dir = root.join(id);
    fs::create_dir_all(&dir).expect("grammar folder");
    for file in ["grammar.toml", "grammar.wasm", "highlights.scm", "LICENSE"] {
        fs::copy(Path::new(JSON_GRAMMAR).join(file), dir.join(file)).expect("copy");
    }
    dir
}

fn json_grammars(root: &Path) -> Grammars {
    json_folder(root, "json");
    Grammars::new(vec![root.to_path_buf()])
}

fn parsed_with(parser: &mut SyntaxParser, language: Language, text: &str) -> (Syntax, Rope) {
    let rope = Rope::from_str(text);
    let mut syntax = Syntax::new(parser, language).expect("grammar loads");
    syntax.parse(parser, &rope).expect("parses");
    (syntax, rope)
}

#[test]
fn a_grammar_folder_is_loaded_and_highlights() {
    let mut parser = SyntaxParser::new(Grammars::new(vec![PathBuf::from(JSON_GRAMMAR).join("..")]));
    let (syntax, rope) = parsed_with(&mut parser, Language::Json, "{\"key\": \"x\", \"n\": 12}\n");
    assert!(syntax.root.ts_language.is_wasm());
    assert_eq!(
        highlights_of(&syntax, &rope, "\"x\""),
        vec![Some(Highlight::String); 3]
    );
    assert_eq!(
        highlights_of(&syntax, &rope, "12"),
        vec![Some(Highlight::Number); 2]
    );
    assert_eq!(
        highlights_of(&syntax, &rope, "\"key\""),
        vec![Some(Highlight::Property); 5]
    );
    assert_eq!(
        syntax.context_at(&rope, 3),
        in_scope(Language::Json, Scope::String)
    );
}

#[test]
fn a_webassembly_grammar_parses_on_a_background_thread() {
    let root = tempfile::tempdir().expect("temp dir");
    let mut parser = SyntaxParser::new(json_grammars(root.path()));
    let rope = Rope::from_str("[1, 2]\n");
    let mut syntax = Syntax::new(&mut parser, Language::Json).expect("grammar loads");
    let worker_rope = rope.clone();
    let syntax = std::thread::spawn(move || {
        syntax.parse(&mut parser, &worker_rope).expect("parses");
        syntax
    })
    .join()
    .expect("worker finishes");
    assert_eq!(
        highlights_of(&syntax, &rope, "2"),
        vec![Some(Highlight::Number)]
    );
}

#[test]
fn a_grammar_is_loaded_into_the_parsers_store() {
    let root = tempfile::tempdir().expect("temp dir");
    let mut parser = SyntaxParser::new(json_grammars(root.path()));
    Syntax::new(&mut parser, Language::Json).expect("grammar loads");
    assert_eq!(parser.store_grammar_count(), 1);
}

#[test]
fn a_second_document_of_a_language_loads_nothing_again() {
    let root = tempfile::tempdir().expect("temp dir");
    let mut parser = SyntaxParser::new(json_grammars(root.path()));
    let (first, _) = parsed_with(&mut parser, Language::Json, "[1]\n");
    let (second, rope) = parsed_with(&mut parser, Language::Json, "[2]\n");
    assert!(Arc::ptr_eq(&first.root, &second.root));
    assert_eq!(parser.store_grammar_count(), 1);
    assert_eq!(
        highlights_of(&second, &rope, "2"),
        vec![Some(Highlight::Number)]
    );
}

#[test]
fn documents_in_two_languages_share_the_store() {
    let root = tempfile::tempdir().expect("temp dir");
    json_folder(root.path(), "json");
    // A second grammar: the JSON grammar again (JSON is YAML too), loaded
    // as a module of its own, with numbers as keywords to tell it apart.
    let yaml = json_folder(root.path(), "yaml");
    fs::write(
        yaml.join("grammar.toml"),
        "symbol = \"tree_sitter_json\"\n[language]\nid = \"yaml\"\n",
    )
    .expect("write");
    fs::write(yaml.join("highlights.scm"), "(number) @keyword\n").expect("write");
    let mut parser = SyntaxParser::new(Grammars::new(vec![root.path().into()]));
    let (mut json, mut json_rope) = parsed_with(&mut parser, Language::Json, "[1]\n");
    let (yaml, yaml_rope) = parsed_with(&mut parser, Language::Yaml, "[2]\n");
    // Back to the first language in the same store.
    let change = TextChange {
        at: 1,
        removed: 1,
        inserted: "3".into(),
    };
    json.edit(&json_rope, &change);
    change.apply(&mut json_rope);
    json.parse(&mut parser, &json_rope).expect("parses");
    assert_eq!(parser.store_grammar_count(), 2);
    assert_eq!(
        highlights_of(&json, &json_rope, "3"),
        vec![Some(Highlight::Number)]
    );
    assert_eq!(
        highlights_of(&yaml, &yaml_rope, "2"),
        vec![Some(Highlight::Keyword)]
    );
}

#[test]
fn a_grammar_loaded_without_a_parser_runs_in_the_parsers_store() {
    let root = tempfile::tempdir().expect("temp dir");
    let grammars = json_grammars(root.path());
    grammars.load("json").expect("grammar loads");
    let mut parser = SyntaxParser::new(grammars);
    let (syntax, rope) = parsed_with(&mut parser, Language::Json, "[5]\n");
    assert_eq!(parser.store_grammar_count(), 1);
    assert_eq!(
        highlights_of(&syntax, &rope, "5"),
        vec![Some(Highlight::Number)]
    );
}

#[test]
fn the_first_root_with_a_grammar_wins() {
    let user = tempfile::tempdir().expect("temp dir");
    let shipped = tempfile::tempdir().expect("temp dir");
    let dir = json_folder(user.path(), "json");
    fs::write(dir.join("highlights.scm"), "(number) @keyword\n").expect("write");
    json_folder(shipped.path(), "json");
    let grammars = Grammars::new(vec![user.path().into(), shipped.path().into()]);
    let mut parser = SyntaxParser::new(grammars.clone());
    let (syntax, rope) = parsed_with(&mut parser, Language::Json, "[7]\n");
    assert_eq!(
        highlights_of(&syntax, &rope, "7"),
        vec![Some(Highlight::Keyword)]
    );
    assert_eq!(grammars.ids(), vec!["json".to_string()]);
}

#[test]
fn an_embedded_grammar_is_loaded_when_a_document_needs_it() {
    let root = tempfile::tempdir().expect("temp dir");
    let dir = json_folder(root.path(), "json");
    fs::write(
        dir.join("injections.scm"),
        "((string_content) @injection.content (#set! injection.language \"numbers\"))\n",
    )
    .expect("write");
    let numbers = json_folder(root.path(), "numbers");
    let mut parser = SyntaxParser::new(Grammars::new(vec![root.path().into()]));
    // Broken until the document is opened: building the JSON grammar must
    // not load the embedded one.
    fs::write(numbers.join("grammar.wasm"), b"broken").expect("write");
    let without_strings = parsed_with(&mut parser, Language::Json, "[1]\n").0;
    drop(without_strings);
    json_folder(root.path(), "numbers");
    let (mut syntax, rope) = parsed_with(&mut parser, Language::Json, "[\"34\"]\n");
    assert!(syntax.take_grammar_errors().is_empty());
    assert_eq!(
        highlights_of(&syntax, &rope, "34"),
        vec![Some(Highlight::Number); 2]
    );
}

#[test]
fn an_embedded_language_without_a_grammar_stays_part_of_its_host() {
    let root = tempfile::tempdir().expect("temp dir");
    let dir = json_folder(root.path(), "json");
    fs::write(
        dir.join("injections.scm"),
        "((string_content) @injection.content (#set! injection.language \"javascript\"))\n",
    )
    .expect("write");
    let mut parser = SyntaxParser::new(Grammars::new(vec![root.path().into()]));
    let (mut syntax, rope) = parsed_with(&mut parser, Language::Json, "[\"let a\"]\n");
    assert!(syntax.take_grammar_errors().is_empty());
    assert_eq!(syntax.tree().layers.len(), 1);
    assert_eq!(
        highlights_of(&syntax, &rope, "let"),
        vec![Some(Highlight::String); 3]
    );
}

#[test]
fn a_broken_embedded_grammar_folder_is_reported_with_its_file() {
    let root = tempfile::tempdir().expect("temp dir");
    let dir = json_folder(root.path(), "json");
    fs::write(
        dir.join("injections.scm"),
        "((string_content) @injection.content (#set! injection.language \"numbers\"))\n",
    )
    .expect("write");
    let numbers = json_folder(root.path(), "numbers");
    fs::write(numbers.join("grammar.wasm"), b"broken").expect("write");
    let mut parser = SyntaxParser::new(Grammars::new(vec![root.path().into()]));
    let (mut syntax, _) = parsed_with(&mut parser, Language::Json, "[\"1\", \"2\"]\n");
    let errors = syntax.take_grammar_errors();
    assert!(
        matches!(errors.as_slice(), [GrammarError::Wasm { path, .. }] if *path == numbers.join("grammar.wasm")),
        "{errors:?}"
    );
}

#[test]
fn a_broken_grammar_folder_names_the_file_at_fault() {
    let root = tempfile::tempdir().expect("temp dir");
    let dir = json_folder(root.path(), "json");
    let grammars = || Grammars::new(vec![root.path().into()]);
    let error =
        |grammars: Grammars| Syntax::new(&mut SyntaxParser::new(grammars), Language::Json).err();

    fs::write(
        dir.join("highlights.scm"),
        "(number) @number\n(no_such_node) @x\n",
    )
    .expect("write");
    assert!(matches!(
        error(grammars()),
        Some(GrammarError::Query { path, line: 2, column: 2, .. }) if path == dir.join("highlights.scm")
    ));

    fs::copy(
        Path::new(JSON_GRAMMAR).join("highlights.scm"),
        dir.join("highlights.scm"),
    )
    .expect("copy");
    fs::write(dir.join("grammar.wasm"), b"\0asm but not really").expect("write");
    assert!(matches!(
        error(grammars()),
        Some(GrammarError::Wasm { path, .. }) if path == dir.join("grammar.wasm")
    ));

    fs::remove_file(dir.join("grammar.wasm")).expect("remove");
    assert!(matches!(
        error(grammars()),
        Some(GrammarError::Io { path, .. }) if path == dir.join("grammar.wasm")
    ));

    fs::write(dir.join("grammar.toml"), "symbol = \"json\"\n").expect("write");
    assert!(matches!(
        error(grammars()),
        Some(GrammarError::Manifest { path, .. }) if path == dir.join("grammar.toml")
    ));
}

#[test]
fn a_language_without_a_grammar_folder_is_not_found() {
    let root = tempfile::tempdir().expect("temp dir");
    let mut parser = SyntaxParser::new(json_grammars(root.path()));
    assert_eq!(
        Syntax::new(&mut parser, Language::Rust).err(),
        Some(GrammarError::NotFound { id: "rust".into() })
    );
    let nowhere = Grammars::new(vec![root.path().join("missing")]);
    assert!(nowhere.ids().is_empty());
    assert!(matches!(
        Syntax::new(&mut SyntaxParser::new(nowhere), Language::Json),
        Err(GrammarError::NotFound { .. })
    ));
}

#[test]
fn injection_names_cannot_reach_outside_the_roots() {
    let base = tempfile::tempdir().expect("temp dir");
    let root = base.path().join("grammars");
    json_folder(&root, "json");
    json_folder(base.path(), "outside");
    let grammars = Grammars::new(vec![root]);
    assert_eq!(grammars.injection_grammar("json").as_deref(), Some("json"));
    assert_eq!(grammars.injection_grammar("../outside"), None);
    assert_eq!(grammars.injection_grammar("JSON").as_deref(), Some("json"));
}

/// A Python document whose cursor sits inside a string that starts on an
/// earlier line: the line scan cannot see that, the tree can.
fn document_in_multiline_string() -> (crate::Document, SyntaxTree) {
    let text = "x = \"\"\"\nabc\n\"\"\"\n";
    let crate::Loaded::Text(mut document) = crate::Document::from_bytes(text.as_bytes()) else {
        panic!("test text looks binary");
    };
    document.set_language(Language::Python);
    let (syntax, _) = parsed(Language::Python, text);
    (document, syntax.tree().clone())
}

#[test]
fn a_fresh_tree_gives_the_document_its_context() {
    let (mut document, tree) = document_in_multiline_string();
    let inside = "x = \"\"\"\nab".chars().count();
    assert_eq!(document.context_at(inside).scope, Scope::Code);
    document.set_syntax_tree(tree, document.text_revision());
    assert_eq!(document.context_at(inside).scope, Scope::String);
}

#[test]
fn a_tree_of_an_older_text_is_not_used_for_the_context() {
    let (mut document, tree) = document_in_multiline_string();
    let revision = document.text_revision();
    document.set_syntax_tree(tree, revision);
    document.apply(crate::Command::InsertText("y".into()));
    let inside = "yx = \"\"\"\nab".chars().count();
    assert_eq!(document.context_at(inside).scope, Scope::Code);
}

/// The definitions of `text` as (name, kind, line, depth).
fn definitions(language: Language, text: &str) -> Vec<(String, DefinitionKind, usize, usize)> {
    let (syntax, rope) = parsed(language, text);
    let found = syntax.tree().definitions(&rope);
    found
        .into_iter()
        .map(|definition| {
            (
                definition.name,
                definition.kind,
                definition.line,
                definition.depth,
            )
        })
        .collect()
}

fn names(language: Language, text: &str) -> Vec<String> {
    let found = definitions(language, text);
    found.into_iter().map(|(name, ..)| name).collect()
}

#[test]
fn rust_functions_structs_and_traits_are_definitions() {
    let text = "struct Point { x: i32 }\n\ntrait Shape {}\n\nfn main() {\n    helper();\n}\n";
    assert_eq!(
        definitions(Language::Rust, text),
        [
            ("Point".to_string(), DefinitionKind::Class, 0, 0),
            ("Shape".to_string(), DefinitionKind::Interface, 2, 0),
            ("main".to_string(), DefinitionKind::Function, 4, 0),
        ]
    );
}

#[test]
fn a_definition_matched_by_two_patterns_is_listed_once() {
    let text = "trait Shape {\n    fn area(&self) -> f64 { 0.0 }\n}\n";
    let found = definitions(Language::Rust, text);
    assert_eq!(
        found,
        [
            ("Shape".to_string(), DefinitionKind::Interface, 0, 0),
            ("area".to_string(), DefinitionKind::Method, 1, 1),
        ]
    );
}

#[test]
fn methods_inside_a_class_are_one_level_deeper() {
    let text = "class Greeter:\n    def hello(self):\n        pass\n\ndef main():\n    pass\n";
    assert_eq!(
        definitions(Language::Python, text),
        [
            ("Greeter".to_string(), DefinitionKind::Class, 0, 0),
            ("hello".to_string(), DefinitionKind::Function, 1, 1),
            ("main".to_string(), DefinitionKind::Function, 4, 0),
        ]
    );
}

#[test]
fn calls_and_other_references_are_not_definitions() {
    let text = "fn main() {\n    helper();\n    println!(\"x\");\n}\n";
    assert_eq!(names(Language::Rust, text), ["main"]);
}

#[test]
fn the_predicates_of_a_tags_query_hold() {
    let text = "class A {\n  constructor() {}\n  run() {}\n}\n";
    assert_eq!(names(Language::JavaScript, text), ["A", "run"]);
}

#[test]
fn typescript_has_the_definitions_of_javascript_and_its_own() {
    let text = "interface Shape { size: number }\nfunction main() {}\n";
    assert_eq!(names(Language::TypeScript, text), ["Shape", "main"]);
}

#[test]
fn markdown_headings_are_definitions_with_their_level_as_depth() {
    let text =
        "# Title\n\ntext\n\n## Part *one*\n\nSetext\n------\n\n```rust\nfn hidden() {}\n```\n";
    assert_eq!(
        definitions(Language::Markdown, text),
        [
            ("Title".to_string(), DefinitionKind::Heading, 0, 0),
            ("Part *one*".to_string(), DefinitionKind::Heading, 4, 1),
            ("Setext".to_string(), DefinitionKind::Heading, 6, 1),
        ]
    );
}

#[test]
fn shell_functions_are_definitions() {
    let text = "greet() {\n  echo hi\n}\nfunction leave {\n  exit\n}\n";
    assert_eq!(names(Language::Bash, text), ["greet", "leave"]);
}

#[test]
fn javascript_in_a_script_element_brings_its_definitions() {
    let text = "<p>x</p>\n<script>\nfunction start() {}\n</script>\n";
    assert_eq!(names(Language::Html, text), ["start"]);
}

#[test]
fn a_language_without_a_tags_query_has_no_definitions() {
    assert!(names(Language::Json, "{\"a\": 1}").is_empty());
}

#[test]
fn a_definition_name_over_lines_is_joined_with_spaces() {
    let text = "Two\nlines\n===\n";
    assert_eq!(names(Language::Markdown, text), ["Two lines"]);
}

#[test]
fn a_grammar_folder_brings_its_tags_query() {
    let root = tempfile::tempdir().expect("temp dir");
    let dir = json_folder(root.path(), "json");
    fs::write(
        dir.join("tags.scm"),
        "(pair key: (string (string_content) @name)) @definition.field\n",
    )
    .expect("write");
    let mut parser = SyntaxParser::new(Grammars::new(vec![root.path().into()]));
    let (syntax, rope) = parsed_with(&mut parser, Language::Json, "{\"alpha\": 1}\n");
    let found = syntax.tree().definitions(&rope);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "alpha");
    assert_eq!(found[0].kind, DefinitionKind::Field);
}

#[test]
fn a_current_tree_comes_with_its_text_for_the_definitions() {
    let (mut document, tree) = document_in_multiline_string();
    assert!(document.current_syntax().is_none());
    document.set_syntax_tree(tree, document.text_revision());
    let (tree, text) = document.current_syntax().expect("the tree is current");
    assert_eq!(text.to_string(), document.contents());
    let found = tree.definitions(&text);
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].name.as_str(), found[0].line), ("x", 0));
}

#[test]
fn a_tree_of_an_older_text_is_not_current() {
    let (mut document, tree) = document_in_multiline_string();
    document.set_syntax_tree(tree, document.text_revision());
    document.apply(crate::Command::InsertText("y".into()));
    assert!(document.current_syntax().is_none());
}

#[test]
fn methods_of_a_rust_impl_block_belong_to_it() {
    let text = "struct Window;\n\nimpl Window {\n    fn show(&self) {}\n}\n";
    let (syntax, rope) = parsed(Language::Rust, text);
    let found = syntax.tree().definitions(&rope);
    let named: Vec<(&str, DefinitionKind, usize, Option<usize>)> = found
        .iter()
        .map(|definition| {
            let name = definition.name.as_str();
            (name, definition.kind, definition.depth, definition.parent)
        })
        .collect();
    assert_eq!(
        named,
        [
            ("Window", DefinitionKind::Class, 0, None),
            ("Window", DefinitionKind::Implementation, 0, None),
            ("show", DefinitionKind::Method, 1, Some(1)),
        ]
    );
}
