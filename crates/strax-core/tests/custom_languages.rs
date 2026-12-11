//! Own languages from files in the config folder (GOAL.md, M32): reading
//! the file, colouring lines without a grammar, and keeping track of
//! comments and strings that span lines.

use std::path::Path;
use std::sync::Arc;

use ropey::Rope;
use strax_core::{
    CustomHighlighter, Highlight, HighlightSpan, LANGUAGE_TEMPLATE, Language, LanguageDefinition,
    LineState, Severity, custom_language_id, install_custom_languages,
};

const NIM: &str = r##"
name = "Nim"
extensions = ["nim", ".NIMS"]
file_names = ["nim.cfg"]
line_comments = ["#"]
block_comments = [["#[", "]#"]]
strings = ['"', ['"""', '"""']]
keywords = ["proc", "let", "if", "{.pragma"]
types = ["int", "string"]
constants = ["true", "false"]
"##;

fn nim() -> LanguageDefinition {
    let (definition, problems) = LanguageDefinition::parse("nim", NIM);
    assert!(problems.is_empty(), "{problems:?}");
    definition.expect("the file can be read")
}

fn span(start: usize, end: usize, highlight: Highlight) -> HighlightSpan {
    HighlightSpan {
        start,
        end,
        highlight,
    }
}

fn line(definition: &LanguageDefinition, text: &str) -> Vec<HighlightSpan> {
    definition.highlight_line(LineState::default(), text).0
}

// The file

#[test]
fn the_id_is_the_file_name_without_toml_in_lower_case() {
    assert_eq!(custom_language_id("Nim.toml").as_deref(), Some("nim"));
    assert_eq!(custom_language_id("notes.txt"), None);
    assert_eq!(custom_language_id(".toml"), None);
}

#[test]
fn name_and_file_patterns_are_read() {
    let nim = nim();
    assert_eq!(nim.name, "Nim");
    assert_eq!(nim.extensions, ["nim", "nims"]);
    assert_eq!(nim.file_names, ["nim.cfg"]);
}

#[test]
fn without_a_name_the_id_is_shown() {
    let (definition, _) = LanguageDefinition::parse("ledger", "extensions = [\"ledger\"]\n");
    assert_eq!(definition.expect("readable").name, "ledger");
}

#[test]
fn a_built_in_id_is_refused() {
    let (definition, problems) = LanguageDefinition::parse("rust", "name = \"Mine\"\n");
    assert!(definition.is_none());
    assert_eq!(problems.len(), 1);
    assert!(problems[0].message.contains("rust"), "{}", problems[0]);
}

#[test]
fn a_syntax_error_is_an_error_with_its_line() {
    let (definition, problems) = LanguageDefinition::parse("nim", "name = \"Nim\"\nkeywords = [\n");
    assert!(definition.is_none());
    assert_eq!(problems[0].severity, Severity::Error);
    assert!(problems[0].line >= 2);
}

#[test]
fn unknown_keys_and_empty_delimiters_are_warnings_with_their_line() {
    let (definition, problems) =
        LanguageDefinition::parse("nim", "colour = 1\nline_comments = [\"\"]\n");
    assert!(definition.is_some());
    let lines: Vec<usize> = problems.iter().map(|problem| problem.line).collect();
    assert_eq!(lines, [1, 2]);
}

#[test]
fn the_template_is_read_without_problems() {
    let (definition, problems) = LanguageDefinition::parse("example", LANGUAGE_TEMPLATE);
    assert!(problems.is_empty(), "{problems:?}");
    assert!(definition.is_some());
}

// Colours of one line

#[test]
fn keywords_types_and_constants_are_whole_words() {
    assert_eq!(
        line(&nim(), "let x: int = true"),
        [
            span(0, 3, Highlight::Keyword),
            span(7, 10, Highlight::Type),
            span(13, 17, Highlight::Constant),
        ]
    );
    assert_eq!(line(&nim(), "letter iffy"), []);
}

#[test]
fn keywords_ignore_case_when_asked_to() {
    let (definition, _) =
        LanguageDefinition::parse("basic", "case_sensitive = false\nkeywords = [\"If\"]\n");
    let definition = definition.expect("readable");
    assert_eq!(line(&definition, "IF"), [span(0, 2, Highlight::Keyword)]);
    assert_eq!(line(&nim(), "IF"), []);
}

#[test]
fn a_keyword_with_punctuation_matches_where_a_word_could_start() {
    assert_eq!(
        line(&nim(), "{.pragma: x"),
        [span(0, 8, Highlight::Keyword)]
    );
}

#[test]
fn a_line_comment_reaches_the_end_of_the_line() {
    assert_eq!(
        line(&nim(), "let # if"),
        [
            span(0, 3, Highlight::Keyword),
            span(4, 8, Highlight::Comment)
        ]
    );
}

#[test]
fn strings_hold_keywords_and_comment_tokens() {
    assert_eq!(
        line(&nim(), "\"if # x\" if"),
        [
            span(0, 8, Highlight::String),
            span(9, 11, Highlight::Keyword)
        ]
    );
}

#[test]
fn escapes_are_coloured_inside_strings_and_do_not_end_them() {
    assert_eq!(
        line(&nim(), r#""a\"b""#),
        [
            span(0, 2, Highlight::String),
            span(2, 4, Highlight::Escape),
            span(4, 6, Highlight::String),
        ]
    );
}

#[test]
fn a_quote_left_open_ends_with_its_line() {
    let (spans, state) = nim().highlight_line(LineState::default(), "\"open");
    assert_eq!(spans, [span(0, 5, Highlight::String)]);
    assert_eq!(state, LineState::default());
}

#[test]
fn the_longest_delimiter_wins() {
    let (spans, state) = nim().highlight_line(LineState::default(), "\"\"\"doc");
    assert_eq!(spans, [span(0, 6, Highlight::String)]);
    assert_ne!(state, LineState::default());
}

#[test]
fn numbers_with_fractions_exponents_hex_and_suffixes() {
    let definition = nim();
    for text in ["42", "3.14", "1e-9", "0xFF", "10u8", "1_000"] {
        let len = text.chars().count();
        assert_eq!(
            line(&definition, text),
            [span(0, len, Highlight::Number)],
            "{text}"
        );
    }
}

#[test]
fn digits_inside_a_word_are_no_number() {
    assert_eq!(line(&nim(), "x1 a2b"), []);
}

#[test]
fn a_range_is_two_numbers() {
    assert_eq!(
        line(&nim(), "1..10"),
        [span(0, 1, Highlight::Number), span(3, 5, Highlight::Number)]
    );
}

#[test]
fn numbers_can_be_switched_off() {
    let (definition, _) = LanguageDefinition::parse("words", "numbers = false\n");
    assert_eq!(line(&definition.expect("readable"), "42"), []);
}

#[test]
fn columns_count_characters_not_bytes() {
    assert_eq!(
        line(&nim(), "\"äö\" if"),
        [
            span(0, 4, Highlight::String),
            span(5, 7, Highlight::Keyword)
        ]
    );
}

// Across lines

#[test]
fn a_block_comment_continues_on_the_next_line() {
    let nim = nim();
    let (first, state) = nim.highlight_line(LineState::default(), "let #[ note");
    assert_eq!(
        first,
        [
            span(0, 3, Highlight::Keyword),
            span(4, 11, Highlight::Comment)
        ]
    );
    let (second, state) = nim.highlight_line(state, "more ]# if");
    assert_eq!(
        second,
        [
            span(0, 7, Highlight::Comment),
            span(8, 10, Highlight::Keyword)
        ]
    );
    assert_eq!(state, LineState::default());
}

#[test]
fn a_string_pair_spans_lines() {
    let nim = nim();
    let (_, state) = nim.highlight_line(LineState::default(), "\"\"\"start");
    let (middle, state) = nim.highlight_line(state, "if");
    assert_eq!(middle, [span(0, 2, Highlight::String)]);
    let (last, state) = nim.highlight_line(state, "end\"\"\" if");
    assert_eq!(
        last,
        [
            span(0, 6, Highlight::String),
            span(7, 9, Highlight::Keyword)
        ]
    );
    assert_eq!(state, LineState::default());
}

#[test]
fn the_highlighter_carries_comments_to_the_visible_lines() {
    let rope = Rope::from_str("#[\nif\n]#\nif\n");
    let mut highlighter = CustomHighlighter::new(Arc::new(nim()));
    let lines = highlighter.highlight_lines(&rope, 1..4);
    assert_eq!(
        lines,
        [
            vec![span(0, 2, Highlight::Comment)],
            vec![span(0, 2, Highlight::Comment)],
            vec![span(0, 2, Highlight::Keyword)],
        ]
    );
}

#[test]
fn after_a_change_the_highlighter_reads_the_lines_again() {
    let mut rope = Rope::from_str("x\nif\nif\n");
    let mut highlighter = CustomHighlighter::new(Arc::new(nim()));
    highlighter.highlight_lines(&rope, 0..3);
    rope.remove(0..1);
    rope.insert(0, "#[");
    highlighter.changed_from(0);
    assert_eq!(
        highlighter.highlight_lines(&rope, 2..3),
        [vec![span(0, 2, Highlight::Comment)]]
    );
}

#[test]
fn lines_past_the_end_are_left_out() {
    let rope = Rope::from_str("if");
    let mut highlighter = CustomHighlighter::new(Arc::new(nim()));
    assert_eq!(highlighter.highlight_lines(&rope, 0..5).len(), 1);
}

// The installed languages

#[test]
fn installed_languages_are_detected_named_and_commented() {
    let (definition, _) = LanguageDefinition::parse(
        "zzlang",
        "name = \"ZZ Lang\"\nextensions = [\"zz\"]\nline_comments = [\"%%\"]\n",
    );
    install_custom_languages(vec![definition.expect("readable")]);
    let language = Language::detect(Some(Path::new("/tmp/a.ZZ")), "");
    assert_eq!(language.name(), "ZZ Lang");
    assert_eq!(language.id(), "zzlang");
    assert_eq!(Language::from_id("zzlang"), Some(language));
    assert_eq!(language.comment_tokens().line, Some("%%"));
    assert!(Language::custom_languages().contains(&language));
}
