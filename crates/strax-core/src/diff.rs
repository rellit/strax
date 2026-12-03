//! Comparing two texts: Myers' difference algorithm on lines, a second pass
//! on word and character level for changed lines, and taking a block from one
//! side to the other.
//!
//! Own implementation, because the good diff crates are Apache-2.0 only
//! (docs/KONZEPT-LANG.md, "Zwei Dateien vergleichen"). Lines are compared
//! without their line endings: callers pass the decoded line texts, so LF
//! against CRLF or UTF-8 against UTF-16 is no difference.

use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;
use std::hash::{BuildHasherDefault, Hash, Hasher};
use std::ops::Range;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use unicode_segmentation::UnicodeSegmentation;

use crate::document::Document;
use crate::history::EditKind;
use crate::line_ending::LineEnding;
use crate::selection::{Selection, Selections};
use crate::transaction::Change;

/// How whitespace counts when two lines are compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Whitespace {
    /// Every whitespace character counts.
    #[default]
    Significant,
    /// Whitespace at the end of a line does not count.
    IgnoreTrailing,
    /// No whitespace counts, not even inside a line: `a b` equals `ab`.
    IgnoreAll,
}

/// Settings of a comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DiffOptions {
    /// How whitespace counts.
    pub whitespace: Whitespace,
    /// Letters are compared by their Unicode lower case, so `Ä` equals `ä`.
    pub ignore_case: bool,
    /// Point in time after which [`diff_lines`] stops searching for the
    /// minimal result and reports what it has not resolved yet as whole
    /// replacements; [`LineDiff::exact`] is then false. `None`: no limit.
    pub deadline: Option<Instant>,
}

/// The comparison was cancelled through its cancel flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cancelled;

impl fmt::Display for Cancelled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("comparison cancelled")
    }
}

impl std::error::Error for Cancelled {}

/// A region where two texts differ: lines `a` of the first text stand where
/// the second text has lines `b`. At least one of the ranges is non-empty.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Hunk {
    /// Line indices in the first text.
    pub a: Range<usize>,
    /// Line indices in the second text.
    pub b: Range<usize>,
}

impl Hunk {
    /// The second text only adds lines here.
    pub fn is_insertion(&self) -> bool {
        self.a.is_empty()
    }

    /// The second text only lacks lines here.
    pub fn is_deletion(&self) -> bool {
        self.b.is_empty()
    }
}

/// Result of [`diff_lines`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineDiff {
    /// The differing regions in ascending order. Between two hunks, and
    /// before the first and after the last, both texts have the same number
    /// of lines, and these lines are equal under the options. Neighbouring
    /// hunks are separated by at least one equal line. Empty if the texts are
    /// equal.
    pub hunks: Vec<Hunk>,
    /// True if the hunks change as few lines as possible. False if the
    /// deadline ran out; the hunks are then coarser but still describe the
    /// texts correctly.
    pub exact: bool,
}

/// Compares two texts line by line, minimally (Myers' algorithm).
///
/// `a` and `b` are the line texts without line endings. The comparison
/// checks `cancel` regularly and returns [`Cancelled`] once it is set. When
/// [`DiffOptions::deadline`] passes, the rest is reported coarsely (see
/// [`LineDiff::exact`]).
pub fn diff_lines(
    a: &[&str],
    b: &[&str],
    options: &DiffOptions,
    cancel: &AtomicBool,
) -> Result<LineDiff, Cancelled> {
    let mut budget = Budget::new(Some(cancel), options.deadline, u64::MAX);
    budget.check_cancel()?;
    let equality = LineEquality::new(options);

    let prefix = a
        .iter()
        .zip(b)
        .take_while(|(x, y)| equality.equal(x, y))
        .count();
    let suffix = a[prefix..]
        .iter()
        .rev()
        .zip(b[prefix..].iter().rev())
        .take_while(|(x, y)| equality.equal(x, y))
        .count();
    let a_middle = &a[prefix..a.len() - suffix];
    let b_middle = &b[prefix..b.len() - suffix];

    let Some(interned) = intern_lines(a_middle, b_middle, equality, &mut budget)? else {
        let whole = Hunk {
            a: prefix..prefix + a_middle.len(),
            b: prefix..prefix + b_middle.len(),
        };
        return Ok(LineDiff {
            hunks: vec![whole],
            exact: false,
        });
    };
    let changes = compare_ids(&interned.a, &interned.b, interned.count, &mut budget)?;
    let hunks = hunks(&changes.a, &changes.b)
        .into_iter()
        .map(|hunk| Hunk {
            a: hunk.a.start + prefix..hunk.a.end + prefix,
            b: hunk.b.start + prefix..hunk.b.end + prefix,
        })
        .collect();
    Ok(LineDiff {
        hunks,
        exact: changes.exact,
    })
}

/// The changed parts of a pair of lines, as byte ranges for highlighting.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InlineDiff {
    /// Changed parts of the first line: ascending, not touching each other,
    /// on grapheme cluster boundaries.
    pub a: Vec<Range<usize>>,
    /// Changed parts of the second line, likewise.
    pub b: Vec<Range<usize>>,
}

/// Work limit of [`diff_inline`]. Beyond it, the rest of a line pair is
/// marked by whole words, which keeps very long lines fast.
const INLINE_WORK_LIMIT: u64 = 1 << 22;

/// Finds the changed parts of two lines, for a pair of lines from a changed
/// [`Hunk`].
///
/// Compares words first (runs of letters, digits and `_`; runs of
/// whitespace; single other characters). Changed words that have at least
/// half of their grapheme clusters in common are narrowed down to the changed
/// grapheme clusters (`4711` against `4712` marks only the last digit);
/// others are marked whole. Whitespace and case count as set in `options`;
/// the deadline does not apply here.
pub fn diff_inline(a: &str, b: &str, options: &DiffOptions) -> InlineDiff {
    let tokens_a = tokens(a, options.whitespace);
    let tokens_b = tokens(b, options.whitespace);
    let mut interner = Interner::default();
    let ids_a = intern_texts(a, &tokens_a, options.ignore_case, &mut interner);
    let ids_b = intern_texts(b, &tokens_b, options.ignore_case, &mut interner);

    let mut budget = Budget::new(None, None, INLINE_WORK_LIMIT);
    let mut result = InlineDiff::default();
    let Ok(changes) = compare_ids(&ids_a, &ids_b, interner.len(), &mut budget) else {
        // Without a cancel flag nothing can cancel; mark everything just in case.
        tokens_a
            .into_iter()
            .for_each(|t| push_range(&mut result.a, t));
        tokens_b
            .into_iter()
            .for_each(|t| push_range(&mut result.b, t));
        return result;
    };
    for hunk in hunks(&changes.a, &changes.b) {
        let part_a = &tokens_a[hunk.a];
        let part_b = &tokens_b[hunk.b];
        let narrowed = !part_a.is_empty()
            && !part_b.is_empty()
            && narrow_to_graphemes((a, part_a), (b, part_b), options, &mut budget, &mut result);
        if !narrowed {
            part_a
                .iter()
                .for_each(|t| push_range(&mut result.a, t.clone()));
            part_b
                .iter()
                .for_each(|t| push_range(&mut result.b, t.clone()));
        }
    }
    result
}

/// Which way [`take_block`] copies a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    /// The block of the first text replaces the block in the second text.
    AToB,
    /// The block of the second text replaces the block in the first text.
    BToA,
}

/// A position at the start or the end of a line (before its line ending).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LineBoundary {
    /// Before the first character of the line.
    Start(usize),
    /// After the last character of the line, before its line ending.
    End(usize),
}

/// One text edit in the target side of [`take_block`]: replace the text from
/// `start` to `end` by `text`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BlockEdit {
    /// Start of the replaced text.
    pub start: LineBoundary,
    /// End of the replaced text (equal to `start` for a pure insertion).
    pub end: LineBoundary,
    /// The new text, with line endings between and around the lines as needed.
    pub text: String,
}

/// Computes the single edit that takes a block from one side to the other
/// ("Block übernehmen"): afterwards the target has the source's lines where
/// the hunk was.
///
/// `a` and `b` are the line texts without line endings, as passed to
/// [`diff_lines`]; the text of a side is its lines joined by line endings.
/// The new lines are joined with `line_ending`, the target's line ending.
/// `None` if the hunk does not fit the lines.
pub fn take_block(
    a: &[&str],
    b: &[&str],
    hunk: &Hunk,
    direction: Direction,
    line_ending: LineEnding,
) -> Option<BlockEdit> {
    let (source, source_lines, target, target_lines) = match direction {
        Direction::AToB => (a, &hunk.a, b, &hunk.b),
        Direction::BToA => (b, &hunk.b, a, &hunk.a),
    };
    let block = source.get(source_lines.clone())?;
    target.get(target_lines.clone())?;

    let eol = line_ending.as_str();
    let text = block.join(eol);
    let (start, end, len) = (target_lines.start, target_lines.end, target.len());
    let (start, end, text) = match (block.is_empty(), start == end) {
        // Lines replace lines: the line endings around them stay.
        (false, false) => (LineBoundary::Start(start), LineBoundary::End(end - 1), text),
        // Nothing replaces nothing.
        (true, true) => {
            let at = insertion_point(start, len);
            (at, at, text)
        }
        // Lines are removed together with one line ending: the one after
        // them, or the one before them at the end of the text.
        (true, false) if end < len => (LineBoundary::Start(start), LineBoundary::Start(end), text),
        (true, false) if start > 0 => (
            LineBoundary::End(start - 1),
            LineBoundary::End(len - 1),
            text,
        ),
        (true, false) => (LineBoundary::Start(0), LineBoundary::End(len - 1), text),
        // Lines are inserted together with one line ending.
        (false, true) if start < len => (
            LineBoundary::Start(start),
            LineBoundary::Start(start),
            text + eol,
        ),
        (false, true) if len > 0 => (
            LineBoundary::End(len - 1),
            LineBoundary::End(len - 1),
            format!("{eol}{text}"),
        ),
        (false, true) => (LineBoundary::Start(0), LineBoundary::Start(0), text),
    };
    Some(BlockEdit { start, end, text })
}

impl Document {
    /// Applies an edit of [`take_block`] to this document, the target side
    /// ("Block übernehmen"), as one undo step. The cursor waits at the start
    /// of the new text. Returns false if the edit lies outside the text or
    /// changes nothing.
    pub fn apply_block_edit(&mut self, edit: &BlockEdit) -> bool {
        let (Some(start), Some(end)) = (self.boundary(edit.start), self.boundary(edit.end)) else {
            return false;
        };
        if end < start {
            return false;
        }
        let change = Change {
            start,
            end,
            text: edit.text.clone(),
        };
        self.transact(EditKind::Other, false, vec![change], |applied, _| {
            Selections::single(Selection::cursor(applied.start_of(0)))
        })
    }

    /// The char index of a line boundary; `None` past the last line.
    fn boundary(&self, boundary: LineBoundary) -> Option<usize> {
        let (LineBoundary::Start(line) | LineBoundary::End(line)) = boundary;
        if line >= self.len_lines() {
            return None;
        }
        let start = self.text.line_to_char(line);
        Some(match boundary {
            LineBoundary::Start(_) => start,
            LineBoundary::End(_) => start + self.line_content_len(line),
        })
    }
}

/// Where nothing is inserted before line `line` of a text with `len` lines.
fn insertion_point(line: usize, len: usize) -> LineBoundary {
    if line < len || len == 0 {
        LineBoundary::Start(line.min(len))
    } else {
        LineBoundary::End(len - 1)
    }
}

// ---------------------------------------------------------------------------
// Limits: cancel flag, deadline, amount of work

/// Work units between two looks at the cancel flag and the clock.
const CHECK_INTERVAL: u64 = 1 << 14;

/// Limits of one comparison.
struct Budget<'c> {
    cancel: Option<&'c AtomicBool>,
    deadline: Option<Instant>,
    work_left: u64,
    until_check: u64,
    exhausted: bool,
}

impl<'c> Budget<'c> {
    fn new(cancel: Option<&'c AtomicBool>, deadline: Option<Instant>, work_limit: u64) -> Self {
        Self {
            cancel,
            deadline,
            work_left: work_limit,
            // The first booking looks at the clock, so an expired deadline
            // takes effect before any search.
            until_check: 0,
            exhausted: false,
        }
    }

    fn check_cancel(&self) -> Result<(), Cancelled> {
        match self.cancel {
            Some(flag) if flag.load(Ordering::Relaxed) => Err(Cancelled),
            _ => Ok(()),
        }
    }

    /// Books `units` of work. `Ok(false)` once the deadline has passed or the
    /// work limit is used up; it stays so.
    fn spend(&mut self, units: u64) -> Result<bool, Cancelled> {
        if self.exhausted {
            return Ok(false);
        }
        self.work_left = self.work_left.saturating_sub(units);
        if self.work_left == 0 {
            self.exhausted = true;
            return Ok(false);
        }
        if self.until_check > units {
            self.until_check -= units;
            return Ok(true);
        }
        self.until_check = CHECK_INTERVAL;
        self.check_cancel()?;
        if self
            .deadline
            .is_some_and(|deadline| Instant::now() >= deadline)
        {
            self.exhausted = true;
            return Ok(false);
        }
        Ok(true)
    }
}

// ---------------------------------------------------------------------------
// Line equality and interning

/// Equality of lines under the whitespace and case options.
#[derive(Debug, Clone, Copy)]
struct LineEquality {
    whitespace: Whitespace,
    ignore_case: bool,
}

impl LineEquality {
    fn new(options: &DiffOptions) -> Self {
        Self {
            whitespace: options.whitespace,
            ignore_case: options.ignore_case,
        }
    }

    /// The part of the line that takes part in the comparison.
    fn relevant(self, line: &str) -> &str {
        match self.whitespace {
            Whitespace::Significant => line,
            Whitespace::IgnoreTrailing | Whitespace::IgnoreAll => line.trim_end(),
        }
    }

    /// Lines can be compared byte by byte (after [`Self::relevant`]).
    fn is_bytewise(self) -> bool {
        !self.ignore_case && self.whitespace != Whitespace::IgnoreAll
    }

    /// The characters that take part in the comparison.
    fn chars(self, line: &str) -> impl Iterator<Item = char> + '_ {
        let skip_whitespace = self.whitespace == Whitespace::IgnoreAll;
        let ignore_case = self.ignore_case;
        self.relevant(line)
            .chars()
            .filter(move |c| !(skip_whitespace && c.is_whitespace()))
            .flat_map(move |c| folded(c, ignore_case))
    }

    fn equal(self, a: &str, b: &str) -> bool {
        if self.is_bytewise() {
            self.relevant(a) == self.relevant(b)
        } else {
            self.chars(a).eq(self.chars(b))
        }
    }

    fn hash(self, line: &str) -> u64 {
        if self.is_bytewise() {
            hash_bytes(self.relevant(line).as_bytes())
        } else {
            let mut hash = MixHasher::default();
            self.chars(line).for_each(|c| hash.mix(u64::from(c)));
            hash.finish()
        }
    }
}

/// `c` as it is compared: its lower case if case is ignored.
fn folded(c: char, ignore_case: bool) -> impl Iterator<Item = char> {
    let mut chars = [c; 3];
    let mut len = 1;
    if ignore_case {
        len = 0;
        for (slot, lower) in chars.iter_mut().zip(c.to_lowercase()) {
            *slot = lower;
            len += 1;
        }
    }
    chars.into_iter().take(len)
}

/// Small, fast, non-cryptographic hash: FxHash-style mixing with a final
/// avalanche step, so that the low bits the hash table uses are good too.
#[derive(Default)]
struct MixHasher(u64);

impl MixHasher {
    fn mix(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }
}

impl Hasher for MixHasher {
    fn finish(&self) -> u64 {
        // Final step of MurmurHash3 (fmix64).
        let mut hash = self.0;
        hash ^= hash >> 33;
        hash = hash.wrapping_mul(0xff51_afd7_ed55_8ccd);
        hash ^= hash >> 33;
        hash = hash.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
        hash ^ (hash >> 33)
    }

    fn write(&mut self, bytes: &[u8]) {
        self.mix(bytes.len() as u64);
        let (words, rest) = bytes.as_chunks::<8>();
        for &word in words {
            self.mix(u64::from_le_bytes(word));
        }
        if !rest.is_empty() {
            let mut word = [0; 8];
            word[..rest.len()].copy_from_slice(rest);
            self.mix(u64::from_le_bytes(word));
        }
    }
}

fn hash_bytes(bytes: &[u8]) -> u64 {
    let mut hasher = MixHasher::default();
    hasher.write(bytes);
    hasher.finish()
}

/// Hasher for keys that carry their hash already.
#[derive(Default)]
struct KnownHash(u64);

impl Hasher for KnownHash {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        self.0 = hash_bytes(bytes) ^ self.0.rotate_left(17);
    }

    fn write_u64(&mut self, hash: u64) {
        self.0 = hash;
    }
}

/// A line as a hash table key: equal under the options, compared by hash
/// first.
struct LineKey<'l> {
    line: &'l str,
    hash: u64,
    equality: LineEquality,
}

impl Hash for LineKey<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u64(self.hash);
    }
}

impl PartialEq for LineKey<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash && self.equality.equal(self.line, other.line)
    }
}

impl Eq for LineKey<'_> {}

type LineIds<'l> = HashMap<LineKey<'l>, usize, BuildHasherDefault<KnownHash>>;

/// Lines of both texts as dense ids; equal lines (under the options) share
/// an id.
struct InternedLines {
    a: Vec<usize>,
    b: Vec<usize>,
    count: usize,
}

/// Lines interned between two bookings of work.
const INTERN_CHUNK: usize = 1024;

/// Interns the lines of both texts. `None` if the deadline passes meanwhile.
fn intern_lines<'l>(
    a: &[&'l str],
    b: &[&'l str],
    equality: LineEquality,
    budget: &mut Budget,
) -> Result<Option<InternedLines>, Cancelled> {
    let mut ids = LineIds::with_capacity_and_hasher(a.len() + b.len(), Default::default());
    let Some(a) = intern_side(a, equality, &mut ids, budget)? else {
        return Ok(None);
    };
    let Some(b) = intern_side(b, equality, &mut ids, budget)? else {
        return Ok(None);
    };
    Ok(Some(InternedLines {
        a,
        b,
        count: ids.len(),
    }))
}

fn intern_side<'l>(
    lines: &[&'l str],
    equality: LineEquality,
    ids: &mut LineIds<'l>,
    budget: &mut Budget,
) -> Result<Option<Vec<usize>>, Cancelled> {
    let mut side = Vec::with_capacity(lines.len());
    for chunk in lines.chunks(INTERN_CHUNK) {
        if !budget.spend(chunk.len() as u64)? {
            return Ok(None);
        }
        for line in chunk {
            let key = LineKey {
                line,
                hash: equality.hash(line),
                equality,
            };
            let next = ids.len();
            side.push(*ids.entry(key).or_insert(next));
        }
    }
    Ok(Some(side))
}

/// Dense ids for words and grapheme clusters of one line pair.
#[derive(Default)]
struct Interner<'t> {
    ids: HashMap<Cow<'t, str>, usize>,
}

impl<'t> Interner<'t> {
    fn id(&mut self, text: &'t str, ignore_case: bool) -> usize {
        let key = if ignore_case {
            let lower = text.to_lowercase();
            if lower == text {
                Cow::Borrowed(text)
            } else {
                Cow::Owned(lower)
            }
        } else {
            Cow::Borrowed(text)
        };
        let next = self.ids.len();
        *self.ids.entry(key).or_insert(next)
    }

    fn len(&self) -> usize {
        self.ids.len()
    }
}

fn intern_texts<'t>(
    line: &'t str,
    ranges: &[Range<usize>],
    ignore_case: bool,
    interner: &mut Interner<'t>,
) -> Vec<usize> {
    ranges
        .iter()
        .map(|range| interner.id(&line[range.clone()], ignore_case))
        .collect()
}

// ---------------------------------------------------------------------------
// Myers' algorithm on id sequences

/// Which elements of two sequences are not part of the common subsequence.
struct Changes {
    a: Vec<bool>,
    b: Vec<bool>,
    /// The common subsequence is a longest one.
    exact: bool,
}

/// Compares two sequences of dense ids (all below `id_count`).
///
/// Elements that occur on one side only cannot be part of any common
/// subsequence. They are marked up front and left out of the search, which
/// keeps the result minimal and makes very different texts cheap.
fn compare_ids(
    a: &[usize],
    b: &[usize],
    id_count: usize,
    budget: &mut Budget,
) -> Result<Changes, Cancelled> {
    let mut in_a = vec![false; id_count];
    let mut in_b = vec![false; id_count];
    a.iter().for_each(|&id| in_a[id] = true);
    b.iter().for_each(|&id| in_b[id] = true);
    let (kept_a, positions_a) = shared_elements(a, &in_b);
    let (kept_b, positions_b) = shared_elements(b, &in_a);

    let mut changed_kept_a = vec![false; kept_a.len()];
    let mut changed_kept_b = vec![false; kept_b.len()];
    let mut myers = Myers::new(budget);
    myers.compare(&kept_a, &kept_b, &mut changed_kept_a, &mut changed_kept_b)?;
    let exact = myers.exact;

    let mut changes = Changes {
        a: vec![true; a.len()],
        b: vec![true; b.len()],
        exact,
    };
    for (&position, &changed) in positions_a.iter().zip(&changed_kept_a) {
        changes.a[position] = changed;
    }
    for (&position, &changed) in positions_b.iter().zip(&changed_kept_b) {
        changes.b[position] = changed;
    }
    Ok(changes)
}

/// The elements of `ids` that occur on the other side, with their positions.
fn shared_elements(ids: &[usize], on_other_side: &[bool]) -> (Vec<usize>, Vec<usize>) {
    ids.iter()
        .enumerate()
        .filter(|&(_, &id)| on_other_side[id])
        .map(|(position, &id)| (id, position))
        .unzip()
}

/// Turns change marks into hunks. Unchanged elements pair up in order.
fn hunks(changed_a: &[bool], changed_b: &[bool]) -> Vec<Hunk> {
    let (len_a, len_b) = (changed_a.len(), changed_b.len());
    let mut hunks = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < len_a || j < len_b {
        if i < len_a && j < len_b && !changed_a[i] && !changed_b[j] {
            i += 1;
            j += 1;
            continue;
        }
        let (start_a, start_b) = (i, j);
        while i < len_a && changed_a[i] {
            i += 1;
        }
        while j < len_b && changed_b[j] {
            j += 1;
        }
        if (i, j) == (start_a, start_b) {
            // Only possible if both sides had different numbers of unchanged
            // elements; report the rest as changed rather than loop forever.
            (i, j) = (len_a, len_b);
        }
        hunks.push(Hunk {
            a: start_a..i,
            b: start_b..j,
        });
    }
    hunks
}

/// A diagonal run of equal elements: `a[a_start..a_end]` equals
/// `b[b_start..b_end]`.
#[derive(Debug, Clone, Copy)]
struct Snake {
    a_start: usize,
    b_start: usize,
    a_end: usize,
    b_end: usize,
}

/// Myers' O(ND) difference algorithm in linear space: find the middle snake
/// of an optimal path, then solve both halves the same way.
struct Myers<'b, 'c> {
    /// Buffers of [`SnakeSearch`], kept across the halves so that the whole
    /// comparison allocates them once.
    forward: Vec<isize>,
    backward: Vec<isize>,
    budget: &'b mut Budget<'c>,
    /// No part had to be marked as changed for lack of budget.
    exact: bool,
}

impl<'b, 'c> Myers<'b, 'c> {
    fn new(budget: &'b mut Budget<'c>) -> Self {
        Self {
            forward: Vec::new(),
            backward: Vec::new(),
            budget,
            exact: true,
        }
    }

    /// Marks the elements outside a longest common subsequence of `a` and
    /// `b`. The marks must be false on entry.
    fn compare(
        &mut self,
        a: &[usize],
        b: &[usize],
        changed_a: &mut [bool],
        changed_b: &mut [bool],
    ) -> Result<(), Cancelled> {
        let prefix = a.iter().zip(b).take_while(|(x, y)| x == y).count();
        let suffix = a[prefix..]
            .iter()
            .rev()
            .zip(b[prefix..].iter().rev())
            .take_while(|(x, y)| x == y)
            .count();
        let (a, b) = (&a[prefix..a.len() - suffix], &b[prefix..b.len() - suffix]);
        let changed_a = &mut changed_a[prefix..prefix + a.len()];
        let changed_b = &mut changed_b[prefix..prefix + b.len()];
        if a.is_empty() || b.is_empty() {
            changed_a.fill(true);
            changed_b.fill(true);
            return Ok(());
        }
        let Some(snake) = self.middle_snake(a, b)? else {
            self.exact = false;
            changed_a.fill(true);
            changed_b.fill(true);
            return Ok(());
        };
        self.compare(
            &a[..snake.a_start],
            &b[..snake.b_start],
            &mut changed_a[..snake.a_start],
            &mut changed_b[..snake.b_start],
        )?;
        self.compare(
            &a[snake.a_end..],
            &b[snake.b_end..],
            &mut changed_a[snake.a_end..],
            &mut changed_b[snake.b_end..],
        )
    }

    /// The middle snake of an optimal path from the start to the end, found
    /// by searching forward and backward at the same time until the searches
    /// meet. `None` if the budget runs out first.
    fn middle_snake(&mut self, a: &[usize], b: &[usize]) -> Result<Option<Snake>, Cancelled> {
        let mut search = SnakeSearch::new(a, b, &mut self.forward, &mut self.backward);
        for d in 0..=search.max_d() {
            if !self.budget.spend(2 * d as u64 + 2)? {
                return Ok(None);
            }
            if let Some(meeting) = search.forward_step(d).or_else(|| search.backward_step(d)) {
                return Ok(meeting.split(search.n(), search.m()));
            }
        }
        // Unreachable: the searches meet after at most max_d steps.
        Ok(None)
    }
}

/// One middle snake search on the grid `a` × `b` (Myers 1986, section 4b).
/// Diagonal `k` holds the points with x − y = k; the backward search counts
/// its coordinates from the end.
struct SnakeSearch<'s> {
    a: &'s [usize],
    b: &'s [usize],
    /// Furthest x per diagonal of the forward search, at `offset + k`.
    forward: &'s mut [isize],
    /// Furthest x (from the end) per diagonal of the backward search.
    backward: &'s mut [isize],
    offset: isize,
}

impl<'s> SnakeSearch<'s> {
    fn new(
        a: &'s [usize],
        b: &'s [usize],
        forward: &'s mut Vec<isize>,
        backward: &'s mut Vec<isize>,
    ) -> Self {
        let max_d = (a.len() + b.len()).div_ceil(2) as isize;
        // Steps up to max_d touch the diagonals -max_d - 1 ..= max_d + 1.
        let offset = max_d + 1;
        let size = (2 * offset + 1) as usize;
        if forward.len() < size {
            forward.resize(size, 0);
            backward.resize(size, 0);
        }
        // Step 0 starts on diagonal 0 as if coming from diagonal 1 at x = 0.
        forward[(offset + 1) as usize] = 0;
        backward[(offset + 1) as usize] = 0;
        Self {
            a,
            b,
            forward,
            backward,
            offset,
        }
    }

    fn n(&self) -> isize {
        self.a.len() as isize
    }

    fn m(&self) -> isize {
        self.b.len() as isize
    }

    fn max_d(&self) -> isize {
        self.offset - 1
    }

    fn index(&self, k: isize) -> usize {
        (self.offset + k) as usize
    }

    /// Extends the forward search by step `d`. It can meet the backward
    /// search of step d - 1 only if the diagonal distance is odd.
    fn forward_step(&mut self, d: isize) -> Option<Meeting> {
        let (n, m) = (self.n(), self.m());
        let delta = n - m;
        for k in (-d..=d).step_by(2) {
            let mut x = step_start(self.forward, self.offset, k, d);
            let mut y = x - k;
            let (x_start, y_start) = (x, y);
            while x < n && y < m && self.a[x as usize] == self.b[y as usize] {
                x += 1;
                y += 1;
            }
            let index = self.index(k);
            self.forward[index] = x;
            let k_backward = delta - k;
            if delta % 2 != 0
                && (-(d - 1)..=d - 1).contains(&k_backward)
                && x + self.backward[self.index(k_backward)] >= n
            {
                return Some(Meeting {
                    a_start: x_start,
                    b_start: y_start,
                    a_end: x,
                    b_end: y,
                });
            }
        }
        None
    }

    /// Extends the backward search by step `d`. It can meet the forward
    /// search of the same step only if the diagonal distance is even.
    fn backward_step(&mut self, d: isize) -> Option<Meeting> {
        let (n, m) = (self.n(), self.m());
        let delta = n - m;
        for k in (-d..=d).step_by(2) {
            let mut x = step_start(self.backward, self.offset, k, d);
            let mut y = x - k;
            let (x_start, y_start) = (x, y);
            while x < n && y < m && self.a[(n - 1 - x) as usize] == self.b[(m - 1 - y) as usize] {
                x += 1;
                y += 1;
            }
            let index = self.index(k);
            self.backward[index] = x;
            let k_forward = delta - k;
            if delta % 2 == 0
                && (-d..=d).contains(&k_forward)
                && self.forward[self.index(k_forward)] + x >= n
            {
                return Some(Meeting {
                    a_start: n - x,
                    b_start: m - y,
                    a_end: n - x_start,
                    b_end: m - y_start,
                });
            }
        }
        None
    }
}

/// Where the furthest reaching path on diagonal `k` begins in step `d`: one
/// step down from diagonal k + 1 or one step right from diagonal k - 1,
/// whichever lies further.
fn step_start(furthest: &[isize], offset: isize, k: isize, d: isize) -> isize {
    let at = |k: isize| furthest[(offset + k) as usize];
    if k == -d || (k != d && at(k - 1) < at(k + 1)) {
        at(k + 1)
    } else {
        at(k - 1) + 1
    }
}

/// The snake on which the two searches met, in coordinates from the start.
#[derive(Debug, Clone, Copy)]
struct Meeting {
    a_start: isize,
    b_start: isize,
    a_end: isize,
    b_end: isize,
}

impl Meeting {
    /// The snake, if it lies inside the `n` × `m` grid and splits it into
    /// two smaller problems; otherwise `None`, which the caller treats as
    /// "no split".
    fn split(self, n: isize, m: isize) -> Option<Snake> {
        let inside = 0 <= self.a_start
            && self.a_start <= self.a_end
            && self.a_end <= n
            && 0 <= self.b_start
            && self.b_start <= self.b_end
            && self.b_end <= m;
        let splits = (self.a_start, self.b_start) != (n, m) && (self.a_end, self.b_end) != (0, 0);
        (inside && splits).then_some(Snake {
            a_start: self.a_start as usize,
            b_start: self.b_start as usize,
            a_end: self.a_end as usize,
            b_end: self.b_end as usize,
        })
    }
}

// ---------------------------------------------------------------------------
// Second pass: words and grapheme clusters

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TokenClass {
    Word,
    Space,
    Other,
}

fn token_class(grapheme: &str) -> TokenClass {
    match grapheme.chars().next() {
        Some(c) if c.is_alphanumeric() || c == '_' => TokenClass::Word,
        Some(c) if c.is_whitespace() => TokenClass::Space,
        _ => TokenClass::Other,
    }
}

/// Splits a line into words, runs of whitespace and single other grapheme
/// clusters, as byte ranges. Whitespace that does not count is left out.
fn tokens(line: &str, whitespace: Whitespace) -> Vec<Range<usize>> {
    let line = match whitespace {
        Whitespace::Significant => line,
        Whitespace::IgnoreTrailing | Whitespace::IgnoreAll => line.trim_end(),
    };
    let mut tokens: Vec<(Range<usize>, TokenClass)> = Vec::new();
    for (start, grapheme) in line.grapheme_indices(true) {
        let class = token_class(grapheme);
        let end = start + grapheme.len();
        match tokens.last_mut() {
            Some((range, last)) if *last == class && class != TokenClass::Other => {
                range.end = end;
            }
            _ => tokens.push((start..end, class)),
        }
    }
    tokens
        .into_iter()
        .filter(|(_, class)| !(whitespace == Whitespace::IgnoreAll && *class == TokenClass::Space))
        .map(|(range, _)| range)
        .collect()
}

/// Byte ranges of the grapheme clusters inside the given tokens.
fn graphemes(line: &str, tokens: &[Range<usize>]) -> Vec<Range<usize>> {
    tokens
        .iter()
        .flat_map(|token| {
            line[token.clone()]
                .grapheme_indices(true)
                .map(move |(start, grapheme)| {
                    token.start + start..token.start + start + grapheme.len()
                })
        })
        .collect()
}

/// Compares changed tokens grapheme by grapheme and records the changed
/// graphemes. Returns false and records nothing if the tokens have too little
/// in common for this to help the reader (or the work limit is reached); the
/// caller then marks the whole tokens.
fn narrow_to_graphemes(
    (a, tokens_a): (&str, &[Range<usize>]),
    (b, tokens_b): (&str, &[Range<usize>]),
    options: &DiffOptions,
    budget: &mut Budget,
    result: &mut InlineDiff,
) -> bool {
    let graphemes_a = graphemes(a, tokens_a);
    let graphemes_b = graphemes(b, tokens_b);
    let mut interner = Interner::default();
    let ids_a = intern_texts(a, &graphemes_a, options.ignore_case, &mut interner);
    let ids_b = intern_texts(b, &graphemes_b, options.ignore_case, &mut interner);
    let Ok(changes) = compare_ids(&ids_a, &ids_b, interner.len(), budget) else {
        return false;
    };
    let common = changes.a.iter().filter(|&&changed| !changed).count();
    // Below half in common, single letters in common are mostly chance
    // ("alpha" against "delta"); whole words read better then.
    if !changes.exact || common * 2 < graphemes_a.len().max(graphemes_b.len()) {
        return false;
    }
    for (range, &changed) in graphemes_a.into_iter().zip(&changes.a) {
        if changed {
            push_range(&mut result.a, range);
        }
    }
    for (range, &changed) in graphemes_b.into_iter().zip(&changes.b) {
        if changed {
            push_range(&mut result.b, range);
        }
    }
    true
}

/// Appends a range, merging it with the last one if they touch.
fn push_range(ranges: &mut Vec<Range<usize>>, range: Range<usize>) {
    if let Some(last) = ranges.last_mut()
        && last.end == range.start
    {
        last.end = range.end;
        return;
    }
    ranges.push(range);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts<'l>(line: &'l str, ranges: &[Range<usize>]) -> Vec<&'l str> {
        ranges.iter().map(|range| &line[range.clone()]).collect()
    }

    #[test]
    fn tokens_are_words_whitespace_runs_and_single_other_graphemes() {
        let line = "let größe_2 = f(x);  ";
        assert_eq!(
            texts(line, &tokens(line, Whitespace::Significant)),
            [
                "let",
                " ",
                "größe_2",
                " ",
                "=",
                " ",
                "f",
                "(",
                "x",
                ")",
                ";",
                "  "
            ]
        );
    }

    #[test]
    fn tokens_keep_combining_marks_and_emoji_modifiers_whole() {
        let line = "cafe\u{301} 👋🏽!";
        assert_eq!(
            texts(line, &tokens(line, Whitespace::Significant)),
            ["cafe\u{301}", " ", "👋🏽", "!"]
        );
    }

    #[test]
    fn tokens_leave_out_trailing_whitespace_when_it_does_not_count() {
        let line = " a  b ";
        assert_eq!(
            texts(line, &tokens(line, Whitespace::IgnoreTrailing)),
            [" ", "a", "  ", "b"]
        );
    }

    #[test]
    fn tokens_leave_out_all_whitespace_when_none_counts() {
        let line = " a  b ";
        assert_eq!(
            texts(line, &tokens(line, Whitespace::IgnoreAll)),
            ["a", "b"]
        );
    }

    #[test]
    fn hash_differs_for_lines_that_differ_only_in_padding() {
        assert_ne!(hash_bytes(b"a"), hash_bytes(b"a\0"));
    }

    #[test]
    fn budget_reports_an_expired_deadline_on_the_first_booking() {
        let mut budget = Budget::new(None, Some(Instant::now()), u64::MAX);
        assert_eq!(budget.spend(1), Ok(false));
    }

    #[test]
    fn budget_stops_at_the_work_limit() {
        let mut budget = Budget::new(None, None, 10);
        assert_eq!(budget.spend(9), Ok(true));
        assert_eq!(budget.spend(1), Ok(false));
        assert_eq!(budget.spend(0), Ok(false));
    }
}
