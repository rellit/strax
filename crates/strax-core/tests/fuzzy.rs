//! Fuzzy matching for quick open (Ctrl+P): which paths match a query, in
//! which order, and which letters to highlight.

use strax_core::{fuzzy_match, rank_matches};

fn ranked(query: &str, paths: &[&str]) -> Vec<String> {
    rank_matches(query, paths.iter().copied(), usize::MAX)
        .into_iter()
        .map(|(index, _)| paths[index].to_string())
        .collect()
}

#[test]
fn query_letters_must_appear_in_order() {
    assert!(fuzzy_match("abc", "a_b_c.txt").is_some());
    assert!(fuzzy_match("abc", "cba.txt").is_none());
}

#[test]
fn matching_ignores_case() {
    assert!(fuzzy_match("readme", "README.md").is_some());
    assert!(fuzzy_match("README", "readme.md").is_some());
}

#[test]
fn an_empty_query_matches_everything() {
    let found = fuzzy_match("", "src/main.rs").expect("matches");
    assert!(found.positions.is_empty());
}

#[test]
fn positions_mark_the_matched_characters() {
    let found = fuzzy_match("mn", "src/main.rs").expect("matches");
    assert_eq!(found.positions, [4, 7]);
}

#[test]
fn positions_count_characters_not_bytes() {
    let found = fuzzy_match("ü", "docs/Übersicht.md").expect("matches");
    assert_eq!(found.positions, [5]);
}

#[test]
fn the_file_name_beats_the_folder() {
    assert_eq!(
        ranked("main", &["main/other.rs", "src/main.rs"]),
        ["src/main.rs", "main/other.rs"]
    );
}

#[test]
fn consecutive_letters_beat_scattered_ones() {
    assert_eq!(
        ranked("edit", &["e_dummy_it.rs", "editor.rs"]),
        ["editor.rs", "e_dummy_it.rs"]
    );
}

#[test]
fn word_starts_beat_letters_inside_words() {
    assert_eq!(
        ranked("fb", &["src/fabric.rs", "src/foo_bar.rs"]),
        ["src/foo_bar.rs", "src/fabric.rs"]
    );
    assert_eq!(
        ranked("fb", &["src/fabric.rs", "src/FooBar.rs"]),
        ["src/FooBar.rs", "src/fabric.rs"]
    );
}

#[test]
fn shorter_paths_win_a_tie() {
    assert_eq!(
        ranked("lib", &["crates/core/src/lib.rs", "src/lib.rs"]),
        ["src/lib.rs", "crates/core/src/lib.rs"]
    );
}

#[test]
fn words_of_the_query_match_anywhere_in_the_path() {
    assert_eq!(
        ranked("core lib", &["core/src/lib.rs", "app/src/lib.rs"]),
        ["core/src/lib.rs"]
    );
    assert_eq!(
        ranked("lib core", &["core/src/lib.rs"]),
        ["core/src/lib.rs"]
    );
}

#[test]
fn backslashes_separate_folders_too() {
    assert_eq!(
        ranked("main", &["main\\other.rs", "src\\main.rs"]),
        ["src\\main.rs", "main\\other.rs"]
    );
}

#[test]
fn the_limit_keeps_the_best_matches() {
    let paths = ["a/xyz.rs", "xyz.rs", "b/c/xyz.rs", "nothing.rs"];
    assert_eq!(
        rank_matches("xyz", paths.iter().copied(), 2)
            .into_iter()
            .map(|(index, _)| paths[index])
            .collect::<Vec<_>>(),
        ["xyz.rs", "a/xyz.rs"]
    );
}

/// Quick open must keep up with typing in a large folder.
/// `cargo test --release -p strax-core --test fuzzy -- --ignored --nocapture`
#[test]
#[ignore = "measurement"]
fn ranking_100_000_paths_is_fast() {
    let words = [
        "src", "core", "app", "editor", "view", "test", "docs", "main", "util", "model",
    ];
    let paths: Vec<String> = (0..100_000usize)
        .map(|n| {
            format!(
                "{}/{}/{}_{n}.rs",
                words[n % 10],
                words[(n / 10) % 10],
                words[(n / 100) % 10]
            )
        })
        .collect();
    for query in ["e", "edvw", "coremain", "zzz"] {
        let mut times = Vec::new();
        for _ in 0..11 {
            let start = std::time::Instant::now();
            let found = rank_matches(query, paths.iter().map(String::as_str), 50);
            times.push(start.elapsed());
            std::hint::black_box(found);
        }
        times.sort();
        println!("query {query:>9}: median {:?}", times[times.len() / 2]);
    }
}
