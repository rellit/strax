//! Transforms (Base64, URL encoding, JSON) applied to a document: on the
//! selections, or on the whole text when nothing is selected.

mod common;

use common::{doc, render, run};
use strax_core::{Command, Indentation, Transform};

#[test]
fn a_transform_replaces_each_selection_and_selects_the_result() {
    assert_eq!(
        run(
            "x [ab| y [cd| z",
            [Command::Transform(Transform::Base64Encode)]
        ),
        "x [YWI=| y [Y2Q=| z"
    );
}

#[test]
fn without_a_selection_the_whole_text_is_transformed() {
    assert_eq!(
        run("a b|", [Command::Transform(Transform::UrlEncode)]),
        "a%20b|"
    );
}

#[test]
fn a_transform_is_one_undo_step() {
    assert_eq!(
        run(
            "[YQ==| [Yg==|",
            [Command::Transform(Transform::Base64Decode), Command::Undo]
        ),
        "[YQ==| [Yg==|"
    );
}

#[test]
fn json_is_formatted_with_the_documents_indentation_and_line_ending() {
    let mut document = doc("{\"a\":\\[1,2\\]}|");
    document.set_indentation(Indentation::Spaces(2));
    document
        .transform(Transform::FormatJson)
        .expect("valid JSON");
    assert_eq!(document.contents(), "{\n  \"a\": [\n    1,\n    2\n  ]\n}");
}

#[test]
fn a_failing_selection_changes_nothing_and_reports_where() {
    let mut document = doc("ok [YQ==| bad [Y!==|");
    let failure = document
        .transform(Transform::Base64Decode)
        .expect_err("invalid Base64");
    assert_eq!(failure.position, 13);
    assert_eq!(render(&document), "ok [YQ==| bad [Y!==|");
}

#[test]
fn the_command_reports_no_change_when_the_transform_fails() {
    let mut document = doc("[%zz|");
    assert!(!document.apply(Command::Transform(Transform::UrlDecode)));
    assert_eq!(render(&document), "[%zz|");
}
