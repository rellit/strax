//! Line tools: duplicate, delete, sort, change case, comment, clean up.

mod common;

use common::{doc, render, run};
use strax_core::{Case, Command, Language, parse_go_to};

fn in_language(marked: &str, language: Language, commands: Vec<Command>) -> String {
    let mut document = doc(marked);
    document.set_language(language);
    for command in commands {
        document.apply(command);
    }
    render(&document)
}

#[test]
fn go_to_accepts_a_line_and_an_optional_column() {
    assert_eq!(parse_go_to("12"), Some((11, 0)));
    assert_eq!(parse_go_to(" 12:5 "), Some((11, 4)));
    assert_eq!(parse_go_to("12,5"), Some((11, 4)));
    assert_eq!(parse_go_to("0"), None);
    assert_eq!(parse_go_to("abc"), None);
}

#[test]
fn duplicating_puts_a_copy_below_and_moves_the_cursor_into_it() {
    assert_eq!(run("a\nb|c\nd", [Command::DuplicateLines]), "a\nbc\nb|c\nd");
}

#[test]
fn duplicating_the_last_line_adds_a_line_ending() {
    assert_eq!(run("a\nb|", [Command::DuplicateLines]), "a\nb\nb|");
}

#[test]
fn duplicating_a_selection_over_lines_copies_all_its_lines() {
    assert_eq!(
        run("[a\nb|\nc", [Command::DuplicateLines]),
        "a\nb\n[a\nb|\nc"
    );
}

#[test]
fn deleting_removes_whole_lines_at_every_cursor() {
    assert_eq!(run("a|a\nbb\nc|c\ndd", [Command::DeleteLines]), "b|b\nd|d");
}

#[test]
fn deleting_the_last_line_removes_the_line_ending_before_it() {
    assert_eq!(run("a\nb|b", [Command::DeleteLines]), "a|");
}

#[test]
fn sorting_without_a_selection_sorts_every_line_and_keeps_endings_in_place() {
    let mut document = doc("|c\r\nb\na");
    document.apply(Command::SortLines { descending: false });
    assert_eq!(document.contents(), "a\r\nb\nc");
    document.apply(Command::SortLines { descending: true });
    assert_eq!(document.contents(), "c\r\nb\na");
}

#[test]
fn sorting_a_selection_sorts_only_its_lines() {
    assert_eq!(
        run(
            "z\n[c\nb\na|\ny",
            [Command::SortLines { descending: false }]
        ),
        "z\n[a\nb\nc|\ny"
    );
}

#[test]
fn case_changes_apply_to_selections_or_the_word_at_the_cursor() {
    assert_eq!(
        run("[straße| und w|ort", [Command::ChangeCase(Case::Upper)]),
        "[STRASSE| und W|ORT"
    );
    assert_eq!(
        run("[ABC| x", [Command::ChangeCase(Case::Lower)]),
        "[abc| x"
    );
}

#[test]
fn line_comments_are_added_at_the_smallest_indentation() {
    assert_eq!(
        in_language(
            "fn a() {\n[    b();\n\n        c();|\n}",
            Language::Rust,
            vec![Command::ToggleLineComment]
        ),
        "fn a() {\n[    // b();\n\n    //     c();|\n}"
    );
}

#[test]
fn line_comments_are_removed_when_every_line_has_one() {
    assert_eq!(
        in_language(
            "# a|\n  #b\nc",
            Language::Python,
            vec![Command::ToggleLineComment]
        ),
        "a|\n  #b\nc"
    );
    assert_eq!(
        in_language(
            "[# a\n  #b|\nc",
            Language::Python,
            vec![Command::ToggleLineComment]
        ),
        "[a\n  b|\nc"
    );
}

#[test]
fn languages_without_line_comments_wrap_each_line_in_a_block_comment() {
    assert_eq!(
        in_language(
            "<p>|x</p>",
            Language::Html,
            vec![Command::ToggleLineComment]
        ),
        "<!-- <p>|x</p> -->"
    );
    assert_eq!(
        in_language(
            "<!-- <p>|x</p> -->",
            Language::Html,
            vec![Command::ToggleLineComment]
        ),
        "<p>|x</p>"
    );
}

#[test]
fn a_block_comment_wraps_and_unwraps_a_selection() {
    let commented = in_language(
        "a = [1 + 2|;",
        Language::C,
        vec![Command::ToggleBlockComment],
    );
    assert_eq!(commented, "a = /* [1 + 2| */;");
    assert_eq!(
        in_language(
            "a = [/* 1 + 2 */|;",
            Language::C,
            vec![Command::ToggleBlockComment]
        ),
        "a = [1 + 2|;"
    );
}

#[test]
fn a_block_comment_at_a_cursor_is_empty_with_the_cursor_inside() {
    assert_eq!(
        in_language("a|", Language::Css, vec![Command::ToggleBlockComment]),
        "a/* | */"
    );
}

#[test]
fn plain_text_has_no_comments() {
    assert_eq!(
        in_language("a|", Language::PlainText, vec![Command::ToggleLineComment]),
        "a|"
    );
}

#[test]
fn duplicate_lines_are_removed_keeping_the_first() {
    let mut document = doc("|b\na\nb\r\nc\na");
    document.apply(Command::RemoveDuplicateLines);
    assert_eq!(document.contents(), "b\na\nc");
}

#[test]
fn trailing_whitespace_is_removed_from_every_line() {
    let mut document = doc("a  \nb\t\n  \n|c ");
    document.apply(Command::TrimTrailingWhitespace);
    assert_eq!(document.contents(), "a\nb\n\nc");
}

#[test]
fn empty_and_blank_lines_are_removed() {
    let mut document = doc("a\n\n  \nb\n|");
    document.apply(Command::RemoveEmptyLines);
    assert_eq!(document.contents(), "a\nb\n");
}

#[test]
fn text_tools_work_on_the_selected_lines_only() {
    let mut document = doc("a  \n[b  \nc  |\nd  ");
    document.apply(Command::TrimTrailingWhitespace);
    assert_eq!(document.contents(), "a  \nb\nc\nd  ");
}

#[test]
fn every_line_tool_is_one_undo_step() {
    for command in [
        Command::DuplicateLines,
        Command::DeleteLines,
        Command::SortLines { descending: false },
        Command::RemoveDuplicateLines,
        Command::TrimTrailingWhitespace,
        Command::RemoveEmptyLines,
    ] {
        let mut document = doc("b \na \n\nb |");
        let before = render(&document);
        assert!(document.apply(command.clone()), "{command:?}");
        document.apply(Command::Undo);
        assert_eq!(render(&document), before, "{command:?}");
    }
}
