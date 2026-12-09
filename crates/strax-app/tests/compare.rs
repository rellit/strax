//! The comparison view without a window (GOAL.md, M13): rows with
//! placeholders on both sides, kinds of lines, jumping between differences,
//! the overview bar, the background thread and the notices about line
//! endings and character sets.

use std::ops::Range;
use std::sync::mpsc;
use std::time::Duration;

use ropey::Rope;
use strax_app::compare::{
    Alignment, CompareOptions, DiffRequest, DiffWorker, Gaps, HunkKind, InlineMarks, LineKind, Row,
    Side, TextVersion, notice,
};
use strax_core::{Document, Hunk, LineDiff, Loaded, Whitespace, split_lines};

fn hunk(a: Range<usize>, b: Range<usize>) -> Hunk {
    Hunk { a, b }
}

fn alignment(hunks: Vec<Hunk>, lens: [usize; 2]) -> Alignment {
    Alignment::new(LineDiff { hunks, exact: true }, lens)
}

fn document(text: &str) -> Document {
    match Document::from_bytes(text.as_bytes()) {
        Loaded::Text(document) => document,
        Loaded::Binary { .. } => panic!("text loaded as binary"),
    }
}

/// What a side shows row by row: `Some(line)` or `None` for a placeholder.
fn rows_of(alignment: &Alignment, side: Side) -> Vec<Option<usize>> {
    (0..alignment.rows())
        .map(|row| match alignment.gaps(side).at_row(row) {
            Row::Line(line) => Some(line),
            Row::Placeholder { .. } => None,
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Rows and placeholders

#[test]
fn without_gaps_every_line_is_its_own_row() {
    let gaps = Gaps::default();
    assert_eq!(gaps.row_of(7), 7);
    assert_eq!(gaps.at_row(7), Row::Line(7));
    assert_eq!(gaps.rows(10), 10);
}

#[test]
fn a_line_after_a_gap_moves_down_by_its_placeholders() {
    let gaps = Gaps::new([(3, 2)]);
    assert_eq!(gaps.row_of(2), 2);
    assert_eq!(gaps.row_of(3), 5);
    assert_eq!(gaps.row_of(4), 6);
    assert_eq!(gaps.rows(6), 8);
}

#[test]
fn placeholder_rows_name_the_line_they_stand_before() {
    let gaps = Gaps::new([(3, 2), (5, 1)]);
    let rows: Vec<Row> = (0..9).map(|row| gaps.at_row(row)).collect();
    assert_eq!(
        rows,
        [
            Row::Line(0),
            Row::Line(1),
            Row::Line(2),
            Row::Placeholder { before: 3 },
            Row::Placeholder { before: 3 },
            Row::Line(3),
            Row::Line(4),
            Row::Placeholder { before: 5 },
            Row::Line(5),
        ]
    );
}

#[test]
fn placeholders_after_the_last_line_add_rows_at_the_end() {
    let gaps = Gaps::new([(2, 3)]);
    assert_eq!(gaps.rows(2), 5);
    assert_eq!(gaps.at_row(4), Row::Placeholder { before: 2 });
}

#[test]
fn the_placeholder_rows_of_a_range_are_listed_in_order() {
    let gaps = Gaps::new([(3, 2), (5, 1), (9, 4)]);
    // Placeholder rows: 3..5, 7..8 and 12..16.
    let found: Vec<Range<usize>> = gaps.placeholders(4..14).collect();
    assert_eq!(found, [4..5, 7..8, 12..14]);
}

// ---------------------------------------------------------------------------
// Aligning both sides

#[test]
fn an_insertion_gives_the_left_side_placeholders() {
    // a b | a x y b
    let alignment = alignment(vec![hunk(1..1, 1..3)], [2, 4]);
    assert_eq!(
        rows_of(&alignment, Side::Left),
        [Some(0), None, None, Some(1)]
    );
    assert_eq!(
        rows_of(&alignment, Side::Right),
        [Some(0), Some(1), Some(2), Some(3)]
    );
    assert_eq!(alignment.kind(Side::Right, 1), LineKind::Added);
    assert_eq!(alignment.kind(Side::Left, 1), LineKind::Equal);
}

#[test]
fn a_deletion_gives_the_right_side_placeholders() {
    let alignment = alignment(vec![hunk(1..3, 1..1)], [4, 2]);
    assert_eq!(
        rows_of(&alignment, Side::Right),
        [Some(0), None, None, Some(1)]
    );
    assert_eq!(alignment.kind(Side::Left, 1), LineKind::Removed);
    assert_eq!(alignment.kind(Side::Left, 2), LineKind::Removed);
}

#[test]
fn a_changed_block_pairs_its_lines_and_pads_the_shorter_side() {
    // a x c | a y z w c
    let alignment = alignment(vec![hunk(1..2, 1..4)], [3, 5]);
    assert_eq!(
        rows_of(&alignment, Side::Left),
        [Some(0), Some(1), None, None, Some(2)]
    );
    assert_eq!(alignment.kind(Side::Left, 1), LineKind::Changed);
    assert_eq!(alignment.kind(Side::Right, 1), LineKind::Changed);
    assert_eq!(alignment.kind(Side::Right, 2), LineKind::Added);
    assert_eq!(alignment.partner(Side::Left, 1), Some(1));
    assert_eq!(alignment.partner(Side::Right, 1), Some(1));
    assert_eq!(alignment.partner(Side::Right, 2), None);
}

#[test]
fn both_sides_always_have_the_same_rows_and_show_every_line_once() {
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    let mut next = |below: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % below as u64) as usize
    };
    for _ in 0..500 {
        let mut hunks = Vec::new();
        // Equal stretches have the same length on both sides.
        let start = next(3);
        let (mut a, mut b) = (start, start);
        for _ in 0..next(6) {
            let (a_len, b_len) = (next(4), next(4));
            if a_len + b_len == 0 {
                continue;
            }
            hunks.push(hunk(a..a + a_len, b..b + b_len));
            let equal = 1 + next(3);
            a += a_len + equal;
            b += b_len + equal;
        }
        let tail = next(3);
        let lens = [a + tail, b + tail];
        let alignment = alignment(hunks.clone(), lens);
        let rows = alignment.rows();
        for side in [Side::Left, Side::Right] {
            assert_eq!(alignment.gaps(side).rows(lens[side.index()]), rows);
            let lines: Vec<usize> = rows_of(&alignment, side).into_iter().flatten().collect();
            assert_eq!(
                lines,
                (0..lens[side.index()]).collect::<Vec<_>>(),
                "{hunks:?}"
            );
            for line in 0..lens[side.index()] {
                assert_eq!(
                    alignment.gaps(side).at_row(alignment.row_of(side, line)),
                    Row::Line(line)
                );
            }
        }
    }
}

#[test]
fn a_hunk_spans_the_same_rows_on_both_sides() {
    let alignment = alignment(vec![hunk(1..2, 1..4), hunk(5..7, 7..7)], [8, 8]);
    assert_eq!(alignment.hunk_rows(0), 1..4);
    // Line 5 on the left stands at row 7, after the two placeholders.
    assert_eq!(alignment.hunk_rows(1), 7..9);
    assert_eq!(alignment.rows(), 10);
}

#[test]
fn lines_find_the_hunk_they_belong_to() {
    let alignment = alignment(vec![hunk(1..2, 1..4), hunk(5..7, 7..7)], [8, 8]);
    assert_eq!(alignment.hunk_at(Side::Left, 1), Some(0));
    assert_eq!(alignment.hunk_at(Side::Right, 3), Some(0));
    assert_eq!(alignment.hunk_at(Side::Left, 2), None);
    assert_eq!(alignment.hunk_at(Side::Left, 6), Some(1));
    assert_eq!(alignment.hunk_at(Side::Right, 7), None);
}

#[test]
fn a_line_after_placeholders_takes_the_hunk_across() {
    // a b | a x y b: the left side has two placeholders before line 1.
    let alignment = alignment(vec![hunk(1..1, 1..3)], [2, 4]);
    assert_eq!(alignment.hunk_near(Side::Left, 1), Some(0));
    assert_eq!(alignment.hunk_near(Side::Left, 0), None);
    assert_eq!(alignment.hunk_near(Side::Right, 2), Some(0));
    assert_eq!(alignment.hunk_near(Side::Right, 3), None);
}

#[test]
fn the_hunks_in_rows_include_one_reaching_in_from_above() {
    // Hunk rows: 1..4 and 7..9.
    let alignment = alignment(vec![hunk(1..2, 1..4), hunk(5..7, 7..7)], [8, 8]);
    assert_eq!(alignment.hunks_in(0..1), 0..0);
    assert_eq!(alignment.hunks_in(2..5), 0..1);
    assert_eq!(alignment.hunks_in(4..7), 1..1);
    assert_eq!(alignment.hunks_in(3..8), 0..2);
    assert_eq!(alignment.hunks_in(9..20), 2..2);
}

// ---------------------------------------------------------------------------
// F7 and Shift+F7, the overview bar

#[test]
fn the_next_difference_starts_below_the_row() {
    let alignment = alignment(vec![hunk(2..3, 2..3), hunk(6..7, 6..7)], [10, 10]);
    assert_eq!(alignment.next_hunk(0), Some(0));
    assert_eq!(alignment.next_hunk(2), Some(1));
    assert_eq!(alignment.next_hunk(6), None);
}

#[test]
fn the_previous_difference_starts_above_the_row() {
    let alignment = alignment(vec![hunk(2..3, 2..3), hunk(6..7, 6..7)], [10, 10]);
    assert_eq!(alignment.previous_hunk(9), Some(1));
    assert_eq!(alignment.previous_hunk(6), Some(0));
    assert_eq!(alignment.previous_hunk(2), None);
}

#[test]
fn the_overview_names_every_hunk_with_its_rows_and_kind() {
    let alignment = alignment(
        vec![hunk(1..1, 1..2), hunk(3..4, 4..4), hunk(6..7, 6..8)],
        [8, 9],
    );
    let overview: Vec<(Range<usize>, HunkKind)> = alignment.overview().collect();
    assert_eq!(
        overview,
        [
            (1..2, HunkKind::Inserted),
            (4..5, HunkKind::Deleted),
            (7..9, HunkKind::Changed),
        ]
    );
}

// ---------------------------------------------------------------------------
// Lines of a text, marks inside changed lines

#[test]
fn split_lines_counts_lines_like_the_rope() {
    for text in ["", "a", "a\n", "a\r\nb", "a\rb\r", "\n\n", "a\r\n\r\nb\n"] {
        let lines = split_lines(text);
        assert_eq!(lines.len(), Rope::from_str(text).len_lines(), "{text:?}");
        assert!(
            lines.iter().all(|line| !line.contains(['\r', '\n'])),
            "{text:?}"
        );
    }
    assert_eq!(split_lines("a\r\nb\rc\nd"), ["a", "b", "c", "d"]);
}

#[test]
fn inline_marks_are_char_columns_on_each_side() {
    let left = document("Größe 4711\n");
    let right = document("Größe 4712\n");
    let alignment = alignment(vec![hunk(0..1, 0..1)], [2, 2]);
    let marks = InlineMarks::default();
    let options = CompareOptions::default();
    let documents = [&left, &right];
    assert_eq!(
        marks.line(&alignment, Side::Left, 0, documents, &options),
        vec![9..10]
    );
    assert_eq!(
        marks.line(&alignment, Side::Right, 0, documents, &options),
        vec![9..10]
    );
}

#[test]
fn a_side_that_shows_another_document_gets_new_inline_marks() {
    // A file loaded again is a new document at the same text revision.
    let left = document("value 1\n");
    let (before, after) = (document("value 2\n"), document("other 1\n"));
    let alignment = alignment(vec![hunk(0..1, 0..1)], [2, 2]);
    let marks = InlineMarks::default();
    let options = CompareOptions::default();
    assert_eq!(
        marks.line(&alignment, Side::Right, 0, [&left, &before], &options),
        vec![6..7]
    );
    assert_eq!(
        marks.line(&alignment, Side::Right, 0, [&left, &after], &options),
        vec![0..5]
    );
}

#[test]
fn lines_without_a_partner_have_no_inline_marks() {
    let left = document("a\n");
    let right = document("a\nb\n");
    let alignment = alignment(vec![hunk(1..1, 1..2)], [2, 3]);
    let marks = InlineMarks::default();
    let documents = [&left, &right];
    let options = CompareOptions::default();
    assert!(
        marks
            .line(&alignment, Side::Right, 1, documents, &options)
            .is_empty()
    );
}

// ---------------------------------------------------------------------------
// Notices

#[test]
fn equal_line_endings_and_character_sets_need_no_notice() {
    assert_eq!(notice([&document("a\n"), &document("b\n")]), None);
}

#[test]
fn different_line_endings_are_named_for_both_sides() {
    let text = notice([&document("a\r\nb\r\n"), &document("a\nb\n")]);
    assert_eq!(text.as_deref(), Some("Line endings: left CRLF, right LF"));
}

#[test]
fn different_character_sets_are_named_for_both_sides() {
    let utf8 = document("Größe\n");
    let latin = match Document::from_bytes(b"Gr\xf6\xdfe und so weiter, mehr Text\n") {
        Loaded::Text(document) => document,
        Loaded::Binary { .. } => panic!("text loaded as binary"),
    };
    let text = notice([&utf8, &latin]).expect("a notice");
    assert!(
        text.starts_with("Character sets: left UTF-8, right "),
        "{text}"
    );
}

// ---------------------------------------------------------------------------
// The background thread

fn request(generation: u64, left: &str, right: &str) -> DiffRequest {
    DiffRequest {
        generation,
        texts: [Rope::from_str(left), Rope::from_str(right)],
        versions: [TextVersion {
            document: 1,
            revision: generation,
        }; 2],
        options: CompareOptions::default(),
        debounce: false,
    }
}

#[test]
fn the_thread_compares_and_reports_the_alignment() {
    let (sender, receiver) = mpsc::channel();
    let worker = DiffWorker::start(move |report| sender.send(report).is_ok()).expect("thread");
    worker.request(request(1, "a\nb\nc\n", "a\nx\nc\n"));
    let report = receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("a report");
    assert_eq!(report.alignment.generation, 1);
    assert_eq!(report.alignment.hunks, [hunk(1..2, 1..2)]);
    assert!(report.alignment.exact);
}

#[test]
fn the_same_text_with_crlf_and_lf_has_no_differences() {
    let (sender, receiver) = mpsc::channel();
    let worker = DiffWorker::start(move |report| sender.send(report).is_ok()).expect("thread");
    worker.request(request(1, "a\r\nb\r\n", "a\nb\n"));
    let report = receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("a report");
    assert!(report.alignment.hunks.is_empty());
}

#[test]
fn ignoring_whitespace_and_case_reaches_the_thread() {
    let (sender, receiver) = mpsc::channel();
    let worker = DiffWorker::start(move |report| sender.send(report).is_ok()).expect("thread");
    let mut ignoring = request(1, "Hello  World\n", "hello world \n");
    ignoring.options = CompareOptions {
        whitespace: Whitespace::IgnoreAll,
        ignore_case: true,
    };
    worker.request(ignoring);
    let report = receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("a report");
    assert!(report.alignment.hunks.is_empty());
}

#[test]
fn a_newer_request_wins_over_an_older_one() {
    let (sender, receiver) = mpsc::channel();
    let worker = DiffWorker::start(move |report| sender.send(report).is_ok()).expect("thread");
    for generation in 1..=20 {
        worker.request(request(generation, "a\n", &format!("a\n{generation}\n")));
    }
    let mut last = 0;
    while let Ok(report) = receiver.recv_timeout(Duration::from_millis(500)) {
        assert!(report.alignment.generation > last, "reports come in order");
        last = report.alignment.generation;
    }
    assert_eq!(last, 20);
}
