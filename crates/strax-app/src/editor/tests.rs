//! CPU work per frame in large files, and what the visible lines are
//! decorated with. Presenting the frame is not included; the frame
//! benchmark of the application measures that.

use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};

use iced::{Font, Point, Rectangle, Size};
use strax_core::{Document, Invisibles, LineEnding, Loaded};

use super::draw::bracket_pair;
use super::geometry::Geometry;
use super::line_layout::{LineLayout, Rows, WrapCache};
use super::shaping::LineSource;
use super::{State, ViewState};
use crate::theme::EditorTheme;

fn percentile(times: &mut [Duration], p: f64) -> Duration {
    times.sort();
    times[((times.len() - 1) as f64 * p).round() as usize]
}

fn log_100_mb() -> Document {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/generated/log-100mb.log");
    let Ok(Loaded::Text(document)) = Document::open(&path) else {
        panic!("{} missing: run cargo xtask gen-testdata", path.display());
    };
    document
}

/// Fetching, decorating and shaping the visible lines while scrolling line
/// by line (one new line per frame) and jumping (every line new). Returns
/// the 95th percentiles.
fn scroll(document: &Document, invisibles: Invisibles) -> (Duration, Duration) {
    let theme = EditorTheme::dark(Font::MONOSPACE);
    let bounds = Rectangle::new(Point::ORIGIN, Size::new(1200.0, 800.0));
    let state = State::default();
    let geometry = state.geometry(bounds, &theme, document, 0.0);
    let window = geometry.cell_window(0.0);
    let len = document.len_lines();
    let line_height = f64::from(theme.line_height);
    let source = LineSource {
        document,
        highlights: None,
        invisibles,
        line_endings: false,
        selections: &[],
        find: None,
    };
    let mut cache = state.cache.borrow_mut();
    let mut by_line = Vec::new();
    for step in 0..2000 {
        let visible = geometry.visible_lines(step as f64 * line_height, len);
        let start = Instant::now();
        cache.shape_visible(source, &theme, visible, |_| Some(window.clone()));
        by_line.push(start.elapsed());
    }
    let mut jumps = Vec::new();
    for step in 0..200usize {
        let line = step.wrapping_mul(7919) % len;
        let visible = geometry.visible_lines(line as f64 * line_height, len);
        let start = Instant::now();
        cache.shape_visible(source, &theme, visible, |_| Some(window.clone()));
        jumps.push(start.elapsed());
    }
    let (line_median, line_p95) = (
        percentile(&mut by_line, 0.5),
        percentile(&mut by_line, 0.95),
    );
    let (jump_median, jump_p95) = (percentile(&mut jumps, 0.5), percentile(&mut jumps, 0.95));
    println!(
        "{len} lines, invisibles {invisibles:?}; scrolling by one line: median {line_median:?}, \
         p95 {line_p95:?}; jumping: median {jump_median:?}, p95 {jump_p95:?}"
    );
    (line_p95, jump_p95)
}

#[test]
#[ignore = "needs `cargo xtask gen-testdata`; run with --release -- --ignored --nocapture"]
fn scrolling_the_100_mb_log_prepares_frames_quickly() {
    let (line_p95, jump_p95) = scroll(&log_100_mb(), Invisibles::None);
    assert!(
        line_p95 < Duration::from_millis(4),
        "by line p95 {line_p95:?}"
    );
    assert!(
        jump_p95 < Duration::from_millis(16),
        "jumps p95 {jump_p95:?}"
    );
}

#[test]
#[ignore = "needs `cargo xtask gen-testdata`; run with --release -- --ignored --nocapture"]
fn scrolling_the_100_mb_log_with_all_invisibles_prepares_frames_quickly() {
    let (line_p95, jump_p95) = scroll(&log_100_mb(), Invisibles::All);
    assert!(
        line_p95 < Duration::from_millis(4),
        "by line p95 {line_p95:?}"
    );
    assert!(
        jump_p95 < Duration::from_millis(16),
        "jumps p95 {jump_p95:?}"
    );
}

fn text_document(text: &str) -> Document {
    let Loaded::Text(document) = Document::from_bytes(text.as_bytes()) else {
        panic!("binary");
    };
    document
}

/// Shapes the visible lines of `document` in the editor with `state`, as
/// a frame does.
fn shape_frame(state: &State, document: &Document, invisibles: Invisibles, line_endings: bool) {
    let theme = EditorTheme::dark(Font::MONOSPACE);
    let bounds = Rectangle::new(Point::ORIGIN, Size::new(1200.0, 800.0));
    let geometry = state.geometry(bounds, &theme, document, 0.0);
    let source = LineSource {
        document,
        highlights: None,
        invisibles,
        line_endings,
        selections: &[],
        find: None,
    };
    state.cache.borrow_mut().shape_visible(
        source,
        &theme,
        geometry.visible_lines(0.0, document.len_lines()),
        |_| Some(geometry.cell_window(0.0)),
    );
}

/// The line ending the editor names after the first line of `text`.
fn drawn_ending(text: &str, invisibles: Invisibles, line_endings: bool) -> Option<LineEnding> {
    let state = State::default();
    shape_frame(&state, &text_document(text), invisibles, line_endings);
    let cache = state.cache.borrow();
    cache.lines.get(&0).and_then(|line| line.display.ending)
}

#[test]
fn a_tab_switch_shows_the_lines_of_the_other_document() {
    // Both documents are unchanged since loading, so their text revisions
    // are equal; the editor keeps its state when the tab changes.
    let (first, second) = (text_document("alpha\n"), text_document("omega\n"));
    assert_eq!(first.text_revision(), second.text_revision());
    let state = State::default();
    shape_frame(&state, &first, Invisibles::None, false);
    shape_frame(&state, &second, Invisibles::None, false);
    let cache = state.cache.borrow();
    assert_eq!(cache.lines[&0].display.text, "omega");
}

#[test]
fn a_tab_switch_forgets_the_bracket_pair_of_the_other_document() {
    let (first, second) = (text_document("(a)"), text_document("abc"));
    assert_eq!(first.revision(), second.revision());
    let state = State::default();
    let mut cache = state.cache.borrow_mut();
    assert!(bracket_pair(&mut cache, &first, 0).is_some());
    assert_eq!(bracket_pair(&mut cache, &second, 0), None);
}

#[test]
fn line_endings_are_named_when_switched_on_without_invisibles() {
    assert_eq!(
        drawn_ending("one\r\ntwo\r\n", Invisibles::None, true),
        Some(LineEnding::CrLf)
    );
    assert_eq!(
        drawn_ending("one\r\ntwo\r\n", Invisibles::None, false),
        None
    );
}

#[test]
fn line_endings_are_named_when_invisibles_show_them_too() {
    assert_eq!(
        drawn_ending("one\ntwo\n", Invisibles::All, true),
        Some(LineEnding::Lf)
    );
}

/// The geometry of a 1200 × 800 editor with wrapped lines for `view`.
fn wrapped_geometry(state: &State, view: &ViewState, document: &Document) -> Geometry {
    let theme = EditorTheme::dark(Font::MONOSPACE);
    let bounds = Rectangle::new(Point::ORIGIN, Size::new(1200.0, 800.0));
    let geometry = state.geometry(bounds, &theme, document, 0.0);
    let width = Some(geometry.wrap_width());
    let mut wraps = state.wraps.borrow_mut();
    let mut rows = Rows::new(document, &mut wraps, width, &[]);
    let layout = LineLayout::new(view, &geometry, &mut rows, Rc::from([]));
    geometry.with_layout(Some(layout))
}

/// A first line of three rows at any width up to 1000 cells, then short
/// lines.
fn three_rows_then_short_lines(width: usize) -> Document {
    let row = "x".repeat(width.min(1000) - 1);
    let first = [row.as_str(); 3].join(" ");
    text_document(&format!("{first}\nb\nc\nd\n"))
}

#[test]
fn the_rows_of_a_wrapped_line_lie_below_each_other() {
    let state = State::default();
    let view = ViewState::default();
    let empty = text_document("");
    let width = wrapped_geometry(&state, &view, &empty).wrap_width();
    let document = three_rows_then_short_lines(width);
    let geometry = wrapped_geometry(&state, &view, &document);
    let wrap = geometry.layout.as_ref().expect("wraps");
    assert_eq!(wrap.lines[0].rows(), 3);
    let line_height = geometry.line_height;
    assert_eq!(wrap.lines[1].top, wrap.lines[0].top + 3.0 * line_height);
    assert_eq!(geometry.line_top(1, 0.0), wrap.lines[1].top);
}

#[test]
fn scrolling_by_rows_goes_through_a_wrapped_line_before_the_next() {
    let state = State::default();
    let view = ViewState::default();
    let empty = text_document("");
    let width = wrapped_geometry(&state, &view, &empty).wrap_width();
    let document = three_rows_then_short_lines(width);
    let mut wraps = WrapCache::default();
    let mut rows = Rows::new(&document, &mut wraps, Some(width), &[]);
    view.scroll_rows(2.0, &mut rows);
    let (line, row) = view.laid_out_top(&mut rows);
    assert_eq!((line, row.round()), (0, 2.0));
    view.scroll_rows(1.0, &mut rows);
    let (line, row) = view.laid_out_top(&mut rows);
    assert_eq!((line, row.round()), (1, 0.0));
}

#[test]
fn scrolling_by_rows_stops_with_the_last_line_at_the_top() {
    let state = State::default();
    let view = ViewState::default();
    let empty = text_document("");
    let width = wrapped_geometry(&state, &view, &empty).wrap_width();
    let document = three_rows_then_short_lines(width);
    let mut wraps = WrapCache::default();
    let mut rows = Rows::new(&document, &mut wraps, Some(width), &[]);
    view.scroll_rows(100.0, &mut rows);
    let last = document.len_lines() - 1;
    assert_eq!(view.laid_out_top(&mut rows), (last, 0.0));
    view.scroll_rows(-100.0, &mut rows);
    assert_eq!(view.laid_out_top(&mut rows), (0, 0.0));
}
