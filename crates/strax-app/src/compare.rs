//! The comparison view without the window (docs/KONZEPT-LANG.md, "Zwei
//! Dateien vergleichen"): how the lines of both sides line up in rows with
//! placeholders, what kind each line is, the word and character marks of
//! changed lines, the notice about line endings and character sets, and the
//! thread that compares in the background.
//!
//! Both sides are shown in rows. A row holds one line of a side or, where
//! the other side has more lines, a placeholder, so equal lines always stand
//! on the same row on both sides.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use ropey::Rope;
use strax_core::{
    Cancelled, DiffOptions, Document, Hunk, LineDiff, Whitespace, diff_inline, diff_lines,
};

/// How long the thread waits after a change while typing before it
/// compares, so a burst of keys costs one comparison.
pub const DEBOUNCE: Duration = Duration::from_millis(50);

/// After this long the line comparison stops looking for the smallest
/// result and reports the rest coarsely (docs/KONZEPT-LANG.md: "hat ein
/// Zeitlimit, nach dem eine gröbere Darstellung kommt").
pub const TIME_LIMIT: Duration = Duration::from_millis(500);

/// Word and character marks are cached for this many line pairs; beyond it
/// the cache starts over (scrolling through a large comparison).
const INLINE_CACHE_PAIRS: usize = 4096;

/// One of the two sides of a comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    /// Left, then right.
    pub const BOTH: [Side; 2] = [Side::Left, Side::Right];

    /// 0 for the left side, 1 for the right one, for arrays of both sides.
    pub fn index(self) -> usize {
        match self {
            Self::Left => 0,
            Self::Right => 1,
        }
    }

    /// The side across.
    pub fn other(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

/// What a row of one side shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Row {
    /// A line of the side's text.
    Line(usize),
    /// An empty row that keeps the side level with the other one; it stands
    /// before line `before` (the line count at the end of the text).
    Placeholder { before: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Gap {
    /// The placeholders stand before this line.
    line: usize,
    count: usize,
    /// Placeholders of the gaps before this one.
    earlier: usize,
}

impl Gap {
    fn first_row(&self) -> usize {
        self.line + self.earlier
    }
}

/// The text of a side as it is now. Text revisions count per document, so
/// a side that shows another document (a file loaded again) at the same
/// revision is told apart by the identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TextVersion {
    /// [`Document::identity`].
    pub document: u64,
    /// [`Document::text_revision`].
    pub revision: u64,
}

impl TextVersion {
    /// The version of `document`'s text.
    pub fn of(document: &Document) -> Self {
        Self {
            document: document.identity(),
            revision: document.text_revision(),
        }
    }
}

/// The placeholder rows of one side: which lines move down by how many
/// rows. Cloning is cheap (the gaps are shared).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Gaps {
    gaps: Arc<[Gap]>,
    total: usize,
}

impl Gaps {
    /// Gaps of `count` placeholder rows before line `line`, given in
    /// ascending line order; gaps at the same line add up.
    pub fn new(gaps: impl IntoIterator<Item = (usize, usize)>) -> Self {
        let mut list: Vec<Gap> = Vec::new();
        let mut total = 0;
        for (line, count) in gaps {
            if count == 0 {
                continue;
            }
            match list.last_mut() {
                Some(last) if last.line == line => last.count += count,
                _ => list.push(Gap {
                    line,
                    count,
                    earlier: total,
                }),
            }
            total += count;
        }
        Self {
            gaps: list.into(),
            total,
        }
    }

    /// No placeholders: every line is its own row.
    pub fn is_empty(&self) -> bool {
        self.total == 0
    }

    /// The row a line stands in.
    pub fn row_of(&self, line: usize) -> usize {
        let index = self.gaps.partition_point(|gap| gap.line <= line);
        line + self.placeholders_before(index)
    }

    /// What a row shows; rows past the last line are lines past the end.
    pub fn at_row(&self, row: usize) -> Row {
        let index = self.gaps.partition_point(|gap| gap.first_row() <= row);
        let Some(gap) = index.checked_sub(1).map(|index| self.gaps[index]) else {
            return Row::Line(row);
        };
        if row < gap.first_row() + gap.count {
            Row::Placeholder { before: gap.line }
        } else {
            Row::Line(row - gap.earlier - gap.count)
        }
    }

    /// The rows of a text with `len_lines` lines.
    pub fn rows(&self, len_lines: usize) -> usize {
        len_lines + self.total
    }

    /// The placeholder rows within `rows`, as ascending ranges.
    pub fn placeholders(&self, rows: Range<usize>) -> impl Iterator<Item = Range<usize>> + '_ {
        let first = self
            .gaps
            .partition_point(|gap| gap.first_row() + gap.count <= rows.start);
        self.gaps[first..]
            .iter()
            .map(|gap| gap.first_row()..gap.first_row() + gap.count)
            .take_while(move |found| found.start < rows.end)
            .map(move |found| found.start.max(rows.start)..found.end.min(rows.end))
            .filter(|found| !found.is_empty())
    }

    fn placeholders_before(&self, index: usize) -> usize {
        index
            .checked_sub(1)
            .map_or(0, |index| self.gaps[index].earlier + self.gaps[index].count)
    }
}

/// What a line is in the comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    /// The same on both sides.
    Equal,
    /// Paired with a different line on the other side.
    Changed,
    /// Only on the right side.
    Added,
    /// Only on the left side.
    Removed,
}

/// What a difference does, for the overview bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HunkKind {
    /// The right side has lines the left one lacks.
    Inserted,
    /// The left side has lines the right one lacks.
    Deleted,
    /// Lines differ on both sides.
    Changed,
}

/// How the lines of both sides stand in rows, from a line comparison.
/// Inside a difference the lines are paired from the top; the shorter side
/// gets placeholders at the end of it.
#[derive(Debug, Clone, Default)]
pub struct Alignment {
    /// Which request this answers ([`DiffRequest::generation`]).
    pub generation: u64,
    /// The differences, left side `a`, right side `b`.
    pub hunks: Vec<Hunk>,
    /// False if the time limit cut the search short and the differences are
    /// coarser than necessary.
    pub exact: bool,
    /// The first row of each hunk.
    starts: Vec<usize>,
    gaps: [Gaps; 2],
    rows: usize,
}

impl Alignment {
    /// The rows for `diff` of two texts with `lens` lines.
    pub fn new(diff: LineDiff, lens: [usize; 2]) -> Self {
        let mut gaps = [Vec::new(), Vec::new()];
        let mut placeholders = [0; 2];
        let mut starts = Vec::with_capacity(diff.hunks.len());
        for hunk in &diff.hunks {
            starts.push(hunk.a.start + placeholders[0]);
            let (left, right) = (hunk.a.len(), hunk.b.len());
            if left < right {
                gaps[0].push((hunk.a.end, right - left));
                placeholders[0] += right - left;
            } else if right < left {
                gaps[1].push((hunk.b.end, left - right));
                placeholders[1] += left - right;
            }
        }
        let [left, right] = gaps;
        Self {
            generation: 0,
            hunks: diff.hunks,
            exact: diff.exact,
            starts,
            gaps: [Gaps::new(left), Gaps::new(right)],
            rows: (lens[0] + placeholders[0]).max(lens[1] + placeholders[1]),
        }
    }

    /// Rows of the comparison: the same on both sides.
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// The placeholders of one side.
    pub fn gaps(&self, side: Side) -> &Gaps {
        &self.gaps[side.index()]
    }

    /// The row a line of a side stands in.
    pub fn row_of(&self, side: Side, line: usize) -> usize {
        self.gaps(side).row_of(line)
    }

    /// The hunk a line of a side belongs to.
    pub fn hunk_at(&self, side: Side, line: usize) -> Option<usize> {
        let index = self
            .hunks
            .partition_point(|hunk| hunk_lines(hunk, side).end <= line);
        let hunk = self.hunks.get(index)?;
        (hunk_lines(hunk, side).start <= line).then_some(index)
    }

    /// What a line of a side is.
    pub fn kind(&self, side: Side, line: usize) -> LineKind {
        let Some(index) = self.hunk_at(side, line) else {
            return LineKind::Equal;
        };
        let hunk = &self.hunks[index];
        if line - hunk_lines(hunk, side).start < hunk.a.len().min(hunk.b.len()) {
            LineKind::Changed
        } else {
            match side {
                Side::Left => LineKind::Removed,
                Side::Right => LineKind::Added,
            }
        }
    }

    /// The line across from a line of a side, in the same row; `None`
    /// across a placeholder.
    pub fn partner(&self, side: Side, line: usize) -> Option<usize> {
        let index = self
            .hunks
            .partition_point(|hunk| hunk_lines(hunk, side).end <= line);
        if let Some(hunk) = self.hunks.get(index)
            && hunk_lines(hunk, side).start <= line
        {
            let offset = line - hunk_lines(hunk, side).start;
            return (offset < hunk.a.len().min(hunk.b.len()))
                .then(|| hunk_lines(hunk, side.other()).start + offset);
        }
        let Some(before) = index.checked_sub(1).map(|index| &self.hunks[index]) else {
            return Some(line);
        };
        Some(line - hunk_lines(before, side).end + hunk_lines(before, side.other()).end)
    }

    /// The rows a hunk covers, the same on both sides.
    pub fn hunk_rows(&self, index: usize) -> Range<usize> {
        let hunk = &self.hunks[index];
        let start = self.starts[index];
        start..start + hunk.a.len().max(hunk.b.len())
    }

    /// The hunk a line of a side belongs to, or the hunk whose lines on this
    /// side are empty and stand right before it (the placeholders across).
    /// For taking the block at the cursor.
    pub fn hunk_near(&self, side: Side, line: usize) -> Option<usize> {
        self.hunk_at(side, line).or_else(|| {
            let index = self
                .hunks
                .partition_point(|hunk| hunk_lines(hunk, side).start < line);
            let hunk = self.hunks.get(index)?;
            (hunk_lines(hunk, side) == (line..line)).then_some(index)
        })
    }

    /// The hunks that cover at least one of `rows`, as a range of indices.
    pub fn hunks_in(&self, rows: Range<usize>) -> Range<usize> {
        let first = self.starts.partition_point(|&start| start < rows.start);
        // The hunk before may reach into the rows.
        let first = match first.checked_sub(1) {
            Some(before) if self.hunk_rows(before).end > rows.start => before,
            _ => first,
        };
        let end = self.starts.partition_point(|&start| start < rows.end);
        first..end.max(first)
    }

    /// The first hunk that starts below `row` (F7).
    pub fn next_hunk(&self, row: usize) -> Option<usize> {
        let index = self.starts.partition_point(|&start| start <= row);
        (index < self.starts.len()).then_some(index)
    }

    /// The last hunk that starts above `row` (Shift+F7).
    pub fn previous_hunk(&self, row: usize) -> Option<usize> {
        self.starts
            .partition_point(|&start| start < row)
            .checked_sub(1)
    }

    /// What a hunk does.
    pub fn hunk_kind(&self, index: usize) -> HunkKind {
        let hunk = &self.hunks[index];
        if hunk.is_insertion() {
            HunkKind::Inserted
        } else if hunk.is_deletion() {
            HunkKind::Deleted
        } else {
            HunkKind::Changed
        }
    }

    /// Every hunk with its rows and kind, for the overview bar.
    pub fn overview(&self) -> impl Iterator<Item = (Range<usize>, HunkKind)> + '_ {
        (0..self.hunks.len()).map(|index| (self.hunk_rows(index), self.hunk_kind(index)))
    }
}

/// The lines of a side of a hunk.
pub fn hunk_lines(hunk: &Hunk, side: Side) -> Range<usize> {
    match side {
        Side::Left => hunk.a.clone(),
        Side::Right => hunk.b.clone(),
    }
}

/// The options of a comparison (docs/KONZEPT-LANG.md, "Optionen").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CompareOptions {
    /// Whitespace at the end of lines or everywhere does not count.
    pub whitespace: Whitespace,
    /// Upper and lower case count as equal.
    pub ignore_case: bool,
}

impl CompareOptions {
    /// The options for the core comparison, stopping at `deadline`.
    pub fn diff_options(&self, deadline: Option<Instant>) -> DiffOptions {
        DiffOptions {
            whitespace: self.whitespace,
            ignore_case: self.ignore_case,
            deadline,
        }
    }
}

/// The lines of a text without their endings (LF, CRLF or CR), as many as
/// the rope counts.
pub fn split_lines(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut lines = Vec::new();
    let mut start = 0;
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'\n' => {
                lines.push(&text[start..index]);
                start = index + 1;
            }
            b'\r' => {
                lines.push(&text[start..index]);
                if bytes.get(index + 1) == Some(&b'\n') {
                    index += 1;
                }
                start = index + 1;
            }
            _ => {}
        }
        index += 1;
    }
    lines.push(&text[start..]);
    lines
}

/// The changed words and characters of changed lines, in char columns,
/// worked out when a line is drawn and kept until the comparison or a text
/// changes.
#[derive(Debug, Default)]
pub struct InlineMarks {
    cache: RefCell<InlineCache>,
}

#[derive(Debug, Default)]
struct InlineCache {
    stamp: Option<Stamp>,
    /// Per pair of left and right line: the marks of both lines.
    pairs: HashMap<(usize, usize), [Vec<Range<usize>>; 2]>,
}

/// What the cached marks belong to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Stamp {
    generation: u64,
    versions: [TextVersion; 2],
    options: CompareOptions,
}

impl InlineMarks {
    /// The char columns to mark in a line of a side; empty unless the line
    /// is changed and paired with a line across.
    pub fn line(
        &self,
        alignment: &Alignment,
        side: Side,
        line: usize,
        documents: [&Document; 2],
        options: &CompareOptions,
    ) -> Vec<Range<usize>> {
        if alignment.kind(side, line) != LineKind::Changed {
            return Vec::new();
        }
        let Some(partner) = alignment.partner(side, line) else {
            return Vec::new();
        };
        let pair = match side {
            Side::Left => (line, partner),
            Side::Right => (partner, line),
        };
        // The comparison may be older than the texts while typing.
        if pair.0 >= documents[0].len_lines() || pair.1 >= documents[1].len_lines() {
            return Vec::new();
        }
        let stamp = Stamp {
            generation: alignment.generation,
            versions: documents.map(TextVersion::of),
            options: *options,
        };
        let mut cache = self.cache.borrow_mut();
        if cache.stamp != Some(stamp) || cache.pairs.len() >= INLINE_CACHE_PAIRS {
            cache.stamp = Some(stamp);
            cache.pairs.clear();
        }
        cache.pairs.entry(pair).or_insert_with(|| {
            let left = documents[0].line(pair.0).text;
            let right = documents[1].line(pair.1).text;
            let found = diff_inline(&left, &right, &options.diff_options(None));
            [columns(&left, &found.a), columns(&right, &found.b)]
        })[side.index()]
        .clone()
    }
}

/// Byte ranges of a line as char columns.
fn columns(text: &str, ranges: &[Range<usize>]) -> Vec<Range<usize>> {
    let column = |byte: usize| text[..byte].chars().count();
    ranges
        .iter()
        .map(|range| column(range.start)..column(range.end))
        .collect()
}

/// The notice when both sides differ in line endings or character set,
/// which the comparison does not count as differences: `Line endings: left
/// CRLF, right LF`.
pub fn notice(documents: [&Document; 2]) -> Option<String> {
    let mut parts = Vec::new();
    let endings = documents.map(line_ending_name);
    if let [Some(left), Some(right)] = endings
        && left != right
    {
        parts.push(format!("Line endings: left {left}, right {right}"));
    }
    let encodings = documents.map(encoding_name);
    if encodings[0] != encodings[1] {
        parts.push(format!(
            "Character sets: left {}, right {}",
            encodings[0], encodings[1]
        ));
    }
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// `LF`, `CRLF`, `CR` or `mixed`; `None` without line breaks.
fn line_ending_name(document: &Document) -> Option<&'static str> {
    let stats = document.line_ending_stats();
    if stats.is_mixed() {
        return Some("mixed");
    }
    stats.dominant().map(|ending| ending.name())
}

fn encoding_name(document: &Document) -> String {
    let info = document.encoding();
    let mut name = info.encoding.name().to_string();
    if info.bom {
        name.push_str(" with BOM");
    }
    name
}

/// A comparison for the thread.
#[derive(Debug, Clone)]
pub struct DiffRequest {
    /// Counts up with every request; the report carries it back.
    pub generation: u64,
    /// The texts of both sides; cloning a rope is cheap.
    pub texts: [Rope; 2],
    /// The text versions of both sides, carried back in the report.
    pub versions: [TextVersion; 2],
    pub options: CompareOptions,
    /// Wait for [`DEBOUNCE`] without newer requests first (typing).
    pub debounce: bool,
}

/// The result of a comparison.
#[derive(Debug, Clone)]
pub struct DiffReport {
    pub alignment: Alignment,
    /// The text versions the result belongs to.
    pub versions: [TextVersion; 2],
    pub options: CompareOptions,
    /// From taking the request to the result.
    pub elapsed: Duration,
}

/// The thread of one comparison. A new request cancels the one running;
/// dropping the handle ends the thread.
#[derive(Debug)]
pub struct DiffWorker {
    shared: Arc<Shared>,
}

#[derive(Debug, Default)]
struct Shared {
    pending: Mutex<Pending>,
    wake: Condvar,
    cancel: AtomicBool,
}

#[derive(Debug, Default)]
struct Pending {
    request: Option<DiffRequest>,
    since: Option<Instant>,
    stop: bool,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Pending> {
        // A panic on the thread leaves nothing half-written in `Pending`.
        self.pending.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl DiffWorker {
    /// Starts the thread. `deliver` runs on it for every result; when it
    /// returns false (nobody listens any more) the thread ends.
    pub fn start(
        deliver: impl FnMut(DiffReport) -> bool + Send + 'static,
    ) -> std::io::Result<Self> {
        let shared = Arc::new(Shared::default());
        let thread_shared = shared.clone();
        thread::Builder::new()
            .name("diff".into())
            .spawn(move || run(&thread_shared, deliver))?;
        Ok(Self { shared })
    }

    /// Compares anew; an older request waiting or running is dropped.
    pub fn request(&self, request: DiffRequest) {
        let mut pending = self.shared.lock();
        pending.request = Some(request);
        pending.since = Some(Instant::now());
        self.shared.cancel.store(true, Ordering::Relaxed);
        self.shared.wake.notify_one();
    }
}

impl Drop for DiffWorker {
    fn drop(&mut self) {
        let mut pending = self.shared.lock();
        pending.stop = true;
        self.shared.cancel.store(true, Ordering::Relaxed);
        self.shared.wake.notify_one();
    }
}

fn run(shared: &Shared, mut deliver: impl FnMut(DiffReport) -> bool) {
    while let Some(request) = next_request(shared) {
        let started = Instant::now();
        let Ok(alignment) = compare(&request, &shared.cancel) else {
            continue;
        };
        let report = DiffReport {
            alignment,
            versions: request.versions,
            options: request.options,
            elapsed: started.elapsed(),
        };
        if !deliver(report) {
            return;
        }
    }
}

/// Waits for the next request (and its debounce time); `None` when the
/// worker was dropped.
fn next_request(shared: &Shared) -> Option<DiffRequest> {
    let mut pending = shared.lock();
    loop {
        if pending.stop {
            return None;
        }
        let waited = pending.since.map_or(DEBOUNCE, |since| since.elapsed());
        match &pending.request {
            None => {
                pending = shared
                    .wake
                    .wait(pending)
                    .unwrap_or_else(PoisonError::into_inner);
            }
            Some(request) if request.debounce && waited < DEBOUNCE => {
                pending = shared
                    .wake
                    .wait_timeout(pending, DEBOUNCE - waited)
                    .unwrap_or_else(PoisonError::into_inner)
                    .0;
            }
            Some(_) => {
                // Under the lock, so a request arriving now cancels this one.
                shared.cancel.store(false, Ordering::Relaxed);
                return pending.request.take();
            }
        }
    }
}

/// Compares the texts of a request line by line.
fn compare(request: &DiffRequest, cancel: &AtomicBool) -> Result<Alignment, Cancelled> {
    let deadline = Instant::now() + TIME_LIMIT;
    let [left, right] = request.texts.each_ref().map(text_of);
    if cancel.load(Ordering::Relaxed) {
        return Err(Cancelled);
    }
    let lines = [split_lines(&left), split_lines(&right)];
    let options = request.options.diff_options(Some(deadline));
    let diff = diff_lines(&lines[0], &lines[1], &options, cancel)?;
    let mut alignment = Alignment::new(diff, lines.each_ref().map(Vec::len));
    alignment.generation = request.generation;
    Ok(alignment)
}

/// A rope as one string, so its lines can be borrowed.
fn text_of(rope: &Rope) -> String {
    let mut text = String::with_capacity(rope.len_bytes());
    rope.chunks().for_each(|chunk| text.push_str(chunk));
    text
}
