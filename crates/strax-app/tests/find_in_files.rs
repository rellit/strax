//! Find in files: matches grouped by file as rows of a list, the selection
//! that skips the file rows, the count while searching, and the excerpt of
//! each line with its match.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use strax_app::find_in_files::{Excerpt, ResultRow, Results, excerpt};
use strax_core::{FileMatch, SearchQuery, search_folder};

fn found(path: &str, line: usize, column: usize, len: usize, text: &str) -> FileMatch {
    FileMatch {
        path: PathBuf::from("/root").join(path),
        line,
        column,
        len,
        line_text: text.to_string(),
        line_text_start: 0,
        line_text_continues: false,
    }
}

/// The rows as text: `file` for a file row, `  line` for a match, `>` before
/// the selected row.
fn shown(results: &Results) -> Vec<String> {
    (0..results.len())
        .map(|index| {
            let selected = if results.selected() == Some(index) {
                ">"
            } else {
                ""
            };
            match results.row(index).expect("row") {
                ResultRow::File { relative, matches } => {
                    format!("{selected}{relative} ({matches})")
                }
                ResultRow::Match(found) => format!("{selected}  {}", found.line + 1),
            }
        })
        .collect()
}

fn three_matches() -> Results {
    let mut results = Results::new(PathBuf::from("/root"));
    results.push(found("a.rs", 0, 0, 1, "x"));
    results.push(found("a.rs", 4, 0, 1, "x"));
    results.push(found("src/b.rs", 9, 0, 1, "x"));
    results
}

#[test]
fn matches_are_grouped_under_their_file() {
    assert_eq!(
        shown(&three_matches()),
        ["a.rs (2)", "  1", "  5", "src/b.rs (1)", "  10"]
    );
}

#[test]
fn the_count_says_how_many_matches_in_how_many_files() {
    let mut results = three_matches();
    assert_eq!(results.summary(true), "3 matches in 2 files so far …");
    results.finish(false);
    assert_eq!(results.summary(false), "3 matches in 2 files");
    let mut one = Results::new(PathBuf::from("/root"));
    one.push(found("a.rs", 0, 0, 1, "x"));
    assert_eq!(one.summary(false), "1 match in 1 file");
    let none = Results::new(PathBuf::from("/root"));
    assert_eq!(none.summary(false), "No matches");
    assert_eq!(none.summary(true), "Searching …");
}

#[test]
fn a_search_stopped_at_the_limit_says_so() {
    let mut results = three_matches();
    results.finish(true);
    assert_eq!(
        results.summary(false),
        "Stopped after 3 matches in 2 files; narrow the search to see more"
    );
}

#[test]
fn the_keys_move_over_the_matches_and_skip_the_file_rows() {
    let mut results = three_matches();
    results.step(1, 10);
    assert_eq!(results.selected(), Some(1), "the first match, not its file");
    results.step(1, 10);
    results.step(1, 10);
    assert_eq!(results.selected(), Some(4));
    results.step(-1, 10);
    assert_eq!(results.selected(), Some(2));
    results.step(-5, 10);
    assert_eq!(results.selected(), Some(1));
}

#[test]
fn choosing_a_file_row_selects_its_first_match() {
    let mut results = three_matches();
    results.select(3);
    assert_eq!(results.selected(), Some(4));
    let (path, found) = results.selected_match().expect("a match");
    assert_eq!(path, Path::new("/root/src/b.rs"));
    assert_eq!(found.line, 9);
}

#[test]
fn the_rows_shown_follow_the_selection_and_show_the_file_of_a_first_match() {
    let mut results = Results::new(PathBuf::from("/root"));
    for line in 0..20 {
        results.push(found("a.rs", line, 0, 1, "x"));
    }
    results.push(found("b.rs", 0, 0, 1, "x"));
    results.step(-1, 5);
    assert_eq!(results.selected(), Some(22));
    assert_eq!(results.scroll.range(5, 23), 18..23);
    results.step(-100, 5);
    assert_eq!(results.selected(), Some(1));
    assert_eq!(
        results.scroll.range(5, 23),
        0..5,
        "the file row above the first match is shown too"
    );
}

#[test]
fn an_excerpt_marks_the_match_and_drops_the_indentation() {
    let line = found("a.rs", 0, 12, 4, "        let view = 1;");
    assert_eq!(
        excerpt(&line, 40),
        Excerpt {
            before: "let ".into(),
            matched: "view".into(),
            after: " = 1;".into(),
        }
    );
}

#[test]
fn a_long_text_before_the_match_is_cut_so_the_match_stays_in_view() {
    let text = format!("{}needle end", "x".repeat(100));
    let line = found("a.rs", 0, 100, 6, &text);
    let cut = excerpt(&line, 10);
    assert_eq!(cut.before, format!("…{}", "x".repeat(10)));
    assert_eq!(cut.matched, "needle");
}

#[test]
fn a_match_over_several_lines_is_marked_to_the_end_of_its_first() {
    let line = found("a.rs", 0, 4, 20, "one two");
    let cut = excerpt(&line, 40);
    assert_eq!(cut.matched, "two");
    assert_eq!(cut.after, "");
}

#[test]
fn an_excerpt_of_a_cut_long_line_shows_that_it_goes_on_and_tabs_become_spaces() {
    let mut line = found("a.rs", 0, 204, 3, "\tab\tabc tail");
    line.line_text_start = 200;
    line.line_text_continues = true;
    let cut = excerpt(&line, 40);
    assert_eq!(cut.before, "…ab ");
    assert_eq!(cut.matched, "abc");
    assert_eq!(cut.after, " tail…");
}

#[test]
fn the_results_of_a_search_lead_to_the_match() {
    let dir = tempfile::tempdir().expect("temporary directory");
    fs::create_dir_all(dir.path().join("src")).expect("folder");
    fs::write(
        dir.path().join("src/main.rs"),
        "fn main() {\n    let needle = 1;\n}\n",
    )
    .expect("write");
    fs::write(dir.path().join("notes.txt"), "no match here\n").expect("write");
    let query = SearchQuery {
        pattern: "needle".into(),
        ..SearchQuery::default()
    };
    let mut results = Results::new(dir.path().to_path_buf());
    search_folder(dir.path(), &query, &AtomicBool::new(false), |found| {
        results.push(found);
    })
    .expect("the query is valid");
    assert_eq!(shown(&results), ["src/main.rs (1)", "  2"]);
    results.step(1, 10);
    let (path, found) = results.selected_match().expect("a match");
    assert_eq!(path, dir.path().join("src/main.rs"));
    assert_eq!((found.line, found.column, found.len), (1, 8, 6));
}
