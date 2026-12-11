//! Quick open: files offered by a few letters of their path, best first,
//! with the matched letters marked; the selection and stale results.

use std::path::PathBuf;

use strax_app::quick_open::{
    Choice, QuickOpen, choices, definition_choices, indices_of, marked_runs, paths_below,
};

fn files(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|path| (*path).to_string()).collect()
}

fn names(choices: &[Choice]) -> Vec<String> {
    choices
        .iter()
        .map(|choice| {
            if choice.folder.is_empty() {
                choice.name.clone()
            } else {
                format!("{}/{}", choice.folder, choice.name)
            }
        })
        .collect()
}

#[test]
fn the_best_match_comes_first() {
    let list = files(&["docs/view-notes.md", "src/app/view.rs", "src/main.rs"]);
    let found = choices(&list, "view", &[], 10);
    assert_eq!(names(&found)[0], "src/app/view.rs");
    assert_eq!(found.len(), 2);
}

#[test]
fn a_choice_splits_name_and_folder_and_marks_the_matched_letters_in_each() {
    let list = files(&["src/app/view.rs"]);
    let found = choices(&list, "sav", &[], 10);
    let choice = &found[0];
    assert_eq!(choice.name, "view.rs");
    assert_eq!(choice.folder, "src/app");
    assert_eq!(choice.index, 0);
    let marked: usize = choice.name_marks.len() + choice.folder_marks.len();
    assert_eq!(marked, 3);
    assert!(choice.folder_marks.contains(&0), "s of src");
    assert!(
        choice.name_marks.contains(&0),
        "v of view: {:?}",
        choice.name_marks
    );
}

#[test]
fn files_at_the_top_level_have_no_folder() {
    let found = choices(&files(&["README.md"]), "read", &[], 10);
    assert_eq!(found[0].folder, "");
    assert_eq!(found[0].name_marks, [0, 1, 2, 3]);
}

#[test]
fn without_a_query_the_preferred_files_come_first_then_the_list_in_order() {
    let list = files(&["a.txt", "b.txt", "c.txt", "d.txt"]);
    let found = choices(&list, "  ", &[2, 0], 3);
    assert_eq!(names(&found), ["c.txt", "a.txt", "b.txt"]);
    assert!(found.iter().all(|choice| choice.name_marks.is_empty()));
}

#[test]
fn no_more_choices_than_the_limit() {
    let list: Vec<String> = (0..500).map(|n| format!("file{n}.txt")).collect();
    assert_eq!(choices(&list, "file", &[], 100).len(), 100);
    assert_eq!(choices(&list, "", &[], 100).len(), 100);
}

#[test]
fn preferred_files_are_found_by_their_path() {
    let list = files(&["a.txt", "src/b.rs", "c.txt"]);
    let wanted = files(&["src/b.rs", "gone.txt", "a.txt"]);
    assert_eq!(indices_of(&list, &wanted), [1, 0]);
}

#[test]
fn recent_files_below_the_folder_are_named_as_the_folder_list_names_them() {
    let root = PathBuf::from("/work/project");
    let recent = [
        root.join("src").join("main.rs"),
        PathBuf::from("/elsewhere/notes.txt"),
        root.join("README.md"),
    ];
    assert_eq!(paths_below(&root, &recent), ["src/main.rs", "README.md"]);
}

#[test]
fn marked_letters_come_in_runs() {
    assert_eq!(
        marked_runs("view.rs", &[0, 1, 5]),
        [("vi", true), ("ew.", false), ("r", true), ("s", false)]
    );
    assert_eq!(
        marked_runs("äöü", &[1]),
        [("ä", false), ("ö", true), ("ü", false)]
    );
    assert_eq!(marked_runs("abc", &[]), [("abc", false)]);
}

fn choice(index: usize) -> Choice {
    Choice {
        index,
        name: format!("{index}.txt"),
        folder: String::new(),
        name_marks: Vec::new(),
        folder_marks: Vec::new(),
    }
}

#[test]
fn results_of_an_older_query_are_dropped() {
    let mut open = QuickOpen::default();
    let first = open.set_query("a".into());
    let second = open.set_query("ab".into());
    assert!(!open.accept(first, vec![choice(1)]));
    assert!(open.choices().is_empty());
    assert!(open.accept(second, vec![choice(2)]));
    assert_eq!(open.selected_choice().map(|choice| choice.index), Some(2));
}

#[test]
fn new_results_select_the_best_one_and_the_keys_move_from_there() {
    let mut open = QuickOpen::default();
    let generation = open.set_query("x".into());
    open.accept(generation, (0..30).map(choice).collect());
    open.step(1, 10);
    open.step(1, 10);
    assert_eq!(open.selected(), Some(2));
    open.step(-5, 10);
    assert_eq!(open.selected(), Some(0));
    open.step(9, 10);
    open.step(9, 10);
    assert_eq!(open.selected(), Some(18));
    assert_eq!(open.scroll.range(10, 30), 9..19);
    let generation = open.set_query("xy".into());
    open.accept(generation, (0..5).map(choice).collect());
    assert_eq!(open.selected(), Some(0));
    assert_eq!(open.scroll.range(10, 5), 0..5);
}

#[test]
fn an_empty_result_has_no_selection() {
    let mut open = QuickOpen::default();
    let generation = open.set_query("zzz".into());
    open.accept(generation, Vec::new());
    assert_eq!(open.selected_choice(), None);
    open.step(1, 10);
    assert_eq!(open.selected(), None);
}

#[test]
fn without_a_query_the_function_list_offers_every_definition_in_order() {
    let found = definition_choices(&files(&["main", "helper", "Point"]), " ", 10);
    assert_eq!(names(&found), ["main", "helper", "Point"]);
    assert_eq!(found[1].index, 1);
}

#[test]
fn a_definition_name_is_not_split_at_a_slash() {
    let found = definition_choices(&files(&["operator/", "main"]), "op", 10);
    assert_eq!(found[0].name, "operator/");
    assert_eq!(found[0].folder, "");
    assert_eq!(found[0].name_marks, [0, 1]);
}
