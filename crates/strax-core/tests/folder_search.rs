//! Find in files over a folder (GOAL.md, M6): `.gitignore` and hidden-file
//! rules, binary files skipped, every text encoding searched, cancellable.
//!
//! The measurement at the end is ignored by default; run it with
//! `cargo test --release -p strax-core --test folder_search -- --ignored --nocapture`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use strax_core::{
    Document, FileMatch, FolderSearchSummary, Loaded, SearchError, SearchQuery, search_folder,
};
use tempfile::TempDir;

fn text(pattern: &str) -> SearchQuery {
    SearchQuery {
        pattern: pattern.into(),
        ..SearchQuery::default()
    }
}

/// A temporary folder with the given files (relative path, contents).
fn folder(files: &[(&str, &[u8])]) -> TempDir {
    let root = tempfile::tempdir().expect("temporary folder");
    for (path, contents) in files {
        write(root.path(), path, contents);
    }
    root
}

fn write(root: &Path, relative: &str, contents: &[u8]) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create folders");
    }
    fs::write(path, contents).expect("write file");
}

fn search(root: &Path, query: &SearchQuery) -> (Vec<FileMatch>, FolderSearchSummary) {
    let mut matches = Vec::new();
    let summary = search_folder(root, query, &AtomicBool::new(false), |found| {
        matches.push(found)
    })
    .expect("valid query");
    (matches, summary)
}

/// Matches as (path relative to the root, line, column, len).
fn places(root: &Path, matches: &[FileMatch]) -> Vec<(String, usize, usize, usize)> {
    matches
        .iter()
        .map(|found| {
            let relative = found.path.strip_prefix(root).expect("path below the root");
            let relative = relative.to_string_lossy().replace('\\', "/");
            (relative, found.line, found.column, found.len)
        })
        .collect()
}

fn relative_paths(root: &Path, matches: &[FileMatch]) -> Vec<String> {
    let mut paths: Vec<String> = places(root, matches).into_iter().map(|p| p.0).collect();
    paths.dedup();
    paths
}

fn utf16le_with_bom(text: &str) -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xFE];
    bytes.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
    bytes
}

#[test]
fn matches_in_nested_folders_report_line_and_char_column() {
    let root = folder(&[
        ("a.txt", b"nothing here\nGr\xC3\xB6\xC3\x9Fe: needle\n"),
        (
            "sub/deeper/b.rs",
            b"// needle\nlet x = 1;\n  needle needle\n",
        ),
        ("sub/c.md", b"no match"),
    ]);
    let (matches, summary) = search(root.path(), &text("needle"));
    assert_eq!(
        places(root.path(), &matches),
        vec![
            ("a.txt".into(), 1, 7, 6),
            ("sub/deeper/b.rs".into(), 0, 3, 6),
            ("sub/deeper/b.rs".into(), 2, 2, 6),
            ("sub/deeper/b.rs".into(), 2, 9, 6),
        ]
    );
    assert_eq!(summary.files_searched, 3);
    assert_eq!(summary.matches, 4);
    assert!(!summary.cancelled);
}

#[test]
fn line_text_is_the_line_without_its_ending() {
    let root = folder(&[("a.txt", b"first\r\n\tthe needle here\r\nlast")]);
    let (matches, _) = search(root.path(), &text("needle"));
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].line_text, "\tthe needle here");
    assert_eq!(matches[0].line_text_start, 0);
    assert!(!matches[0].line_text_continues);
}

#[test]
fn lf_cr_and_crlf_all_end_lines() {
    let root = folder(&[("a.txt", b"one\ntwo\rthree\r\nfour x\n\rx")]);
    let (matches, _) = search(root.path(), &text("x"));
    let lines: Vec<(usize, usize)> = matches.iter().map(|m| (m.line, m.column)).collect();
    assert_eq!(lines, vec![(3, 5), (5, 0)]);
    assert_eq!(matches[0].line_text, "four x");
    assert_eq!(matches[1].line_text, "x");
}

#[test]
fn files_in_gitignore_are_skipped_in_a_git_repository() {
    let root = folder(&[
        (".git/HEAD", b"ref: refs/heads/main\n"),
        (".gitignore", b"target/\n*.log\n"),
        ("main.rs", b"needle"),
        ("debug.log", b"needle"),
        ("target/out.rs", b"needle"),
        ("sub/.gitignore", b"generated.rs\n"),
        ("sub/generated.rs", b"needle"),
        ("sub/kept.rs", b"needle"),
    ]);
    let (matches, _) = search(root.path(), &text("needle"));
    assert_eq!(
        relative_paths(root.path(), &matches),
        vec!["main.rs", "sub/kept.rs"]
    );
}

#[test]
fn gitignore_outside_a_git_repository_does_not_apply() {
    // As in Git: without a repository a .gitignore means nothing. Otherwise
    // a .gitignore in any folder above the searched one would apply too.
    let root = folder(&[(".gitignore", b"*.log\n"), ("debug.log", b"needle")]);
    let (matches, _) = search(root.path(), &text("needle"));
    assert_eq!(relative_paths(root.path(), &matches), vec!["debug.log"]);
}

#[test]
fn gitignore_of_the_repository_applies_when_searching_a_subfolder() {
    let root = folder(&[
        (".git/HEAD", b"ref: refs/heads/main\n"),
        (".gitignore", b"*.log\n"),
        ("sub/debug.log", b"needle"),
        ("sub/main.rs", b"needle"),
    ]);
    let sub = root.path().join("sub");
    let (matches, _) = search(&sub, &text("needle"));
    assert_eq!(relative_paths(&sub, &matches), vec!["main.rs"]);
}

#[test]
fn files_in_dot_ignore_are_skipped() {
    let root = folder(&[
        (".ignore", b"vendor/\n"),
        ("vendor/lib.rs", b"needle"),
        ("a.rs", b"needle"),
    ]);
    let (matches, _) = search(root.path(), &text("needle"));
    assert_eq!(relative_paths(root.path(), &matches), vec!["a.rs"]);
}

#[test]
fn hidden_files_and_folders_are_skipped() {
    let root = folder(&[
        (".env", b"needle"),
        (".git/config", b"needle"),
        ("visible.txt", b"needle"),
    ]);
    let (matches, _) = search(root.path(), &text("needle"));
    assert_eq!(relative_paths(root.path(), &matches), vec!["visible.txt"]);
}

#[test]
fn binary_files_are_skipped_and_counted() {
    let root = folder(&[
        ("image.bin", b"needle\0\0\x01\x02needle"),
        ("text.txt", b"needle"),
    ]);
    let (matches, summary) = search(root.path(), &text("needle"));
    assert_eq!(relative_paths(root.path(), &matches), vec!["text.txt"]);
    assert_eq!(summary.files_skipped_binary, 1);
    assert_eq!(summary.files_searched, 1);
}

#[test]
fn a_large_binary_file_is_skipped() {
    let mut bytes = vec![0u8; 4 * 1024 * 1024];
    bytes.extend_from_slice(b"needle");
    let root = folder(&[("big.bin", &bytes)]);
    let (matches, summary) = search(root.path(), &text("needle"));
    assert!(matches.is_empty());
    assert_eq!(summary.files_skipped_binary, 1);
}

#[test]
fn utf16_files_with_bom_are_searched_in_their_encoding() {
    let root = folder(&[(
        "wide.txt",
        &utf16le_with_bom("erste Zeile\r\nGröße ✓ needle"),
    )]);
    let (matches, summary) = search(root.path(), &text("needle"));
    assert_eq!(
        places(root.path(), &matches),
        vec![("wide.txt".into(), 1, 8, 6)]
    );
    assert_eq!(matches[0].line_text, "Größe ✓ needle");
    assert_eq!(summary.files_skipped_binary, 0);
}

#[test]
fn legacy_encoded_files_are_decoded_before_searching() {
    // Windows-1252: "Größe" is not valid UTF-8 here.
    let root = folder(&[(
        "latin.txt",
        b"Die Gr\xF6\xDFe der Stra\xDFe \xE4ndert sich.",
    )]);
    let (matches, _) = search(root.path(), &text("größe"));
    assert_eq!(
        places(root.path(), &matches),
        vec![("latin.txt".into(), 0, 4, 5)]
    );
}

#[test]
fn a_cancel_flag_set_before_the_start_stops_at_once() {
    let root = folder(&[("a.txt", b"needle"), ("b.txt", b"needle")]);
    let cancel = AtomicBool::new(true);
    let mut matches = 0;
    let summary =
        search_folder(root.path(), &text("needle"), &cancel, |_| matches += 1).expect("valid");
    assert_eq!(matches, 0);
    assert!(summary.cancelled);
    assert_eq!(summary.files_searched, 0);
}

#[test]
fn cancelling_during_the_search_stops_after_the_current_match() {
    let root = folder(&[("a.txt", b"needle needle"), ("b.txt", b"needle")]);
    let cancel = AtomicBool::new(false);
    let mut matches = 0;
    let summary = search_folder(root.path(), &text("needle"), &cancel, |_| {
        matches += 1;
        cancel.store(true, Ordering::Relaxed);
    })
    .expect("valid");
    assert_eq!(matches, 1);
    assert_eq!(summary.matches, 1);
    assert!(summary.cancelled);
}

#[test]
fn regular_expressions_apply() {
    let root = folder(&[("a.txt", b"foo1 fooo22 fo3 bar")]);
    let query = SearchQuery {
        regex: true,
        ..text(r"fo{2,}\d+")
    };
    let (matches, _) = search(root.path(), &query);
    let found: Vec<(usize, usize)> = matches.iter().map(|m| (m.column, m.len)).collect();
    assert_eq!(found, vec![(0, 4), (5, 6)]);
}

#[test]
fn whole_word_skips_matches_inside_words() {
    let root = folder(&[("a.txt", b"cat concat cat_x cat.")]);
    let query = SearchQuery {
        whole_word: true,
        ..text("cat")
    };
    let (matches, _) = search(root.path(), &query);
    let columns: Vec<usize> = matches.iter().map(|m| m.column).collect();
    assert_eq!(columns, vec![0, 17]);
}

#[test]
fn match_case_applies() {
    let root = folder(&[("a.txt", b"Needle needle NEEDLE")]);
    let query = SearchQuery {
        match_case: true,
        ..text("needle")
    };
    let (matches, _) = search(root.path(), &query);
    let columns: Vec<usize> = matches.iter().map(|m| m.column).collect();
    assert_eq!(columns, vec![7]);
}

#[test]
fn invalid_queries_are_rejected_before_walking() {
    let root = folder(&[("a.txt", b"x")]);
    let cancel = AtomicBool::new(false);
    assert_eq!(
        search_folder(root.path(), &text(""), &cancel, |_| {}),
        Err(SearchError::EmptyPattern)
    );
    let broken = SearchQuery {
        regex: true,
        ..text("(")
    };
    assert!(matches!(
        search_folder(root.path(), &broken, &cancel, |_| {}),
        Err(SearchError::InvalidPattern(_))
    ));
}

#[test]
fn long_lines_are_cut_to_an_excerpt_around_the_match() {
    let line = format!("{}needle{}", "ä".repeat(5_000), "b".repeat(5_000));
    let root = folder(&[("long.txt", format!("x\n{line}\ny").as_bytes())]);
    let (matches, _) = search(root.path(), &text("needle"));
    let found = &matches[0];
    assert_eq!((found.line, found.column), (1, 5_000));
    assert!(found.line_text.chars().count() <= 500);
    assert!(found.line_text_start > 0);
    assert!(found.line_text_continues);
    let offset = found.column - found.line_text_start;
    let excerpt: String = found.line_text.chars().skip(offset).take(6).collect();
    assert_eq!(excerpt, "needle");
}

#[test]
fn many_matches_on_one_long_line_each_get_their_column() {
    let line = "needle ".repeat(20_000);
    let root = folder(&[("long.txt", line.as_bytes())]);
    let (matches, summary) = search(root.path(), &text("needle"));
    assert_eq!(summary.matches, 20_000);
    assert!(
        matches
            .iter()
            .enumerate()
            .all(|(index, m)| m.column == index * 7)
    );
    assert!(matches.iter().all(|m| m.line_text.chars().count() <= 500));
}

#[test]
fn matches_in_files_larger_than_a_scan_piece_are_all_found() {
    // Several megabytes, so the file is scanned in more than one piece.
    let line = "some ordinary text without the word\n";
    let mut contents = String::new();
    let mut expected = Vec::new();
    for index in 0..300_000 {
        if index % 50_000 == 7 {
            contents.push_str("here is the needle\n");
            expected.push(index);
        } else {
            contents.push_str(line);
        }
    }
    let root = folder(&[("big.txt", contents.as_bytes())]);
    let (matches, summary) = search(root.path(), &text("needle"));
    let lines: Vec<usize> = matches.iter().map(|m| m.line).collect();
    assert_eq!(lines, expected);
    assert_eq!(summary.files_searched, 1);
}

#[test]
fn scan_pieces_give_the_same_matches_as_the_whole_text() {
    // Five megabytes of lines made only of `x`: a piece cut inside a line
    // would add matches for `^x` or `x$` at the cut.
    let contents = format!("{}\n", "x".repeat(99)).repeat(50_000);
    let root = folder(&[("lines.txt", contents.as_bytes())]);
    let document = match Document::from_bytes(contents.as_bytes()) {
        Loaded::Text(document) => document,
        Loaded::Binary { .. } => panic!("text"),
    };
    for pattern in [r"^x|x$", "^", "$", r"\n", "xx"] {
        let query = SearchQuery {
            regex: true,
            ..text(pattern)
        };
        let summary = search_folder(root.path(), &query, &AtomicBool::new(false), |_| {})
            .expect("valid query");
        assert_eq!(
            Ok(summary.matches),
            document.count_matches(&query),
            "pattern {pattern:?}"
        );
    }
}

#[cfg(unix)]
#[test]
fn unreadable_files_are_skipped_and_counted() {
    use std::os::unix::fs::PermissionsExt;

    let root = folder(&[("locked.txt", b"needle"), ("open.txt", b"needle")]);
    let locked = root.path().join("locked.txt");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).expect("chmod");
    if fs::read(&locked).is_ok() {
        // Running as root: permissions do not lock anything.
        return;
    }
    let (matches, summary) = search(root.path(), &text("needle"));
    assert_eq!(relative_paths(root.path(), &matches), vec!["open.txt"]);
    assert_eq!(summary.files_skipped_unreadable, 1);
    assert_eq!(summary.files_searched, 1);
}

// Measurement (ignored by default, see the module comment)

const MEASURE_FILES: usize = 2_000;
const MEASURE_FILE_LEN: usize = 25 * 1024;
const MEASURE_RUNS: usize = 5;

/// Source-like lines; every 40th file contains the needle twice.
fn write_measure_folder(root: &Path) -> usize {
    let lines = [
        "fn process(items: &[Item]) -> Result<Summary, Error> {\n",
        "    let mut total = 0;\n",
        "    for item in items.iter().filter(|item| item.enabled) {\n",
        "        total += item.weight * FACTOR; // keep the order stable\n",
        "    }\n",
        "    Ok(Summary { total, count: items.len() })\n",
        "}\n",
        "\n",
    ];
    let mut expected = 0;
    for index in 0..MEASURE_FILES {
        let mut contents = String::with_capacity(MEASURE_FILE_LEN + 100);
        let mut line = index;
        while contents.len() < MEASURE_FILE_LEN {
            contents.push_str(lines[line % lines.len()]);
            line += 7;
        }
        if index % 40 == 0 {
            contents.insert_str(contents.len() / 3, "// unusual_needle here\n");
            contents.push_str("const UNUSUAL_NEEDLE: u32 = 1;\n");
            expected += 2;
        }
        let path = format!("dir{:02}/sub{}/file{index:04}.rs", index % 40, index % 3);
        write(root, &path, contents.as_bytes());
    }
    expected
}

fn median(mut durations: Vec<Duration>) -> Duration {
    durations.sort();
    durations[durations.len() / 2]
}

fn measure(root: &Path, query: &SearchQuery, expected: usize) -> (Duration, Duration, Duration) {
    let mut durations = Vec::new();
    for _ in 0..MEASURE_RUNS {
        let start = Instant::now();
        let (_, summary) = search(root, query);
        durations.push(start.elapsed());
        assert_eq!(summary.matches, expected);
        assert_eq!(summary.files_searched, MEASURE_FILES);
    }
    let min = *durations.iter().min().expect("runs");
    let max = *durations.iter().max().expect("runs");
    (median(durations), min, max)
}

#[test]
#[ignore = "measurement, run with --release --ignored --nocapture"]
fn measure_searching_2000_files() {
    let root = tempfile::tempdir().expect("temporary folder");
    let expected = write_measure_folder(root.path());
    let total: u64 = walk_sizes(root.path());
    let ms = |duration: Duration| duration.as_secs_f64() * 1000.0;
    for (name, query) in [
        ("literal, ignore case", text("unusual_needle")),
        (
            "literal, match case",
            SearchQuery {
                match_case: true,
                ..text("UNUSUAL_NEEDLE")
            },
        ),
    ] {
        let expected = if query.match_case {
            expected / 2
        } else {
            expected
        };
        let (median, min, max) = measure(root.path(), &query, expected);
        println!(
            "{name}: {MEASURE_FILES} files, {total} bytes, {expected} matches; \
             {MEASURE_RUNS} runs: median {:.1} ms, min {:.1} ms, max {:.1} ms",
            ms(median),
            ms(min),
            ms(max),
        );
    }
}

fn walk_sizes(path: &Path) -> u64 {
    let mut total = 0;
    let mut pending: Vec<PathBuf> = vec![path.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(directory).expect("read folder") {
            let entry = entry.expect("entry");
            let metadata = entry.metadata().expect("metadata");
            if metadata.is_dir() {
                pending.push(entry.path());
            } else {
                total += metadata.len();
            }
        }
    }
    total
}
