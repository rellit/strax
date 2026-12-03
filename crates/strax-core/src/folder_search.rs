//! Find in files: searches every text file below a folder with the search
//! engine of the editor.
//!
//! The walk applies the standard filters of the `ignore` crate: hidden files
//! and folders are skipped, `.ignore` files apply everywhere, and
//! `.gitignore`, `.git/info/exclude` and the global Git excludes apply inside
//! a Git repository, exactly as Git applies them. A `.gitignore` outside a
//! repository is not applied (`require_git` stays on): otherwise every
//! `.gitignore` in the folders above, up to a dotfiles `~/.gitignore`, would
//! hide files too, because `ignore` then no longer stops at the repository
//! root.

use std::fs::File;
use std::io::{self, Read};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use ignore::WalkBuilder;

use crate::encoding::{BINARY_SNIFF_LEN, Detection, decode, detect};
use crate::search::{Matcher, SearchError, SearchQuery};

/// Files are read and scanned in pieces of this many bytes; a cancel takes
/// effect after the current piece at the latest.
const PIECE_LEN: usize = 4 * 1024 * 1024;

/// How many bytes are read before the rest of a file: enough to recognise a
/// binary file the way [`detect`] does, see [`read_file`].
const PREFIX_LEN: usize = 2 * BINARY_SNIFF_LEN;

/// Lines up to this many chars are reported whole; longer ones are cut to an
/// excerpt of this length.
const LINE_TEXT_LIMIT: usize = 500;

/// Chars before the match an excerpt of a long line starts with, unless the
/// match is near the end of the line.
const CONTEXT_BEFORE: usize = 100;

/// A match in a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileMatch {
    /// The file: the root joined with the path below it.
    pub path: PathBuf,
    /// Line of the match start, 0-based. Lines end with LF, CR or CRLF.
    pub line: usize,
    /// Char column of the match start in its line, 0-based.
    pub column: usize,
    /// Length of the match in chars. A regex match may continue on the
    /// following lines.
    pub len: usize,
    /// The line of the match start without its line ending. A line longer
    /// than 500 chars is cut to an excerpt of 500 chars around the match.
    pub line_text: String,
    /// Char column in the line where `line_text` starts; 0 unless a long
    /// line was cut before the match.
    pub line_text_start: usize,
    /// The line goes on after `line_text` (a long line was cut).
    pub line_text_continues: bool,
}

/// What a folder search did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FolderSearchSummary {
    /// Text files searched to their end.
    pub files_searched: usize,
    /// Files skipped because they are binary (NUL bytes at the start).
    pub files_skipped_binary: usize,
    /// Files that could not be read, and folders or ignore files the walk
    /// could not read.
    pub files_skipped_unreadable: usize,
    /// Matches reported.
    pub matches: usize,
    /// The search stopped early because the cancel flag was set.
    pub cancelled: bool,
}

/// Searches every file below `root` for `query` and calls `on_match` for
/// each match, in path order (sorted by name in each folder) and in text
/// order within a file. Text files are decoded in their detected encoding
/// first; binary files are skipped.
///
/// Meant for a background thread: `cancel` is checked before each file,
/// before each match and every few megabytes of a large file; once it is
/// set, the search returns with [`FolderSearchSummary::cancelled`].
///
/// Large files are scanned in pieces of a few megabytes that end at line
/// breaks, so a regex match that spans lines is not found across such a
/// boundary, and `\A`/`\z` match at the start and end of each piece.
pub fn search_folder(
    root: &Path,
    query: &SearchQuery,
    cancel: &AtomicBool,
    mut on_match: impl FnMut(FileMatch),
) -> Result<FolderSearchSummary, SearchError> {
    let matcher = query.compile()?;
    let mut summary = FolderSearchSummary::default();
    let walk = WalkBuilder::new(root)
        .sort_by_file_name(|a, b| a.cmp(b))
        .build();
    for entry in walk {
        if cancel.load(Ordering::Relaxed) {
            summary.cancelled = true;
            break;
        }
        let Ok(entry) = entry else {
            summary.files_skipped_unreadable += 1;
            continue;
        };
        if !entry.file_type().is_some_and(|kind| kind.is_file()) {
            continue;
        }
        let outcome = search_file(entry.path(), &matcher, cancel, &mut |found| {
            summary.matches += 1;
            on_match(found);
        });
        match outcome {
            Outcome::Searched => summary.files_searched += 1,
            Outcome::Binary => summary.files_skipped_binary += 1,
            Outcome::Unreadable => summary.files_skipped_unreadable += 1,
            Outcome::Cancelled => {
                summary.cancelled = true;
                break;
            }
        }
    }
    Ok(summary)
}

/// What happened to one file.
enum Outcome {
    Searched,
    Binary,
    Unreadable,
    Cancelled,
}

fn search_file(
    path: &Path,
    matcher: &Matcher,
    cancel: &AtomicBool,
    on_match: &mut dyn FnMut(FileMatch),
) -> Outcome {
    let bytes = match read_file(path, cancel) {
        Ok(Contents::Text(bytes)) => bytes,
        Ok(Contents::Binary) => return Outcome::Binary,
        Ok(Contents::Cancelled) => return Outcome::Cancelled,
        Err(_) => return Outcome::Unreadable,
    };
    // The file may have changed since its prefix was read.
    let Detection::Text(info) = detect(&bytes) else {
        return Outcome::Binary;
    };
    let text = decode(&bytes, info).text;
    if scan(&text, path, matcher, cancel, on_match) {
        Outcome::Searched
    } else {
        Outcome::Cancelled
    }
}

/// The bytes of a file, unless it is binary or the search was cancelled.
enum Contents {
    Text(Vec<u8>),
    Binary,
    Cancelled,
}

/// Reads a file in pieces. Binary files are recognised by a prefix, so a
/// large one is not read to its end.
///
/// The prefix gives the same answer as [`detect`] on the whole file: binary
/// means NUL bytes in the first [`BINARY_SNIFF_LEN`] bytes and no UTF-16 by
/// pattern. Only the UTF-16 check looks beyond those bytes, at the length
/// (it must be even) and whether the text goes on after them (a surrogate
/// pair may be cut there). A prefix of even length that is longer than
/// that answers both the same way, except that an odd-length file may pass
/// as UTF-16 on its prefix; the whole file is checked again after reading.
fn read_file(path: &Path, cancel: &AtomicBool) -> io::Result<Contents> {
    let file = File::open(path)?;
    let len = file.metadata().map_or(0, |metadata| metadata.len());
    let len = usize::try_from(len).unwrap_or(0);
    let mut bytes = Vec::with_capacity(len.min(PREFIX_LEN));
    read_piece(&file, &mut bytes, PREFIX_LEN)?;
    // Without NUL bytes a file is never binary; text files skip the check.
    let sniff = bytes.get(..BINARY_SNIFF_LEN).unwrap_or(&bytes);
    if sniff.contains(&0) && detect(&bytes) == Detection::Binary {
        return Ok(Contents::Binary);
    }
    bytes.reserve(len.saturating_sub(bytes.len()));
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Ok(Contents::Cancelled);
        }
        if read_piece(&file, &mut bytes, PIECE_LEN)? == 0 {
            return Ok(Contents::Text(bytes));
        }
    }
}

/// Appends up to `limit` bytes; returns how many were read.
fn read_piece(file: &File, bytes: &mut Vec<u8>, limit: usize) -> io::Result<usize> {
    let limit = u64::try_from(limit).unwrap_or(u64::MAX);
    file.take(limit).read_to_end(bytes)
}

/// Reports every match in `text`, scanning it in pieces that end at line
/// breaks. Returns `false` when cancelled.
fn scan(
    text: &str,
    path: &Path,
    matcher: &Matcher,
    cancel: &AtomicBool,
    on_match: &mut dyn FnMut(FileMatch),
) -> bool {
    let mut lines = LineTracker::new(text);
    let mut start = 0;
    while start < text.len() {
        if cancel.load(Ordering::Relaxed) {
            return false;
        }
        let end = piece_end(text, start);
        // Pieces start and end next to ASCII line breaks or at the text
        // ends, which are char boundaries.
        let piece = text.get(start..end).unwrap_or_default();
        for found in matcher.find_in(piece) {
            // An empty match at the end of a piece also appears at the start
            // of the next one, which sees the text after it.
            if found.start == piece.len() && end < text.len() {
                continue;
            }
            if cancel.load(Ordering::Relaxed) {
                return false;
            }
            on_match(lines.file_match(path, start + found.start..start + found.end));
        }
        start = end;
    }
    true
}

/// Where the piece starting at `start` ends: after the first line break at
/// least [`PIECE_LEN`] bytes on (a CRLF stays whole), or at the text end.
fn piece_end(text: &str, start: usize) -> usize {
    let bytes = text.as_bytes();
    let Some(rest) = bytes.get(start + PIECE_LEN..) else {
        return bytes.len();
    };
    let Some(offset) = rest.iter().position(|&byte| matches!(byte, b'\n' | b'\r')) else {
        return bytes.len();
    };
    let at = start + PIECE_LEN + offset;
    if bytes[at] == b'\r' && bytes.get(at + 1) == Some(&b'\n') {
        at + 2
    } else {
        at + 1
    }
}

/// Line and column of positions visited in increasing order, counted from
/// the previous position instead of from the start of the text each time.
struct LineTracker<'t> {
    text: &'t str,
    /// Byte position the counts below refer to.
    position: usize,
    line: usize,
    line_start: usize,
    /// Chars from `line_start` to `position`.
    column: usize,
    /// The byte before `position` is a CR: an LF there ends no new line.
    after_cr: bool,
    /// Byte end and char length of the current line, once a match needed
    /// them.
    line_extent: Option<(usize, usize)>,
}

impl<'t> LineTracker<'t> {
    fn new(text: &'t str) -> Self {
        Self {
            text,
            position: 0,
            line: 0,
            line_start: 0,
            column: 0,
            after_cr: false,
            line_extent: None,
        }
    }

    fn file_match(&mut self, path: &Path, range: Range<usize>) -> FileMatch {
        self.advance_to(range.start);
        let (line_text, line_text_start, line_text_continues) = self.excerpt();
        FileMatch {
            path: path.to_path_buf(),
            line: self.line,
            column: self.column,
            len: self
                .text
                .get(range)
                .map_or(0, |found| found.chars().count()),
            line_text,
            line_text_start,
            line_text_continues,
        }
    }

    fn advance_to(&mut self, target: usize) {
        let Some(skipped) = self.text.as_bytes().get(self.position..target) else {
            return;
        };
        for (offset, &byte) in skipped.iter().enumerate() {
            let next = self.position + offset + 1;
            match byte {
                b'\n' if self.after_cr => {
                    self.line_start = next;
                    self.line_extent = None;
                }
                b'\r' | b'\n' => {
                    self.line += 1;
                    self.line_start = next;
                    self.column = 0;
                    self.line_extent = None;
                }
                // Each char has exactly one byte that is not 0b10xx_xxxx.
                _ if byte & 0xC0 != 0x80 => self.column += 1,
                _ => {}
            }
            self.after_cr = byte == b'\r';
        }
        self.position = target;
    }

    /// Byte end (before the line ending) and char length of the current
    /// line.
    fn line_extent(&mut self) -> (usize, usize) {
        if let Some(extent) = self.line_extent {
            return extent;
        }
        let bytes = self.text.as_bytes();
        let rest = bytes.get(self.line_start..).unwrap_or_default();
        let end = rest
            .iter()
            .position(|&byte| matches!(byte, b'\n' | b'\r'))
            .map_or(bytes.len(), |offset| self.line_start + offset);
        let len = self
            .text
            .get(self.line_start..end)
            .map_or(0, |line| line.chars().count());
        self.line_extent = Some((end, len));
        (end, len)
    }

    /// The current line, or an excerpt of [`LINE_TEXT_LIMIT`] chars around
    /// the position for a longer line; with its start column and whether
    /// the line goes on after it.
    fn excerpt(&mut self) -> (String, usize, bool) {
        let (end, len) = self.line_extent();
        if len <= LINE_TEXT_LIMIT {
            let line = self.text.get(self.line_start..end).unwrap_or_default();
            return (line.to_owned(), 0, false);
        }
        // Near the end of the line the excerpt starts earlier, so it is
        // always full. The match start is in the line or at its end, so
        // the excerpt starts at most LINE_TEXT_LIMIT chars before it; walking
        // back from it stays cheap however long the line is.
        let first = self
            .column
            .saturating_sub(CONTEXT_BEFORE)
            .min(len - LINE_TEXT_LIMIT);
        let before = self
            .text
            .get(self.line_start..self.position)
            .unwrap_or_default();
        let start = match self.column - first {
            0 => self.position,
            back => before
                .char_indices()
                .rev()
                .nth(back - 1)
                .map_or(self.line_start, |(offset, _)| self.line_start + offset),
        };
        let rest = self.text.get(start..end).unwrap_or_default();
        let excerpt: String = rest.chars().take(LINE_TEXT_LIMIT).collect();
        let continues = first + excerpt.chars().count() < len;
        (excerpt, first, continues)
    }
}
