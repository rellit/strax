//! Changes to bytes that are too many to copy, such as a file of 100 MB in
//! the hex view: the bytes stay where they are (the base, read on demand),
//! and the edits say which pieces of the base and which new bytes make up
//! the sequence now (a piece table). Overwriting, inserting and deleting
//! cost as much as the number of pieces, never as much as the file.
//!
//! [`ByteHistory`] adds undo and redo. Each step keeps only the pieces its
//! change removed, so a long editing session does not keep a copy of the
//! piece table per keystroke.

use std::io::{self, Write};
use std::ops::Range;
use std::sync::Arc;

/// New bytes up to this many are copied together when they meet, so that
/// typing byte after byte keeps one piece instead of one per keystroke.
const JOIN_LIMIT: usize = 256;
/// Bytes of the base copied at a time when the edited bytes are written.
const COPY_CHUNK: usize = 64 * 1024;

/// The bytes after editing: pieces of the base and new bytes, in order.
/// Cloning is cheap: new bytes are shared, not copied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ByteEdits {
    pieces: Vec<Piece>,
    len: u64,
}

/// A run of bytes of the edited sequence.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Piece {
    /// `len` bytes of the base from `start` on.
    Base { start: u64, len: u64 },
    /// `len` bytes of `data` from `start` on.
    New {
        data: Arc<[u8]>,
        start: usize,
        len: usize,
    },
}

impl Piece {
    fn new(bytes: &[u8]) -> Option<Self> {
        (!bytes.is_empty()).then(|| Self::New {
            data: Arc::from(bytes),
            start: 0,
            len: bytes.len(),
        })
    }

    fn len(&self) -> u64 {
        match self {
            Self::Base { len, .. } => *len,
            Self::New { len, .. } => *len as u64,
        }
    }

    /// The piece cut to `range`, which lies within it.
    fn slice(&self, range: Range<u64>) -> Self {
        let length = range.end - range.start;
        match self {
            Self::Base { start, .. } => Self::Base {
                start: start + range.start,
                len: length,
            },
            // Within a piece of new bytes, which are in memory.
            Self::New { data, start, .. } => Self::New {
                data: Arc::clone(data),
                start: start + range.start as usize,
                len: length as usize,
            },
        }
    }

    /// `self` and `next` as one piece, if they continue each other or are
    /// new bytes few enough to copy.
    fn joined(&self, next: &Self) -> Option<Self> {
        match (self, next) {
            (
                Self::Base { start, len },
                Self::Base {
                    start: next_start,
                    len: next_len,
                },
            ) if start + len == *next_start => Some(Self::Base {
                start: *start,
                len: len + next_len,
            }),
            (
                Self::New { data, start, len },
                Self::New {
                    data: next_data,
                    start: next_start,
                    len: next_len,
                },
            ) => {
                if Arc::ptr_eq(data, next_data) && start + len == *next_start {
                    return Some(Self::New {
                        data: Arc::clone(data),
                        start: *start,
                        len: len + next_len,
                    });
                }
                if len + next_len > JOIN_LIMIT {
                    return None;
                }
                let mut bytes = data[*start..start + len].to_vec();
                bytes.extend_from_slice(&next_data[*next_start..next_start + next_len]);
                Self::new(&bytes)
            }
            _ => None,
        }
    }
}

impl ByteEdits {
    /// A base of `len` bytes, unchanged.
    pub fn new(len: u64) -> Self {
        let pieces = if len == 0 {
            Vec::new()
        } else {
            vec![Piece::Base { start: 0, len }]
        };
        Self { pieces, len }
    }

    /// How many bytes there are now.
    pub fn len(&self) -> u64 {
        self.len
    }

    /// Whether there are no bytes.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Replaces the bytes in `range` with `bytes`. A range reaching past the
    /// end ends there; one starting past the end starts there, so writing
    /// at the end appends.
    pub fn replace(&mut self, range: Range<u64>, bytes: &[u8]) {
        self.splice(range, Piece::new(bytes).into_iter().collect());
    }

    /// Writes `bytes` over the bytes from `offset` on; past the end they
    /// are appended.
    pub fn overwrite(&mut self, offset: u64, bytes: &[u8]) {
        self.replace(offset..offset.saturating_add(bytes.len() as u64), bytes);
    }

    /// Inserts `bytes` before the byte at `offset`.
    pub fn insert(&mut self, offset: u64, bytes: &[u8]) {
        self.replace(offset..offset, bytes);
    }

    /// Removes the bytes in `range`.
    pub fn delete(&mut self, range: Range<u64>) {
        self.replace(range, &[]);
    }

    /// Puts `pieces` in place of the bytes in `range` (clamped as in
    /// [`ByteEdits::replace`]) and returns the pieces that were there, and
    /// where the range started.
    fn splice(&mut self, range: Range<u64>, pieces: Vec<Piece>) -> (u64, Vec<Piece>) {
        let start = range.start.min(self.len);
        let end = range.end.clamp(start, self.len);
        let mut before = Vec::with_capacity(self.pieces.len() + pieces.len() + 2);
        let mut removed = Vec::new();
        let mut after = Vec::new();
        let mut position = 0;
        for piece in self.pieces.drain(..) {
            let piece_end = position + piece.len();
            if piece_end <= start {
                before.push(piece);
            } else if position >= end && (position > start || end > start) {
                after.push(piece);
            } else {
                // The piece overlaps the range, or the range is empty and
                // falls inside it.
                if position < start {
                    before.push(piece.slice(0..start - position));
                }
                let inner = start.max(position) - position..end.min(piece_end) - position;
                if inner.start < inner.end {
                    removed.push(piece.slice(inner));
                }
                if piece_end > end {
                    after.push(piece.slice(end.max(position) - position..piece_end - position));
                }
            }
            position = piece_end;
        }
        let inserted: u64 = pieces.iter().map(Piece::len).sum();
        self.len = self.len - (end - start) + inserted;
        before.extend(pieces);
        before.extend(after);
        self.pieces = join(before);
        (start, removed)
    }

    /// Fills `buffer` with the bytes from `offset` on and returns how many
    /// it filled: fewer at the end, none from the end on. Bytes of the base
    /// come from `read_base(offset, buffer)`, which fills its buffer as far
    /// as the base reaches; a base shorter than it was ends the reading
    /// there.
    pub fn read_at<E>(
        &self,
        offset: u64,
        buffer: &mut [u8],
        mut read_base: impl FnMut(u64, &mut [u8]) -> Result<usize, E>,
    ) -> Result<usize, E> {
        let mut filled = 0;
        let mut position = 0;
        for piece in &self.pieces {
            let piece_end = position + piece.len();
            let wanted = offset + filled as u64;
            if filled == buffer.len() {
                break;
            }
            if piece_end <= wanted {
                position = piece_end;
                continue;
            }
            let skip = wanted - position;
            let count = (piece.len() - skip).min((buffer.len() - filled) as u64) as usize;
            let target = &mut buffer[filled..filled + count];
            match piece {
                Piece::Base { start, .. } => {
                    let read = read_base(start + skip, target)?;
                    filled += read;
                    if read < count {
                        return Ok(filled);
                    }
                }
                Piece::New { data, start, .. } => {
                    let from = start + skip as usize;
                    target.copy_from_slice(&data[from..from + count]);
                    filled += count;
                }
            }
            position = piece_end;
        }
        Ok(filled)
    }

    /// Writes all bytes to `out`, those of the base read through
    /// `read_base` as in [`ByteEdits::read_at`]. A base shorter than it
    /// was is an error: the output would be cut short.
    pub fn write_to(
        &self,
        out: &mut impl Write,
        mut read_base: impl FnMut(u64, &mut [u8]) -> io::Result<usize>,
    ) -> io::Result<()> {
        let mut chunk = Vec::new();
        for piece in &self.pieces {
            match piece {
                Piece::New { data, start, len } => out.write_all(&data[*start..start + len])?,
                Piece::Base { start, len } => {
                    let mut done = 0;
                    while done < *len {
                        let count = (len - done).min(COPY_CHUNK as u64) as usize;
                        chunk.resize(count, 0);
                        if read_base(start + done, &mut chunk)? < count {
                            return Err(io::Error::new(
                                io::ErrorKind::UnexpectedEof,
                                "the file became shorter while it was edited",
                            ));
                        }
                        out.write_all(&chunk)?;
                        done += count as u64;
                    }
                }
            }
        }
        Ok(())
    }
}

/// Joins neighbouring pieces where [`Piece::joined`] can.
fn join(pieces: Vec<Piece>) -> Vec<Piece> {
    let mut joined: Vec<Piece> = Vec::with_capacity(pieces.len());
    for piece in pieces {
        if let Some(last) = joined.last_mut()
            && let Some(both) = last.joined(&piece)
        {
            *last = both;
            continue;
        }
        joined.push(piece);
    }
    joined
}

/// [`ByteEdits`] with undo and redo, and whether they differ from what was
/// saved.
#[derive(Debug, Clone)]
pub struct ByteHistory {
    edits: ByteEdits,
    undo: Vec<Step>,
    redo: Vec<Step>,
    /// Names the current state; every change gets a new one.
    state: u64,
    next_state: u64,
    /// The state that was saved (or opened).
    saved: u64,
}

/// How to take a change back: put `removed` in place of the `inserted`
/// bytes from `at` on.
#[derive(Debug, Clone)]
struct Step {
    at: u64,
    inserted: u64,
    removed: Vec<Piece>,
    /// The state before the change.
    state: u64,
}

impl ByteHistory {
    /// A base of `len` bytes as saved, nothing to undo.
    pub fn new(len: u64) -> Self {
        Self {
            edits: ByteEdits::new(len),
            undo: Vec::new(),
            redo: Vec::new(),
            state: 0,
            next_state: 1,
            saved: 0,
        }
    }

    /// The bytes now.
    pub fn edits(&self) -> &ByteEdits {
        &self.edits
    }

    /// How many bytes there are now.
    pub fn len(&self) -> u64 {
        self.edits.len()
    }

    /// Whether there are no bytes.
    pub fn is_empty(&self) -> bool {
        self.edits.is_empty()
    }

    /// Replaces the bytes in `range` with `bytes` (see
    /// [`ByteEdits::replace`]) as one undo step. A change that changes
    /// nothing (an empty range and no bytes) is not recorded.
    pub fn replace(&mut self, range: Range<u64>, bytes: &[u8]) {
        if range.start >= range.end.min(self.len()) && bytes.is_empty() {
            return;
        }
        let state = self.state;
        let (at, removed) = self
            .edits
            .splice(range, Piece::new(bytes).into_iter().collect());
        self.undo.push(Step {
            at,
            inserted: bytes.len() as u64,
            removed,
            state,
        });
        self.redo.clear();
        self.state = self.next_state;
        self.next_state += 1;
    }

    /// Takes the last change back; returns where it was.
    pub fn undo(&mut self) -> Option<u64> {
        let step = self.undo.pop()?;
        let redo = self.reverse(step);
        let at = redo.at;
        self.redo.push(redo);
        Some(at)
    }

    /// Does the last change taken back again; returns where it is.
    pub fn redo(&mut self) -> Option<u64> {
        let step = self.redo.pop()?;
        let undo = self.reverse(step);
        let at = undo.at;
        self.undo.push(undo);
        Some(at)
    }

    /// Applies `step` and returns the step that reverses it.
    fn reverse(&mut self, step: Step) -> Step {
        let inserted = step.removed.iter().map(Piece::len).sum();
        let (at, removed) = self
            .edits
            .splice(step.at..step.at + step.inserted, step.removed);
        let reverse = Step {
            at,
            inserted,
            removed,
            state: self.state,
        };
        self.state = step.state;
        reverse
    }

    /// Whether there is a change to take back.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Whether there is a change taken back to do again.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Whether the bytes differ from those saved or opened.
    pub fn is_dirty(&self) -> bool {
        self.state != self.saved
    }
}

#[cfg(test)]
mod tests {
    use std::convert::Infallible;

    use super::*;

    const BASE: &[u8] = b"0123456789";

    /// All bytes of `edits` over `base`.
    fn bytes_over(edits: &ByteEdits, base: &[u8]) -> Vec<u8> {
        let mut buffer = vec![0; edits.len() as usize];
        let filled = edits
            .read_at(0, &mut buffer, |offset, target| {
                Ok::<_, Infallible>(read_slice(base, offset, target))
            })
            .expect("no error");
        buffer.truncate(filled);
        buffer
    }

    fn read_slice(base: &[u8], offset: u64, target: &mut [u8]) -> usize {
        let start = (offset as usize).min(base.len());
        let count = target.len().min(base.len() - start);
        target[..count].copy_from_slice(&base[start..start + count]);
        count
    }

    fn bytes(edits: &ByteEdits) -> Vec<u8> {
        bytes_over(edits, BASE)
    }

    fn edits() -> ByteEdits {
        ByteEdits::new(BASE.len() as u64)
    }

    #[test]
    fn unedited_bytes_are_the_base() {
        assert_eq!(bytes(&edits()), BASE);
        assert_eq!(edits().len(), 10);
    }

    #[test]
    fn overwriting_keeps_the_length() {
        let mut edits = edits();
        edits.overwrite(3, b"ab");
        assert_eq!(bytes(&edits), b"012ab56789");
        assert_eq!(edits.len(), 10);
    }

    #[test]
    fn overwriting_past_the_end_appends() {
        let mut edits = edits();
        edits.overwrite(9, b"xyz");
        assert_eq!(bytes(&edits), b"012345678xyz");
        edits.overwrite(100, b"!");
        assert_eq!(bytes(&edits), b"012345678xyz!");
    }

    #[test]
    fn inserting_moves_the_rest_back() {
        let mut edits = edits();
        edits.insert(0, b"<");
        edits.insert(5, b"-");
        edits.insert(12, b">");
        assert_eq!(bytes(&edits), b"<0123-456789>");
    }

    #[test]
    fn deleting_moves_the_rest_forward() {
        let mut edits = edits();
        edits.delete(2..5);
        assert_eq!(bytes(&edits), b"0156789");
        edits.delete(5..100);
        assert_eq!(bytes(&edits), b"01567");
    }

    #[test]
    fn edits_across_pieces_cut_them_where_needed() {
        let mut edits = edits();
        edits.overwrite(2, b"aa");
        edits.insert(7, b"bb");
        edits.replace(3..8, b"X");
        // 01aa456bb789 with a456b replaced.
        assert_eq!(bytes(&edits), b"01aXb789");
    }

    #[test]
    fn an_empty_base_can_be_written() {
        let mut edits = ByteEdits::new(0);
        assert_eq!(bytes(&edits), b"");
        edits.overwrite(0, b"a");
        edits.insert(0, b"b");
        assert_eq!(bytes_over(&edits, b""), b"ba");
    }

    #[test]
    fn reading_starts_anywhere_and_stops_at_the_end() {
        let mut edits = edits();
        edits.insert(4, b"__");
        let mut buffer = [0; 5];
        let read = |edits: &ByteEdits, offset, buffer: &mut [u8]| {
            edits
                .read_at(offset, buffer, |at, target| {
                    Ok::<_, Infallible>(read_slice(BASE, at, target))
                })
                .expect("no error")
        };
        assert_eq!(read(&edits, 3, &mut buffer), 5);
        assert_eq!(&buffer, b"3__45");
        assert_eq!(read(&edits, 9, &mut buffer), 3);
        assert_eq!(&buffer[..3], b"789");
        assert_eq!(read(&edits, 12, &mut buffer), 0);
    }

    #[test]
    fn a_base_that_became_shorter_ends_the_reading() {
        let edits = edits();
        let mut buffer = [0; 10];
        let read = edits
            .read_at(0, &mut buffer, |offset, target| {
                Ok::<_, Infallible>(read_slice(b"0123", offset, target))
            })
            .expect("no error");
        assert_eq!(read, 4);
    }

    #[test]
    fn typing_byte_after_byte_keeps_few_pieces() {
        let mut edits = edits();
        for (index, byte) in b"abcdefgh".iter().enumerate() {
            edits.overwrite(index as u64 + 1, &[*byte]);
        }
        assert_eq!(bytes(&edits), b"0abcdefgh9");
        assert_eq!(edits.pieces.len(), 3, "{:?}", edits.pieces);
    }

    #[test]
    fn writing_copies_the_base_and_the_new_bytes_in_order() {
        let mut edits = edits();
        edits.overwrite(0, b"A");
        edits.insert(10, b"Z");
        let mut out = Vec::new();
        edits
            .write_to(&mut out, |offset, target| {
                Ok(read_slice(BASE, offset, target))
            })
            .expect("written");
        assert_eq!(out, b"A123456789Z");
    }

    #[test]
    fn writing_over_a_base_that_became_shorter_fails() {
        let edits = edits();
        let error = edits
            .write_to(&mut Vec::new(), |offset, target| {
                Ok(read_slice(b"01", offset, target))
            })
            .expect_err("cut short");
        assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
    }

    fn history() -> ByteHistory {
        ByteHistory::new(BASE.len() as u64)
    }

    #[test]
    fn a_change_can_be_taken_back_and_done_again() {
        let mut history = history();
        history.replace(2..4, b"xyz");
        assert_eq!(bytes(history.edits()), b"01xyz456789");
        assert_eq!(history.undo(), Some(2));
        assert_eq!(bytes(history.edits()), BASE);
        assert_eq!(history.redo(), Some(2));
        assert_eq!(bytes(history.edits()), b"01xyz456789");
    }

    #[test]
    fn many_changes_are_taken_back_in_reverse_order() {
        let mut history = history();
        history.replace(0..1, b"a");
        history.replace(5..5, b"bb");
        history.replace(8..12, b"");
        assert_eq!(bytes(history.edits()), b"a1234bb5");
        assert_eq!(history.undo(), Some(8));
        assert_eq!(bytes(history.edits()), b"a1234bb56789");
        assert_eq!(history.undo(), Some(5));
        assert_eq!(history.undo(), Some(0));
        assert_eq!(bytes(history.edits()), BASE);
        assert_eq!(history.undo(), None);
    }

    #[test]
    fn a_new_change_drops_what_could_be_done_again() {
        let mut history = history();
        history.replace(0..1, b"a");
        history.undo();
        assert!(history.can_redo());
        history.replace(1..2, b"b");
        assert!(!history.can_redo());
        assert_eq!(history.redo(), None);
    }

    #[test]
    fn the_bytes_are_dirty_until_the_changes_are_taken_back() {
        let mut history = history();
        assert!(!history.is_dirty());
        history.replace(0..1, b"a");
        assert!(history.is_dirty());
        history.undo();
        assert!(!history.is_dirty());
        history.redo();
        assert!(history.is_dirty());
    }

    #[test]
    fn a_change_that_changes_nothing_is_not_recorded() {
        let mut history = history();
        history.replace(4..4, b"");
        history.replace(20..30, b"");
        assert!(!history.can_undo());
        assert!(!history.is_dirty());
    }
}
