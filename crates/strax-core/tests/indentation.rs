//! Indentation: detecting what a file uses and converting it.

mod common;

use common::doc;
use strax_core::{Command, Indentation};

fn detected(text: &str) -> Option<Indentation> {
    doc(text).detect_indentation(4)
}

#[test]
fn four_space_indentation_is_detected() {
    let text = "fn main() {\n    if x {\n        y();\n    }\n}\n";
    assert_eq!(detected(text), Some(Indentation::Spaces(4)));
}

#[test]
fn two_space_indentation_is_detected_despite_deeper_jumps() {
    let text = "a:\n  b:\n    c: 1\n    d: 2\n  e:\n    f:\n      g: 1\nh: 2\n";
    assert_eq!(detected(text), Some(Indentation::Spaces(2)));
}

#[test]
fn tab_indentation_is_detected_with_the_given_width() {
    let text = "int main() {\n\tif (x) {\n\t\ty();\n\t}\n}\n";
    assert_eq!(doc(text).detect_indentation(8), Some(Indentation::Tabs(8)));
}

#[test]
fn comment_alignment_does_not_count_as_indentation() {
    let text = "/**\n * Doc\n * more\n */\nfn a() {\n    b();\n}\n";
    assert_eq!(detected(text), Some(Indentation::Spaces(4)));
}

#[test]
fn text_without_indentation_detects_nothing() {
    assert_eq!(detected("eins\nzwei\n\ndrei\n"), None);
}

#[test]
fn spaces_convert_to_tabs_level_by_level() {
    let mut document = doc("a\n    b\n        c\n      d\n|");
    document.apply(Command::ConvertIndentation(Indentation::Tabs(4)));
    assert_eq!(document.contents(), "a\n\tb\n\t\tc\n\t  d\n");
    assert_eq!(document.indentation(), Indentation::Tabs(4));
}

#[test]
fn tabs_convert_to_spaces_of_the_new_width() {
    let mut document = doc("a\n\tb\n\t\tc\n|");
    document.set_indentation(Indentation::Tabs(4));
    document.apply(Command::ConvertIndentation(Indentation::Spaces(2)));
    assert_eq!(document.contents(), "a\n  b\n    c\n");
    assert_eq!(document.indentation(), Indentation::Spaces(2));
}

#[test]
fn an_indentation_conversion_is_one_undo_step() {
    let mut document = doc("a\n    b\n        c\n|");
    document.apply(Command::ConvertIndentation(Indentation::Tabs(4)));
    document.apply(Command::Undo);
    assert_eq!(document.contents(), "a\n    b\n        c\n");
    assert_eq!(document.indentation(), Indentation::Spaces(4));
    assert!(!document.is_dirty());
}

#[test]
fn undoing_typing_keeps_an_indentation_chosen_later() {
    let mut document = doc("a|");
    document.apply(Command::InsertText("b".into()));
    document.set_indentation(Indentation::Spaces(2));
    document.apply(Command::Undo);
    assert_eq!(document.indentation(), Indentation::Spaces(2));
}
