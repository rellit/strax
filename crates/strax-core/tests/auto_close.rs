//! Automatic closing of brackets, quotes and tags (docs/KONZEPT-LANG.md,
//! "Automatisches Schließen von Klammern, Anführungszeichen und Tags").
//! Every test: key sequence → text and cursors, in the notation of
//! `common/mod.rs`.

mod common;

use common::{doc, render, typed};
use strax_core::{Command, Document, Indentation, Language};

fn doc_in(language: Language, marked: &str) -> Document {
    let mut document = doc(marked);
    document.set_language(language);
    document.set_indentation(Indentation::Spaces(4));
    document
}

fn type_in(language: Language, marked: &str, text: &str) -> String {
    let mut document = doc_in(language, marked);
    for command in typed(text) {
        document.apply(command);
    }
    render(&document)
}

fn run_in(language: Language, marked: &str, commands: impl IntoIterator<Item = Command>) -> String {
    let mut document = doc_in(language, marked);
    for command in commands {
        document.apply(command);
    }
    render(&document)
}

// Criteria from the concept -------------------------------------------------

#[test]
fn xml_an_opening_tag_gets_its_closing_tag() {
    assert_eq!(type_in(Language::Xml, "|", "<head>"), "<head>|</head>");
}

#[test]
fn xml_attributes_stay_in_the_opening_tag() {
    // `=` adds both quotes; the closing one is typed over.
    assert_eq!(
        type_in(Language::Xml, "|", "<a href=x\">"),
        "<a href=\"x\">|</a>"
    );
}

#[test]
fn xml_a_self_closing_tag_gets_no_closing_tag() {
    assert_eq!(type_in(Language::Xml, "|", "<br/>"), "<br/>|");
}

#[test]
fn typing_the_angle_bracket_over_the_inserted_one_closes_the_tag() {
    let mut document = doc_in(Language::Xml, "|");
    for command in typed("<b") {
        document.apply(command);
    }
    assert_eq!(render(&document), "<b|>");
    document.apply(Command::InsertText(">".into()));
    assert_eq!(render(&document), "<b>|</b>");
}

#[test]
fn html_void_elements_get_no_closing_tag() {
    assert_eq!(type_in(Language::Html, "|", "<br>"), "<br>|");
    assert_eq!(
        type_in(Language::Html, "|", "<img src=a.png\">"),
        "<img src=\"a.png\">|"
    );
}

#[test]
fn html_inside_script_a_less_than_gets_no_angle_bracket() {
    let result = type_in(Language::Html, "<script>\nif (|)\n</script>", "a <");
    assert_eq!(result, "<script>\nif (a <|)\n</script>");
}

#[test]
fn slash_after_less_than_closes_the_innermost_open_element() {
    let result = type_in(Language::Html, "<ul>\n  <li>x\n  |", "</");
    assert_eq!(result, "<ul>\n  <li>x\n  </li>|");
}

#[test]
fn slash_closes_open_elements_through_several_levels() {
    let mut document = doc_in(Language::Xml, "<a><b><c></c>|");
    for command in typed("</") {
        document.apply(command);
    }
    assert_eq!(render(&document), "<a><b><c></c></b>|");
    for command in typed("</") {
        document.apply(command);
    }
    assert_eq!(render(&document), "<a><b><c></c></b></a>|");
}

#[test]
fn an_apostrophe_after_a_letter_is_not_doubled() {
    assert_eq!(type_in(Language::Python, "|", "don't"), "don't|");
}

#[test]
fn a_bracket_before_a_word_is_not_closed() {
    assert_eq!(type_in(Language::Rust, "|foo", "("), "(|foo");
}

#[test]
fn backspace_between_inserted_quotes_deletes_both() {
    let result = run_in(
        Language::JavaScript,
        "x = |;",
        [Command::InsertText("\"".into()), Command::Backspace],
    );
    assert_eq!(result, "x = |;");
}

#[test]
fn undo_after_a_bracket_removes_the_pair_in_one_step() {
    let result = run_in(
        Language::Rust,
        "f|",
        [Command::InsertText("(".into()), Command::Undo],
    );
    assert_eq!(result, "f|");
}

#[test]
fn renaming_the_opening_tag_renames_the_closing_tag() {
    let mut document = doc_in(Language::Html, "<[div|>text</div>");
    for command in typed("span") {
        document.apply(command);
    }
    assert_eq!(render(&document), "<span|>text</span>");
}

#[test]
fn deleting_in_the_closing_tag_renames_the_opening_tag() {
    let result = run_in(
        Language::Xml,
        "<item>x</item|>",
        [Command::Backspace, Command::Backspace],
    );
    assert_eq!(result, "<it>x</it|>");
}

#[test]
fn every_rule_works_at_three_cursors() {
    let marked = "|\n|\n|";
    assert_eq!(
        type_in(Language::Xml, marked, "<p>"),
        "<p>|</p>\n<p>|</p>\n<p>|</p>"
    );
    assert_eq!(type_in(Language::Rust, marked, "(x)"), "(x)|\n(x)|\n(x)|");
    assert_eq!(type_in(Language::Python, marked, "'a'"), "'a'|\n'a'|\n'a'|");
    let result = run_in(
        Language::Rust,
        marked,
        [Command::InsertText("{".into()), Command::Newline],
    );
    assert_eq!(result, "{\n    |\n}\n{\n    |\n}\n{\n    |\n}");
}

#[test]
fn renaming_works_at_three_cursors() {
    let mut document = doc_in(Language::Xml, "<a|></a>\n<a|></a>\n<a|></a>");
    document.apply(Command::InsertText("b".into()));
    assert_eq!(render(&document), "<ab|></ab>\n<ab|></ab>\n<ab|></ab>");
}

// General rules ----------------------------------------------------------------

#[test]
fn a_bracket_gets_its_partner_and_the_cursor_goes_between() {
    assert_eq!(type_in(Language::Rust, "|", "["), "[|]");
}

#[test]
fn a_bracket_before_a_closing_bracket_is_closed() {
    assert_eq!(type_in(Language::Rust, "(|)", "["), "([|])");
}

#[test]
fn typing_the_inserted_closer_moves_over_it() {
    assert_eq!(type_in(Language::Rust, "|", "(a)"), "(a)|");
}

#[test]
fn a_closer_typed_by_hand_is_not_skipped() {
    assert_eq!(type_in(Language::Rust, "|)", ")"), ")|)");
}

#[test]
fn quotes_are_not_closed_in_comments() {
    assert_eq!(type_in(Language::Rust, "// it|", " \""), "// it \"|");
}

#[test]
fn a_selection_is_surrounded() {
    assert_eq!(type_in(Language::Rust, "[abc|", "("), "([abc|)");
    assert_eq!(type_in(Language::Python, "[abc|", "'"), "'[abc|'");
}

#[test]
fn enter_between_brackets_puts_the_closer_on_its_own_line() {
    let result = run_in(Language::Rust, "    fn f() {|}", [Command::Newline]);
    assert_eq!(result, "    fn f() {\n        |\n    }");
}

#[test]
fn disabled_auto_close_inserts_only_the_character() {
    let mut document = doc_in(Language::Rust, "|");
    document.set_auto_close(false, false);
    document.apply(Command::InsertText("(".into()));
    assert_eq!(render(&document), "(|");
}

#[test]
fn disabled_tag_closing_keeps_bracket_pairs() {
    let mut document = doc_in(Language::Html, "|");
    document.set_auto_close(true, false);
    for command in typed("<b>(") {
        document.apply(command);
    }
    assert_eq!(render(&document), "<b>(|)");
}

// Markup -----------------------------------------------------------------------

#[test]
fn an_equals_sign_after_an_attribute_name_adds_quotes() {
    assert_eq!(type_in(Language::Html, "<a href|>", "="), "<a href=\"|\">");
}

#[test]
fn enter_between_tags_puts_the_closing_tag_on_its_own_line() {
    let result = run_in(Language::Html, "<ul>|</ul>", [Command::Newline]);
    assert_eq!(result, "<ul>\n    |\n</ul>");
}

#[test]
fn a_comment_start_gets_its_end() {
    assert_eq!(type_in(Language::Html, "|", "<!--"), "<!--| -->");
}

#[test]
fn cdata_gets_its_end() {
    assert_eq!(type_in(Language::Xml, "|", "<![CDATA["), "<![CDATA[|]]>");
}

#[test]
fn declarations_get_no_closing_tag() {
    assert_eq!(
        type_in(Language::Xml, "|", "<?xml version=1.0\"?>"),
        "<?xml version=\"1.0\"?>|"
    );
    assert_eq!(
        type_in(Language::Html, "|", "<!DOCTYPE html>"),
        "<!DOCTYPE html>|"
    );
}

#[test]
fn an_existing_closing_tag_is_not_doubled() {
    assert_eq!(type_in(Language::Xml, "<a|</a>", ">"), "<a>|</a>");
}

#[test]
fn xml_has_no_void_elements() {
    assert_eq!(type_in(Language::Xml, "|", "<br>"), "<br>|</br>");
}

#[test]
fn tsx_closes_elements_after_return() {
    assert_eq!(
        type_in(Language::Tsx, "return |", "<div>"),
        "return <div>|</div>"
    );
}

#[test]
fn tsx_comparisons_stay_comparisons() {
    assert_eq!(type_in(Language::Tsx, "if (a |", "< b"), "if (a < b|");
}

// Other formats -------------------------------------------------------------------

#[test]
fn json_has_no_single_quotes() {
    assert_eq!(type_in(Language::Json, "|", "'"), "'|");
    assert_eq!(type_in(Language::Json, "|", "\""), "\"|\"");
}

#[test]
fn rust_does_not_pair_apostrophes_for_lifetimes() {
    assert_eq!(type_in(Language::Rust, "fn f<|", "'"), "fn f<'|");
}

#[test]
fn javascript_pairs_backticks() {
    assert_eq!(type_in(Language::JavaScript, "|", "`"), "`|`");
}

#[test]
fn plain_text_pairs_only_brackets() {
    assert_eq!(type_in(Language::PlainText, "|", "(\""), "(\"|)");
}

#[test]
fn python_triple_quotes_are_closed_threefold() {
    assert_eq!(type_in(Language::Python, "|", "\"\"\""), "\"\"\"|\"\"\"");
}

#[test]
fn python_indents_after_a_colon() {
    let result = run_in(Language::Python, "    def f():|", [Command::Newline]);
    assert_eq!(result, "    def f():\n        |");
}

#[test]
fn markdown_pairs_backticks_and_surrounds_with_stars() {
    assert_eq!(type_in(Language::Markdown, "|", "`"), "`|`");
    assert_eq!(type_in(Language::Markdown, "|", "*"), "*|");
    assert_eq!(type_in(Language::Markdown, "[bold|", "*"), "*[bold|*");
}

#[test]
fn markdown_enter_after_a_fence_closes_the_block() {
    let result = run_in(Language::Markdown, "```rust|", [Command::Newline]);
    assert_eq!(result, "```rust\n|\n```");
}

#[test]
fn markdown_enter_continues_lists() {
    let enter = |marked: &str| run_in(Language::Markdown, marked, [Command::Newline]);
    assert_eq!(enter("- one|"), "- one\n- |");
    assert_eq!(enter("  * one|"), "  * one\n  * |");
    assert_eq!(enter("1. one|"), "1. one\n2. |");
    assert_eq!(enter("- \\[x\\] done|"), "- [x] done\n- [ ] |");
}

#[test]
fn markdown_enter_on_an_empty_item_ends_the_list() {
    let result = run_in(Language::Markdown, "- one\n- |", [Command::Newline]);
    assert_eq!(result, "- one\n|");
}

#[test]
fn a_doc_comment_start_and_enter_make_a_comment_block() {
    let result = run_in(Language::Java, "  /**|", [Command::Newline]);
    assert_eq!(result, "  /**\n   * |\n   */");
}

#[test]
fn yaml_enter_keeps_the_indentation() {
    let result = run_in(Language::Yaml, "  key: \\[a\\]|", [Command::Newline]);
    assert_eq!(result, "  key: [a]\n  |");
}

// Measurement ------------------------------------------------------------------

/// Latency of one key press with rule evaluation in a 100 KB HTML file.
/// Run with `cargo test --release -p strax-core --test auto_close -- --ignored --nocapture`.
#[test]
#[ignore = "measurement; run in release mode"]
fn a_key_press_with_rules_stays_fast_in_100_kb_html() {
    use std::time::{Duration, Instant};

    let block = "<div class=\"row\">\n  <span>Some text &amp; more</span>\n  <a href=\"x\">link</a>\n</div>\n";
    let body: String = block.repeat(100 * 1024 / block.len());
    let middle = body.len() / 2;
    let split = body[..middle].rfind("<span>").map_or(middle, |at| at + 3);
    let cases = [
        ("text", "  <p>|</p>\n".to_string(), 'a'),
        ("tag name (linked)", "<sp|an>".to_string(), 'x'),
        ("closing tag", "<li|".to_string(), '>'),
    ];
    for (name, marked, ch) in cases {
        let marked = format!("<html><body>\n{}{marked}{}", &body[..split], &body[split..]);
        let mut timings: Vec<Duration> = (0..21)
            .map(|_| {
                let mut document = doc_in(Language::Html, &marked);
                let start = Instant::now();
                document.apply(Command::InsertText(ch.to_string()));
                start.elapsed()
            })
            .collect();
        timings.sort();
        println!(
            "{name}: median {:?}, max {:?} ({} bytes)",
            timings[10],
            timings[20],
            marked.len()
        );
    }
}
