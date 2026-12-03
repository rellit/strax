//! CPU work per frame in large files, and what the visible lines are
//! decorated with. Presenting the frame is not included; the frame
//! benchmark of the application measures that.

use std::path::Path;
use std::time::{Duration, Instant};

use iced::{Font, Point, Rectangle, Size};
use strax_core::{Document, Invisibles, LineEnding, Loaded};

use super::State;
use super::shaping::LineSource;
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
        cache.shape_visible(source, &theme, visible, window.clone());
        by_line.push(start.elapsed());
    }
    let mut jumps = Vec::new();
    for step in 0..200usize {
        let line = step.wrapping_mul(7919) % len;
        let visible = geometry.visible_lines(line as f64 * line_height, len);
        let start = Instant::now();
        cache.shape_visible(source, &theme, visible, window.clone());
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

/// The line ending the editor names after the first line of `text`.
fn drawn_ending(text: &str, invisibles: Invisibles, line_endings: bool) -> Option<LineEnding> {
    let Loaded::Text(document) = Document::from_bytes(text.as_bytes()) else {
        panic!("binary");
    };
    let theme = EditorTheme::dark(Font::MONOSPACE);
    let bounds = Rectangle::new(Point::ORIGIN, Size::new(1200.0, 800.0));
    let state = State::default();
    let geometry = state.geometry(bounds, &theme, &document, 0.0);
    let source = LineSource {
        document: &document,
        highlights: None,
        invisibles,
        line_endings,
        selections: &[],
        find: None,
    };
    let mut cache = state.cache.borrow_mut();
    cache.shape_visible(
        source,
        &theme,
        geometry.visible_lines(0.0, document.len_lines()),
        geometry.cell_window(0.0),
    );
    cache.lines.get(&0).and_then(|line| line.display.ending)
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
