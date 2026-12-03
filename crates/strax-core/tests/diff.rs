//! Comparing two texts (GOAL.md, M8): line diff with Myers, ignore options,
//! cancellation and deadline, highlighting inside changed lines, and taking a
//! block from one side to the other.
//!
//! The measurements at the end are ignored by default; run them with
//! `cargo test --release -p strax-core --test diff -- --ignored --nocapture`.

use std::ops::Range;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use strax_core::{
    BlockEdit, Command, DiffOptions, Direction, Document, Hunk, InlineDiff, LineBoundary, LineDiff,
    LineEnding, Loaded, Whitespace, diff_inline, diff_lines, take_block,
};

// ---------------------------------------------------------------------------
// Helpers

fn diff(a: &[&str], b: &[&str]) -> LineDiff {
    diff_with(a, b, &DiffOptions::default())
}

fn diff_with(a: &[&str], b: &[&str], options: &DiffOptions) -> LineDiff {
    diff_lines(a, b, options, &AtomicBool::new(false)).expect("nothing cancels this comparison")
}

fn hunk(a: Range<usize>, b: Range<usize>) -> Hunk {
    Hunk { a, b }
}

fn options(whitespace: Whitespace, ignore_case: bool) -> DiffOptions {
    DiffOptions {
        whitespace,
        ignore_case,
        ..DiffOptions::default()
    }
}

/// Checks the shape of the hunks and rebuilds B from A: equal stretches are
/// taken from A, the hunks from B.
fn rebuild<'t>(a: &[&'t str], b: &[&'t str], hunks: &[Hunk]) -> Vec<&'t str> {
    let mut rebuilt = Vec::new();
    let (mut next_a, mut next_b) = (0, 0);
    for (index, hunk) in hunks.iter().enumerate() {
        assert!(
            !hunk.a.is_empty() || !hunk.b.is_empty(),
            "empty hunk {hunk:?}"
        );
        assert!(
            hunk.a.start >= next_a && hunk.b.start >= next_b,
            "hunk {hunk:?} overlaps its predecessor"
        );
        assert_eq!(
            hunk.a.start - next_a,
            hunk.b.start - next_b,
            "equal stretches before {hunk:?} differ in length"
        );
        if index > 0 {
            assert!(
                hunk.a.start > next_a,
                "touching hunks not merged: {hunks:?}"
            );
        }
        rebuilt.extend_from_slice(&a[next_a..hunk.a.start]);
        rebuilt.extend_from_slice(&b[hunk.b.clone()]);
        next_a = hunk.a.end;
        next_b = hunk.b.end;
    }
    assert_eq!(
        a.len() - next_a,
        b.len() - next_b,
        "final equal stretches differ in length"
    );
    rebuilt.extend_from_slice(&a[next_a..]);
    rebuilt
}

/// Number of deleted plus inserted lines.
fn edit_count(hunks: &[Hunk]) -> usize {
    hunks.iter().map(|hunk| hunk.a.len() + hunk.b.len()).sum()
}

/// Length of a longest common subsequence, by plain dynamic programming.
fn lcs_len<T: PartialEq>(a: &[T], b: &[T]) -> usize {
    let mut row = vec![0usize; b.len() + 1];
    for x in a {
        let mut diagonal = 0;
        for (j, y) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = if x == y {
                diagonal + 1
            } else {
                above.max(row[j])
            };
            diagonal = above;
        }
    }
    row[b.len()]
}

/// The smallest possible number of deleted plus inserted lines.
fn optimal_edit_count<T: PartialEq>(a: &[T], b: &[T]) -> usize {
    a.len() + b.len() - 2 * lcs_len(a, b)
}

/// A line as the comparison sees it under the given options (independent
/// re-implementation for the tests).
fn normalized(line: &str, options: &DiffOptions) -> String {
    let line = match options.whitespace {
        Whitespace::Significant => line,
        Whitespace::IgnoreTrailing | Whitespace::IgnoreAll => line.trim_end(),
    };
    let without_whitespace: String = match options.whitespace {
        Whitespace::IgnoreAll => line.chars().filter(|c| !c.is_whitespace()).collect(),
        _ => line.to_string(),
    };
    if options.ignore_case {
        without_whitespace.to_lowercase()
    } else {
        without_whitespace
    }
}

/// xorshift64*: small deterministic generator for the property tests.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed ^ 0x9E37_79B9_7F4A_7C15)
    }

    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    fn pick<'t>(&mut self, items: &[&'t str]) -> &'t str {
        items[self.below(items.len())]
    }
}

fn random_text<'t>(rng: &mut Rng, alphabet: &[&'t str], max_len: usize) -> Vec<&'t str> {
    let len = rng.below(max_len + 1);
    (0..len).map(|_| rng.pick(alphabet)).collect()
}

/// `text` with a few random insertions, deletions and replacements.
fn edited<'t>(rng: &mut Rng, text: &[&'t str], alphabet: &[&'t str]) -> Vec<&'t str> {
    let mut result = text.to_vec();
    for _ in 0..rng.below(6) {
        let position = rng.below(result.len() + 1);
        match rng.below(3) {
            0 => result.insert(position, rng.pick(alphabet)),
            1 if position < result.len() => {
                result.remove(position);
            }
            _ if position < result.len() => result[position] = rng.pick(alphabet),
            _ => {}
        }
    }
    result
}

/// Either two unrelated texts or a text and an edited copy.
fn random_pair<'t>(
    rng: &mut Rng,
    alphabet: &[&'t str],
    max_len: usize,
) -> (Vec<&'t str>, Vec<&'t str>) {
    let a = random_text(rng, alphabet, max_len);
    let b = if rng.below(2) == 0 {
        edited(rng, &a, alphabet)
    } else {
        random_text(rng, alphabet, max_len)
    };
    (a, b)
}

const LETTERS: &[&str] = &["a", "b", "c", "d", ""];

/// Lines that differ only in whitespace or case, so the options matter.
const LOOSE_LINES: &[&str] = &[
    "a", "a ", " a", "A", "a\t", "b c", "bc", "B C", "b  c ", "", " ", "Ä", "ä",
];

// ---------------------------------------------------------------------------
// Line diff: edge cases

#[test]
fn identical_texts_have_no_hunks() {
    let text = ["fn main() {", "    run();", "}"];
    let result = diff(&text, &text);
    assert!(result.hunks.is_empty());
    assert!(result.exact);
}

#[test]
fn two_empty_texts_have_no_hunks() {
    assert_eq!(diff(&[], &[]).hunks, []);
}

#[test]
fn text_against_empty_text_is_one_deletion() {
    let result = diff(&["a", "b"], &[]);
    assert_eq!(result.hunks, [hunk(0..2, 0..0)]);
    assert!(result.hunks[0].is_deletion());
}

#[test]
fn empty_text_against_text_is_one_insertion() {
    let result = diff(&[], &["a", "b"]);
    assert_eq!(result.hunks, [hunk(0..0, 0..2)]);
    assert!(result.hunks[0].is_insertion());
}

#[test]
fn completely_different_texts_are_one_replacement() {
    let result = diff(&["a", "b", "c"], &["x", "y"]);
    assert_eq!(result.hunks, [hunk(0..3, 0..2)]);
    assert!(result.exact);
}

#[test]
fn inserted_lines_become_insertion_hunks() {
    let result = diff(&["a", "b", "c"], &["a", "x", "b", "c", "y"]);
    assert_eq!(result.hunks, [hunk(1..1, 1..2), hunk(3..3, 4..5)]);
}

#[test]
fn deleted_lines_become_deletion_hunks() {
    let result = diff(&["a", "x", "b", "c", "y"], &["a", "b", "c"]);
    assert_eq!(result.hunks, [hunk(1..2, 1..1), hunk(4..5, 3..3)]);
}

#[test]
fn changed_line_between_equal_lines_is_one_replacement() {
    let result = diff(&["a", "b", "c"], &["a", "B", "c"]);
    assert_eq!(result.hunks, [hunk(1..2, 1..2)]);
    assert!(!result.hunks[0].is_insertion() && !result.hunks[0].is_deletion());
}

// ---------------------------------------------------------------------------
// Line diff: options

#[test]
fn trailing_whitespace_counts_by_default() {
    assert_eq!(diff(&["a", "b "], &["a", "b"]).hunks, [hunk(1..2, 1..2)]);
}

#[test]
fn trailing_whitespace_is_ignored_when_asked() {
    let result = diff_with(
        &["a", "b \t"],
        &["a", "b"],
        &options(Whitespace::IgnoreTrailing, false),
    );
    assert!(result.hunks.is_empty());
}

#[test]
fn ignoring_trailing_whitespace_keeps_leading_whitespace_significant() {
    let result = diff_with(
        &["  b"],
        &["b"],
        &options(Whitespace::IgnoreTrailing, false),
    );
    assert_eq!(result.hunks, [hunk(0..1, 0..1)]);
}

#[test]
fn ignoring_all_whitespace_ignores_whitespace_inside_lines() {
    let result = diff_with(
        &["let x = 1;", "\tcall( a, b )"],
        &["let x=1;", "call(a,b)  "],
        &options(Whitespace::IgnoreAll, false),
    );
    assert!(result.hunks.is_empty());
}

#[test]
fn case_counts_by_default() {
    assert_eq!(diff(&["Ärger"], &["ärger"]).hunks, [hunk(0..1, 0..1)]);
}

#[test]
fn case_is_ignored_when_asked() {
    let result = diff_with(
        &["ÄRGER mit Größe"],
        &["ärger MIT größe"],
        &options(Whitespace::Significant, true),
    );
    assert!(result.hunks.is_empty());
}

// ---------------------------------------------------------------------------
// Line diff: cancellation and deadline

/// Two texts whose difference needs a real search (no common prefix or
/// suffix, many repeated lines).
fn hard_pair(len: usize) -> (Vec<&'static str>, Vec<&'static str>) {
    let mut rng = Rng::new(99);
    let a = (0..len).map(|_| rng.pick(&["x", "y", "z"])).collect();
    let b = (0..len).map(|_| rng.pick(&["x", "y", "z"])).collect();
    (a, b)
}

#[test]
fn set_cancel_flag_cancels_the_comparison() {
    let (a, b) = hard_pair(200);
    let result = diff_lines(&a, &b, &DiffOptions::default(), &AtomicBool::new(true));
    assert!(result.is_err());
}

#[test]
fn expired_deadline_marks_the_result_as_inexact() {
    let (a, b) = hard_pair(2000);
    let options = DiffOptions {
        deadline: Some(Instant::now()),
        ..DiffOptions::default()
    };
    assert!(!diff_with(&a, &b, &options).exact);
}

#[test]
fn expired_deadline_result_still_rebuilds_b() {
    let (a, b) = hard_pair(2000);
    let options = DiffOptions {
        deadline: Some(Instant::now()),
        ..DiffOptions::default()
    };
    let result = diff_with(&a, &b, &options);
    assert_eq!(rebuild(&a, &b, &result.hunks), b);
}

#[test]
fn deadline_reached_during_the_search_still_rebuilds_b() {
    let (a, b) = hard_pair(20_000);
    let options = DiffOptions {
        deadline: Some(Instant::now() + Duration::from_millis(5)),
        ..DiffOptions::default()
    };
    let result = diff_with(&a, &b, &options);
    assert_eq!(rebuild(&a, &b, &result.hunks), b);
}

#[test]
fn future_deadline_keeps_the_result_exact() {
    let (a, b) = hard_pair(300);
    let options = DiffOptions {
        deadline: Some(Instant::now() + Duration::from_secs(3600)),
        ..DiffOptions::default()
    };
    let result = diff_with(&a, &b, &options);
    assert!(result.exact);
    assert_eq!(edit_count(&result.hunks), optimal_edit_count(&a, &b));
}

// ---------------------------------------------------------------------------
// Line diff: properties

/// All texts over `alphabet` with up to `max_len` lines.
fn all_texts(alphabet: &[&'static str], max_len: usize) -> Vec<Vec<&'static str>> {
    let mut texts = vec![Vec::new()];
    let mut previous = vec![Vec::new()];
    for _ in 0..max_len {
        let longer: Vec<Vec<&str>> = previous
            .iter()
            .flat_map(|text: &Vec<&'static str>| {
                alphabet.iter().map(move |line| {
                    let mut text = text.clone();
                    text.push(*line);
                    text
                })
            })
            .collect();
        texts.extend(longer.iter().cloned());
        previous = longer;
    }
    texts
}

#[test]
fn every_pair_of_short_texts_gets_a_minimal_diff() {
    for alphabet in [&["0", "1"][..], &["0", "1", "2"][..]] {
        let max_len = if alphabet.len() == 2 { 6 } else { 4 };
        let texts = all_texts(alphabet, max_len);
        for a in &texts {
            for b in &texts {
                let result = diff(a, b);
                assert_eq!(rebuild(a, b, &result.hunks), *b, "{a:?} → {b:?}");
                assert_eq!(
                    edit_count(&result.hunks),
                    optimal_edit_count(a, b),
                    "{a:?} → {b:?}: {:?}",
                    result.hunks
                );
            }
        }
    }
}

#[test]
fn hunks_applied_to_a_rebuild_b_for_random_texts() {
    let mut rng = Rng::new(1);
    for _ in 0..3000 {
        let (a, b) = random_pair(&mut rng, LETTERS, 30);
        let result = diff(&a, &b);
        assert!(result.exact);
        assert_eq!(rebuild(&a, &b, &result.hunks), b, "{a:?} → {b:?}");
    }
}

#[test]
fn random_diffs_are_minimal() {
    let mut rng = Rng::new(2);
    for _ in 0..3000 {
        let (a, b) = random_pair(&mut rng, LETTERS, 30);
        let result = diff(&a, &b);
        assert_eq!(
            edit_count(&result.hunks),
            optimal_edit_count(&a, &b),
            "{a:?} → {b:?}: {:?}",
            result.hunks
        );
    }
}

#[test]
fn random_diffs_of_long_texts_are_minimal() {
    let mut rng = Rng::new(3);
    for max_len in [200, 400, 600] {
        let (a, b) = random_pair(&mut rng, &["a", "b", "c", "d", "e", "f"], max_len);
        let result = diff(&a, &b);
        assert_eq!(rebuild(&a, &b, &result.hunks), b);
        assert_eq!(edit_count(&result.hunks), optimal_edit_count(&a, &b));
    }
}

#[test]
fn random_diffs_with_ignore_options_are_minimal_under_those_options() {
    let mut rng = Rng::new(4);
    for _ in 0..3000 {
        let whitespace = [
            Whitespace::Significant,
            Whitespace::IgnoreTrailing,
            Whitespace::IgnoreAll,
        ][rng.below(3)];
        let options = options(whitespace, rng.below(2) == 0);
        let (a, b) = random_pair(&mut rng, LOOSE_LINES, 20);
        let result = diff_with(&a, &b, &options);
        let normalized_a: Vec<String> = a.iter().map(|line| normalized(line, &options)).collect();
        let normalized_b: Vec<String> = b.iter().map(|line| normalized(line, &options)).collect();
        let rebuilt: Vec<String> = rebuild(&a, &b, &result.hunks)
            .iter()
            .map(|line| normalized(line, &options))
            .collect();
        assert_eq!(rebuilt, normalized_b, "{a:?} → {b:?} with {options:?}");
        assert_eq!(
            edit_count(&result.hunks),
            optimal_edit_count(&normalized_a, &normalized_b),
            "{a:?} → {b:?} with {options:?}: {:?}",
            result.hunks
        );
    }
}

// ---------------------------------------------------------------------------
// Highlighting inside changed lines

fn marked<'t>(line: &'t str, ranges: &[Range<usize>]) -> Vec<&'t str> {
    ranges.iter().map(|range| &line[range.clone()]).collect()
}

/// The text outside the marked ranges.
fn unmarked(line: &str, ranges: &[Range<usize>]) -> String {
    let mut text = String::new();
    let mut next = 0;
    for range in ranges {
        text.push_str(&line[next..range.start]);
        next = range.end;
    }
    text.push_str(&line[next..]);
    text
}

fn assert_well_formed(line: &str, ranges: &[Range<usize>]) {
    let mut previous_end = None;
    for range in ranges {
        assert!(range.start < range.end, "empty range in {ranges:?}");
        assert!(range.end <= line.len(), "range beyond the line: {ranges:?}");
        assert!(line.is_char_boundary(range.start) && line.is_char_boundary(range.end));
        if let Some(end) = previous_end {
            assert!(range.start > end, "ranges overlap or touch: {ranges:?}");
        }
        previous_end = Some(range.end);
    }
}

#[test]
fn inline_equal_lines_have_no_ranges() {
    let line = "let total = price * count;";
    assert_eq!(
        diff_inline(line, line, &DiffOptions::default()),
        InlineDiff::default()
    );
}

#[test]
fn inline_changed_word_is_marked_on_both_sides() {
    let (a, b) = ("let total = sum;", "let count = sum;");
    let result = diff_inline(a, b, &DiffOptions::default());
    assert_eq!(marked(a, &result.a), ["total"]);
    assert_eq!(marked(b, &result.b), ["count"]);
}

#[test]
fn inline_similar_words_are_narrowed_to_characters() {
    let (a, b) = ("request id=4711 ok", "request id=4712 ok");
    let result = diff_inline(a, b, &DiffOptions::default());
    assert_eq!(marked(a, &result.a), ["1"]);
    assert_eq!(marked(b, &result.b), ["2"]);
}

#[test]
fn inline_inserted_word_is_marked_only_on_the_inserting_side() {
    let (a, b) = ("send the mail", "send the urgent mail");
    let result = diff_inline(a, b, &DiffOptions::default());
    assert!(result.a.is_empty());
    assert_eq!(result.b.len(), 1);
    assert_eq!(marked(b, &result.b)[0].trim(), "urgent");
}

#[test]
fn inline_marks_whole_grapheme_clusters() {
    let (a, b) = ("Daumen 👍🏽", "Daumen 👍🏿");
    let result = diff_inline(a, b, &DiffOptions::default());
    assert_eq!(marked(a, &result.a), ["👍🏽"]);
    assert_eq!(marked(b, &result.b), ["👍🏿"]);
}

#[test]
fn inline_ignores_case_when_asked() {
    let result = diff_inline(
        "Größe Ändern",
        "größe ändern",
        &options(Whitespace::Significant, true),
    );
    assert_eq!(result, InlineDiff::default());
}

#[test]
fn inline_ignores_whitespace_when_asked() {
    let result = diff_inline(
        "call( a,  b )",
        "call(a, b)\t",
        &options(Whitespace::IgnoreAll, false),
    );
    assert_eq!(result, InlineDiff::default());
}

#[test]
fn inline_unmarked_text_is_equal_on_both_sides() {
    let pieces = [
        "ab", "c", " ", "  ", ".", "ä", "ß", "1", "_", "x1", "👋🏽", "Ab",
    ];
    let mut rng = Rng::new(5);
    for _ in 0..3000 {
        let (a, b) = random_pair(&mut rng, &pieces, 12);
        let (a, b) = (a.concat(), b.concat());
        let result = diff_inline(&a, &b, &DiffOptions::default());
        assert_well_formed(&a, &result.a);
        assert_well_formed(&b, &result.b);
        assert_eq!(
            unmarked(&a, &result.a),
            unmarked(&b, &result.b),
            "{a:?} → {b:?}: {result:?}"
        );
    }
}

#[test]
fn inline_long_unrelated_lines_still_get_valid_ranges() {
    let words = ["alpha", "beta", "gamma", "delta", " ", "=", "1", "2"];
    let mut rng = Rng::new(6);
    let a: String = (0..20_000).map(|_| rng.pick(&words)).collect();
    let b: String = (0..20_000).map(|_| rng.pick(&words)).collect();
    let result = diff_inline(&a, &b, &DiffOptions::default());
    assert_well_formed(&a, &result.a);
    assert_well_formed(&b, &result.b);
    assert_eq!(unmarked(&a, &result.a), unmarked(&b, &result.b));
}

// ---------------------------------------------------------------------------
// Taking a block from one side to the other

/// Byte offset of a line boundary in `lines` joined with `eol`.
fn offset(lines: &[&str], boundary: LineBoundary, eol: &str) -> usize {
    let start_of = |line: usize| -> usize {
        lines[..line]
            .iter()
            .map(|text| text.len() + eol.len())
            .sum()
    };
    match boundary {
        LineBoundary::Start(line) => start_of(line),
        LineBoundary::End(line) => start_of(line) + lines[line].len(),
    }
}

/// The target text after the edit.
fn apply(target: &[&str], edit: &BlockEdit, eol: &str) -> String {
    let text = target.join(eol);
    let start = offset(target, edit.start, eol);
    let end = offset(target, edit.end, eol);
    format!("{}{}{}", &text[..start], edit.text, &text[end..])
}

#[test]
fn taking_a_changed_block_replaces_the_lines_of_the_other_side() {
    let (a, b) = (["a", "x", "c"], ["a", "y", "z", "c"]);
    let hunk = hunk(1..2, 1..3);
    let into_a = take_block(&a, &b, &hunk, Direction::BToA, LineEnding::Lf).unwrap();
    assert_eq!(
        into_a,
        BlockEdit {
            start: LineBoundary::Start(1),
            end: LineBoundary::End(1),
            text: "y\nz".to_string(),
        }
    );
    let into_b = take_block(&a, &b, &hunk, Direction::AToB, LineEnding::Lf).unwrap();
    assert_eq!(apply(&b, &into_b, "\n"), "a\nx\nc");
}

#[test]
fn taking_an_insertion_inserts_whole_lines_before_the_next_line() {
    let (a, b) = (["a", "c"], ["a", "b", "c"]);
    let edit = take_block(&a, &b, &hunk(1..1, 1..2), Direction::BToA, LineEnding::Lf).unwrap();
    assert_eq!(
        edit,
        BlockEdit {
            start: LineBoundary::Start(1),
            end: LineBoundary::Start(1),
            text: "b\n".to_string(),
        }
    );
}

#[test]
fn taking_lines_after_the_last_line_appends_them() {
    let (a, b) = (["a"], ["a", "b"]);
    let edit = take_block(&a, &b, &hunk(1..1, 1..2), Direction::BToA, LineEnding::Lf).unwrap();
    assert_eq!(apply(&a, &edit, "\n"), "a\nb");
}

#[test]
fn taking_a_deletion_removes_the_lines_with_their_line_endings() {
    let (a, b) = (["a", "b", "c"], ["a", "c"]);
    let edit = take_block(&a, &b, &hunk(1..2, 1..1), Direction::BToA, LineEnding::Lf).unwrap();
    assert_eq!(apply(&a, &edit, "\n"), "a\nc");
}

#[test]
fn taking_a_deletion_at_the_end_removes_the_line_ending_before_it() {
    let (a, b) = (["a", "b"], ["a"]);
    let edit = take_block(&a, &b, &hunk(1..2, 1..1), Direction::BToA, LineEnding::Lf).unwrap();
    assert_eq!(apply(&a, &edit, "\n"), "a");
}

#[test]
fn taking_a_block_joins_its_lines_with_the_given_line_ending() {
    let (a, b) = (["a", "x", "c"], ["a", "y", "z", "c"]);
    let edit = take_block(&a, &b, &hunk(1..2, 1..3), Direction::BToA, LineEnding::CrLf).unwrap();
    assert_eq!(edit.text, "y\r\nz");
}

#[test]
fn taking_a_hunk_outside_the_lines_gives_no_edit() {
    let (a, b) = (["a"], ["b"]);
    assert_eq!(
        take_block(&a, &b, &hunk(0..1, 0..2), Direction::BToA, LineEnding::Lf),
        None
    );
}

#[test]
fn taking_any_block_makes_the_target_equal_the_source_there() {
    let mut rng = Rng::new(7);
    for _ in 0..2000 {
        let (a, b) = random_pair(&mut rng, LETTERS, 12);
        for hunk in diff(&a, &b).hunks {
            for direction in [Direction::AToB, Direction::BToA] {
                let (source, source_lines, target, target_lines) = match direction {
                    Direction::AToB => (&a, &hunk.a, &b, &hunk.b),
                    Direction::BToA => (&b, &hunk.b, &a, &hunk.a),
                };
                let expected: Vec<&str> = target[..target_lines.start]
                    .iter()
                    .chain(&source[source_lines.clone()])
                    .chain(&target[target_lines.end..])
                    .copied()
                    .collect();
                let edit = take_block(&a, &b, &hunk, direction, LineEnding::Lf).unwrap();
                assert_eq!(
                    apply(target, &edit, "\n"),
                    expected.join("\n"),
                    "{a:?} / {b:?}, {hunk:?} {direction:?}: {edit:?}"
                );
            }
        }
    }
}

/// A document with `text` as its content.
fn document(text: &str) -> Document {
    match Document::from_bytes(text.as_bytes()) {
        Loaded::Text(document) => document,
        Loaded::Binary { .. } => panic!("text loaded as binary"),
    }
}

/// The line texts of a document, as `diff_lines` takes them.
fn lines_of(document: &Document) -> Vec<String> {
    document
        .lines(0, document.len_lines())
        .map(|line| line.text.into_owned())
        .collect()
}

/// Takes `hunk` from `source` into `target` as the comparison view does.
fn take_into(target: &mut Document, source: &Document, hunk: &Hunk) -> bool {
    let (target_lines, source_lines) = (lines_of(target), lines_of(source));
    let target_lines: Vec<&str> = target_lines.iter().map(String::as_str).collect();
    let source_lines: Vec<&str> = source_lines.iter().map(String::as_str).collect();
    let edit = take_block(
        &target_lines,
        &source_lines,
        hunk,
        Direction::BToA,
        target.line_ending(),
    )
    .expect("the hunk fits the lines");
    target.apply_block_edit(&edit)
}

#[test]
fn a_block_taken_into_a_document_makes_it_equal_there() {
    let mut target = document("a\nx\nc\n");
    let source = document("a\ny\nz\nc\n");
    assert!(take_into(&mut target, &source, &hunk(1..2, 1..3)));
    assert_eq!(target.contents(), "a\ny\nz\nc\n");
    assert!(target.is_dirty());
}

#[test]
fn a_block_taken_into_a_document_is_one_undo_step() {
    let mut target = document("a\nx\nc\n");
    let source = document("a\ny\nz\nc\n");
    take_into(&mut target, &source, &hunk(1..2, 1..3));
    assert!(target.apply(Command::Undo));
    assert_eq!(target.contents(), "a\nx\nc\n");
    assert!(!target.is_dirty());
}

#[test]
fn a_block_taken_into_a_crlf_document_keeps_its_line_endings() {
    let mut target = document("a\r\nx\r\nc\r\n");
    let source = document("a\ny\nz\nc\n");
    take_into(&mut target, &source, &hunk(1..2, 1..3));
    assert_eq!(target.contents(), "a\r\ny\r\nz\r\nc\r\n");
}

#[test]
fn a_removed_block_takes_its_line_ending_along() {
    let mut target = document("a\nb\nc");
    let source = document("a\nc");
    take_into(&mut target, &source, &hunk(1..2, 1..1));
    assert_eq!(target.contents(), "a\nc");
}

#[test]
fn the_cursor_waits_at_the_start_of_a_taken_block() {
    let mut target = document("a\nx\nc\n");
    let source = document("a\ny\nz\nc\n");
    take_into(&mut target, &source, &hunk(1..2, 1..3));
    assert_eq!(target.cursor_line_col(), (1, 0));
}

#[test]
fn a_block_edit_outside_the_document_changes_nothing() {
    let mut target = document("a\nb");
    let edit = BlockEdit {
        start: LineBoundary::Start(5),
        end: LineBoundary::End(7),
        text: "x".to_string(),
    };
    assert!(!target.apply_block_edit(&edit));
    assert_eq!(target.contents(), "a\nb");
}

// ---------------------------------------------------------------------------
// Measurements (ignored by default, see the module comment)

/// Median of the durations in milliseconds.
fn median_ms(mut durations: Vec<Duration>) -> f64 {
    durations.sort();
    durations[durations.len() / 2].as_secs_f64() * 1000.0
}

fn log_text(size: u64) -> String {
    let dir = tempfile::tempdir().expect("temporary directory");
    let path = dir.path().join("log.log");
    strax_testdata::write_log(&path, size).expect("write the log");
    std::fs::read_to_string(&path).expect("read the log")
}

/// Code-like text from a few dozen line templates: most lines occur many
/// times, so the search cannot skip lines that occur on one side only.
fn repetitive_text(size: usize) -> String {
    const TEMPLATES: &[&str] = &[
        "}",
        "",
        "    }",
        "        return None;",
        "    let mut result = Vec::new();",
        "    for item in items {",
        "        result.push(item);",
        "    Ok(result)",
        "fn handle(event: Event) -> Result<(), Error> {",
        "    match event {",
        "        Event::Key(key) => self.key(key),",
        "        _ => {}",
        "// Keeps the view in sync with the document.",
        "#[derive(Debug, Clone)]",
        "pub struct Frame {",
        "    width: u32,",
        "    height: u32,",
        "impl Frame {",
        "    pub fn new() -> Self {",
        "        Self::default()",
        "use std::collections::HashMap;",
        "    if count > limit {",
        "        break;",
        "    log::debug!(\"tick\");",
    ];
    let mut rng = Rng::new(11);
    let mut text = String::with_capacity(size + 64);
    while text.len() < size {
        text.push_str(rng.pick(TEMPLATES));
        text.push('\n');
    }
    text
}

/// `count` changes at random places: changed, inserted, deleted, duplicated
/// and swapped lines, so both unique and repeated lines move.
fn with_changes(lines: &[&str], count: usize, seed: u64) -> Vec<String> {
    let mut rng = Rng::new(seed);
    let mut changed: Vec<String> = lines.iter().map(|line| line.to_string()).collect();
    let mut positions: Vec<usize> = (0..count)
        .map(|_| 1 + rng.below(changed.len() - 3))
        .collect();
    positions.sort_unstable();
    positions.dedup();
    for &position in positions.iter().rev() {
        match rng.below(5) {
            0 => changed[position].push_str(" retry=1"),
            1 => changed.insert(position, format!("inserted line {}", rng.next())),
            2 => {
                changed.remove(position);
            }
            3 => {
                let copy = changed[position - 1].clone();
                changed.insert(position, copy);
            }
            _ => changed.swap(position, position + 1),
        }
    }
    changed
}

fn measure_diff(name: &str, text_a: &str, changes: usize, runs: usize, goal: Duration) {
    let a: Vec<&str> = text_a.split('\n').collect();
    let b_owned = with_changes(&a, changes, 13);
    let b: Vec<&str> = b_owned.iter().map(String::as_str).collect();
    let cancel = AtomicBool::new(false);

    let mut durations = Vec::new();
    let mut result = None;
    for _ in 0..runs {
        let start = Instant::now();
        let diff = diff_lines(&a, &b, &DiffOptions::default(), &cancel).expect("not cancelled");
        durations.push(start.elapsed());
        result = Some(diff);
    }
    let result = result.expect("at least one run");
    assert!(result.exact);
    assert_eq!(rebuild(&a, &b, &result.hunks), b);

    let pairs: Vec<(&str, &str)> = result
        .hunks
        .iter()
        .flat_map(|hunk| {
            a[hunk.a.clone()]
                .iter()
                .zip(&b[hunk.b.clone()])
                .map(|(x, y)| (*x, *y))
        })
        .collect();
    let start = Instant::now();
    for (x, y) in &pairs {
        std::hint::black_box(diff_inline(x, y, &DiffOptions::default()));
    }
    let inline = start.elapsed();

    let min = durations.iter().min().expect("runs").as_secs_f64() * 1000.0;
    let max = durations.iter().max().expect("runs").as_secs_f64() * 1000.0;
    let median = median_ms(durations);
    println!(
        "{name}: {} vs {} bytes, {} vs {} lines, {changes} changes requested, {} hunks, \
         {} changed lines; diff_lines over {runs} runs: median {median:.2} ms, \
         min {min:.2} ms, max {max:.2} ms; diff_inline for {} line pairs: {:.2} ms",
        text_a.len(),
        b.iter().map(|line| line.len() + 1).sum::<usize>() - 1,
        a.len(),
        b.len(),
        result.hunks.len(),
        edit_count(&result.hunks),
        pairs.len(),
        inline.as_secs_f64() * 1000.0,
    );
    if cfg!(debug_assertions) {
        println!("debug build: goal not checked, run with --release");
    } else {
        assert!(
            median < goal.as_secs_f64() * 1000.0,
            "{name}: median {median:.2} ms misses the goal {goal:?}"
        );
    }
}

#[test]
#[ignore = "measurement, run with --release --ignored --nocapture"]
fn measure_two_10_mb_logs_with_1000_changes() {
    let text = log_text(10 * 1024 * 1024);
    measure_diff("10 MB log", &text, 1000, 9, Duration::from_secs(1));
}

#[test]
#[ignore = "measurement, run with --release --ignored --nocapture"]
fn measure_two_10_mb_repetitive_files_with_1000_changes() {
    let text = repetitive_text(10 * 1024 * 1024);
    measure_diff("10 MB repetitive", &text, 1000, 9, Duration::from_secs(1));
}

#[test]
#[ignore = "measurement, run with --release --ignored --nocapture"]
fn measure_two_100_kb_logs_with_50_changes() {
    let text = log_text(100 * 1024);
    measure_diff("100 KB log", &text, 50, 21, Duration::from_millis(50));
}

#[test]
#[ignore = "measurement, run with --release --ignored --nocapture"]
fn measure_two_100_kb_repetitive_files_with_50_changes() {
    let text = repetitive_text(100 * 1024);
    measure_diff(
        "100 KB repetitive",
        &text,
        50,
        21,
        Duration::from_millis(50),
    );
}

#[test]
#[ignore = "measurement, run with --release --ignored --nocapture"]
fn measure_deadline_overrun_on_an_unrelated_pair() {
    // Two unrelated 10 MB texts from three line values: the minimal diff
    // would take far too long, so the deadline must end the search.
    let (a, b) = hard_pair(5_000_000);
    let limit = Duration::from_millis(200);
    let mut overruns = Vec::new();
    for _ in 0..5 {
        let start = Instant::now();
        let options = DiffOptions {
            deadline: Some(start + limit),
            ..DiffOptions::default()
        };
        let result = diff_with(&a, &b, &options);
        overruns.push(start.elapsed().saturating_sub(limit));
        assert!(!result.exact);
        assert_eq!(rebuild(&a, &b, &result.hunks), b);
    }
    println!(
        "deadline {limit:?} on 2 × {} lines: median overrun {:.2} ms",
        a.len(),
        median_ms(overruns)
    );
}
