use super::*;

fn parsed(language: Language, text: &str) -> (Syntax, Rope) {
    let rope = Rope::from_str(text);
    let mut syntax = Syntax::new(language).expect("language has a grammar");
    syntax.parse(&rope).expect("small documents parse");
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
    let mut syntax = Syntax::new(language).expect("language has a grammar");
    syntax.parse(&rope).expect("parses");
    let start = rope.byte_to_char(text.find(at).expect("insertion point"));
    for (offset, c) in snippet.chars().enumerate() {
        let change = TextChange {
            at: start + offset,
            removed: 0,
            inserted: c.to_string(),
        };
        edit_and_compare(&mut syntax, &mut rope, &change);
    }
    for offset in (0..snippet.chars().count()).rev() {
        let change = TextChange {
            at: start + offset,
            removed: 1,
            inserted: String::new(),
        };
        edit_and_compare(&mut syntax, &mut rope, &change);
    }
    assert_eq!(rope.to_string(), text);
}

fn edit_and_compare(syntax: &mut Syntax, rope: &mut Rope, change: &TextChange) {
    syntax.edit(rope, change);
    change.apply(rope);
    syntax.parse(rope).expect("parses");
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
                (layer.grammar, ranges, layer.tree.root_node().to_sexp())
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
    edit_and_compare(&mut syntax, &mut rope, &change);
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
    let mut syntax = Syntax::new(Language::Rust).expect("Rust has a grammar");
    syntax.parse(&rope).expect("parses");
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
    syntax.parse(&rope).expect("parses");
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
    syntax.parse(&rope).expect("parses");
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
    let syntax = Syntax::new(Language::Rust).expect("Rust has a grammar");
    let rope = Rope::from_str("\"abc\"");
    assert_eq!(syntax.context_at(&rope, 2), code(Language::Rust));
}

// Limits and threads

#[test]
fn plain_text_and_ini_have_no_syntax() {
    assert!(Syntax::new(Language::PlainText).is_none());
    assert!(Syntax::new(Language::Ini).is_none());
}

#[test]
fn documents_above_the_size_limit_get_no_tree() {
    let line = "let x = 1; // filler line for the size limit test\n";
    let text = line.repeat(Syntax::MAX_BYTES / line.len() + 1);
    let rope = Rope::from_str(&text);
    let mut syntax = Syntax::new(Language::Rust).expect("Rust has a grammar");
    assert_eq!(
        syntax.parse(&rope),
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
    let mut syntax = Syntax::new(Language::Rust).expect("Rust has a grammar");
    assert!(syntax.parse(&rope).is_err());
    let change = TextChange {
        at: 0,
        removed: rope.len_chars(),
        inserted: "fn a() {}".into(),
    };
    syntax.edit(&rope, &change);
    change.apply(&mut rope);
    syntax.parse(&rope).expect("parses");
    assert_eq!(
        highlights_of(&syntax, &rope, "fn"),
        vec![Some(Highlight::Keyword); 2]
    );
}

// Threads

#[test]
fn syntax_can_parse_on_a_background_thread() {
    let rope = Rope::from_str("fn a() {}\n");
    let mut syntax = Syntax::new(Language::Rust).expect("Rust has a grammar");
    let worker_rope = rope.clone();
    let syntax = std::thread::spawn(move || {
        syntax.parse(&worker_rope).expect("parses");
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
fn a_parse_result_can_be_shared_between_threads() {
    fn shareable<T: Send + Sync + Clone>() {}
    shareable::<SyntaxTree>();
}
