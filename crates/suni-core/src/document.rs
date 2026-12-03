//! The document: text, encoding, line endings, selections and history.

use std::borrow::Cow;
use std::path::PathBuf;

use ropey::{Rope, RopeSlice};

use crate::command::{Command, Motion};
use crate::encoding::{self, Detection, EncodingInfo};
use crate::grapheme::{next_boundary, prev_boundary};
use crate::history::{Edit, EditKind, Entry, History};
use crate::line_ending::{LineEnding, LineEndingStats};
use crate::selection::{Selection, Selections};

/// Result of loading bytes or a file.
// Returned once per opened file and unpacked right away, so the size difference
// between the variants does not matter.
#[allow(clippy::large_enum_variant)]
#[derive(Debug)]
pub enum Loaded {
    Text(Document),
    /// The file looks binary and was not loaded.
    Binary {
        len: u64,
    },
}

/// One line as the user interface needs it: text without the line ending.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line<'a> {
    pub text: Cow<'a, str>,
    /// `None` for the last line.
    pub ending: Option<LineEnding>,
}

/// An open text document.
#[derive(Debug)]
pub struct Document {
    pub(crate) text: Rope,
    pub(crate) encoding: EncodingInfo,
    had_decode_errors: bool,
    line_ending: LineEnding,
    line_ending_stats: LineEndingStats,
    selections: Selections,
    history: History,
    tab_width: usize,
    /// Identifies the text state; equal states mean equal text.
    pub(crate) state: u64,
    pub(crate) saved_state: u64,
    next_state: u64,
    revision: u64,
    text_revision: u64,
    pub(crate) path: Option<PathBuf>,
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

impl Document {
    /// An empty, unsaved document (UTF-8, native line ending).
    pub fn new() -> Self {
        Self::from_text(Rope::new(), EncodingInfo::NEW, false)
    }

    /// An empty document for a file that does not exist yet. Saving creates it.
    pub fn new_file(path: &std::path::Path) -> Self {
        let mut document = Self::new();
        document.path = Some(path.to_path_buf());
        document
    }

    /// Detects encoding and binary content, then decodes.
    pub fn from_bytes(bytes: &[u8]) -> Loaded {
        match encoding::detect(bytes) {
            Detection::Binary => Loaded::Binary {
                len: bytes.len() as u64,
            },
            Detection::Text(info) => {
                let decoded = encoding::decode(bytes, info);
                let text = Rope::from_str(&decoded.text);
                Loaded::Text(Self::from_text(text, info, decoded.had_errors))
            }
        }
    }

    fn from_text(text: Rope, encoding: EncodingInfo, had_decode_errors: bool) -> Self {
        let line_ending_stats = LineEndingStats::scan(text.chunks());
        Self {
            text,
            encoding,
            had_decode_errors,
            line_ending: line_ending_stats.dominant().unwrap_or(LineEnding::native()),
            line_ending_stats,
            selections: Selections::single(Selection::cursor(0)),
            history: History::default(),
            tab_width: 4,
            state: 0,
            saved_state: 0,
            next_state: 1,
            revision: 0,
            text_revision: 0,
            path: None,
        }
    }

    pub fn path(&self) -> Option<&std::path::Path> {
        self.path.as_deref()
    }

    pub fn encoding(&self) -> EncodingInfo {
        self.encoding
    }

    /// Bytes were invalid in the detected encoding and replaced with U+FFFD.
    pub fn had_decode_errors(&self) -> bool {
        self.had_decode_errors
    }

    /// The line ending new lines get: the most frequent one in the file.
    pub fn line_ending(&self) -> LineEnding {
        self.line_ending
    }

    /// Line endings found when the document was loaded.
    pub fn line_ending_stats(&self) -> LineEndingStats {
        self.line_ending_stats
    }

    pub fn tab_width(&self) -> usize {
        self.tab_width
    }

    /// Unsaved changes: the text differs from the last saved (or loaded) state.
    pub fn is_dirty(&self) -> bool {
        self.state != self.saved_state
    }

    /// Changes whenever text or selections change.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Changes whenever the text changes.
    pub fn text_revision(&self) -> u64 {
        self.text_revision
    }

    pub fn len_lines(&self) -> usize {
        self.text.len_lines()
    }

    pub fn len_chars(&self) -> usize {
        self.text.len_chars()
    }

    /// The whole text. Meant for tests and small documents.
    pub fn contents(&self) -> String {
        self.text.to_string()
    }

    /// One line without its line ending.
    pub fn line(&self, index: usize) -> Line<'_> {
        line_of(self.text.line(index))
    }

    /// The lines `start..start + count` (fewer at the end of the document).
    /// Only these lines are touched, whatever the size of the document.
    pub fn lines(&self, start: usize, count: usize) -> impl Iterator<Item = Line<'_>> {
        let start = start.min(self.len_lines());
        self.text.lines_at(start).take(count).map(line_of)
    }

    pub fn selections(&self) -> &Selections {
        &self.selections
    }

    /// Replaces all selections (multi-cursor features, tests).
    pub fn set_selections(&mut self, selections: Vec<Selection>) {
        let len = self.len_chars();
        let clamped = selections
            .into_iter()
            .map(|s| Selection {
                anchor: s.anchor.min(len),
                head: s.head.min(len),
                goal_column: s.goal_column,
            })
            .collect();
        self.selections = Selections::new(clamped);
        self.history.seal();
        self.revision += 1;
    }

    /// Line and character column of a char index.
    pub fn char_to_line_col(&self, char_idx: usize) -> (usize, usize) {
        let line = self.text.char_to_line(char_idx);
        (line, char_idx - self.text.line_to_char(line))
    }

    /// Line and character column of the primary cursor.
    pub fn cursor_line_col(&self) -> (usize, usize) {
        self.char_to_line_col(self.selections.primary().head)
    }

    /// Runs a command. Returns whether text or selections changed.
    pub fn apply(&mut self, command: Command) -> bool {
        let changed = match command {
            Command::InsertText(text) => {
                let ends_with_whitespace = text.ends_with(char::is_whitespace);
                self.replace_each(EditKind::Typing, ends_with_whitespace, |_, selection| {
                    (selection.start(), selection.end(), text.clone())
                })
            }
            Command::Newline => {
                let eol = self.line_ending.as_str();
                self.replace_each(EditKind::Other, true, |document, selection| {
                    let indent = document.indentation_before(selection.start());
                    (selection.start(), selection.end(), format!("{eol}{indent}"))
                })
            }
            Command::Tab => self.replace_each(EditKind::Typing, true, |_, selection| {
                (selection.start(), selection.end(), "\t".to_string())
            }),
            Command::Backspace => {
                self.replace_each(EditKind::Deleting, false, |document, selection| {
                    if selection.is_empty() {
                        let slice = document.text.slice(..);
                        (
                            prev_boundary(&slice, selection.head),
                            selection.head,
                            String::new(),
                        )
                    } else {
                        (selection.start(), selection.end(), String::new())
                    }
                })
            }
            Command::Delete => {
                self.replace_each(EditKind::Deleting, false, |document, selection| {
                    if selection.is_empty() {
                        let slice = document.text.slice(..);
                        (
                            selection.head,
                            next_boundary(&slice, selection.head),
                            String::new(),
                        )
                    } else {
                        (selection.start(), selection.end(), String::new())
                    }
                })
            }
            Command::Move { motion, extend } => self.move_cursors(motion, extend),
            Command::PlaceCursor {
                line,
                column,
                extend,
            } => self.place_cursor(line, column, extend),
            Command::Undo => self.undo(),
            Command::Redo => self.redo(),
        };
        if changed {
            self.revision += 1;
        }
        changed
    }

    /// Leading whitespace of the line containing `char_idx`, up to `char_idx`.
    fn indentation_before(&self, char_idx: usize) -> String {
        let line_start = self.text.line_to_char(self.text.char_to_line(char_idx));
        self.text
            .slice(line_start..char_idx)
            .chars()
            .take_while(|ch| *ch == ' ' || *ch == '\t')
            .collect()
    }

    /// Replaces a range per selection (computed on the current text) in one
    /// transaction. Afterwards every cursor sits behind its inserted text.
    fn replace_each(
        &mut self,
        kind: EditKind,
        ends_with_whitespace: bool,
        change_for: impl Fn(&Self, &Selection) -> (usize, usize, String),
    ) -> bool {
        let changes: Vec<_> = self
            .selections
            .iter()
            .map(|selection| change_for(self, selection))
            .collect();

        let before = self.selections.clone();
        let mut edits = Vec::new();
        let mut cursors = Vec::with_capacity(changes.len());
        let mut delta: isize = 0;
        let mut previous_end = 0;
        for (start, end, inserted) in changes {
            // Selections are sorted; clamp so neighbouring changes never overlap.
            let start = start.max(previous_end);
            let end = end.max(start);
            previous_end = end;
            let at = start.saturating_add_signed(delta);
            let removed_len = end - start;
            let inserted_len = inserted.chars().count();
            if removed_len > 0 || inserted_len > 0 {
                let removed = self.text.slice(at..at + removed_len).to_string();
                self.text.remove(at..at + removed_len);
                self.text.insert(at, &inserted);
                edits.push(Edit {
                    at,
                    removed,
                    inserted,
                });
            }
            cursors.push(Selection::cursor(at + inserted_len));
            delta += inserted_len as isize - removed_len as isize;
        }

        self.selections = Selections::with_primary(cursors, before.primary_index());
        if edits.is_empty() {
            return self.selections != before;
        }
        let state_before = self.state;
        self.state = self.next_state;
        self.next_state += 1;
        self.text_revision += 1;
        self.history.record(Entry {
            edits,
            before,
            after: self.selections.clone(),
            state_before,
            state_after: self.state,
            kind,
            ends_with_whitespace,
            sealed: false,
        });
        true
    }

    fn undo(&mut self) -> bool {
        let Some(entry) = self.history.pop_undo() else {
            return false;
        };
        for edit in entry.edits.iter().rev() {
            let inserted_len = edit.inserted.chars().count();
            self.text.remove(edit.at..edit.at + inserted_len);
            self.text.insert(edit.at, &edit.removed);
        }
        self.selections = entry.before.clone();
        self.state = entry.state_before;
        self.text_revision += 1;
        self.history.push_redo(entry);
        true
    }

    fn redo(&mut self) -> bool {
        let Some(entry) = self.history.pop_redo() else {
            return false;
        };
        for edit in &entry.edits {
            let removed_len = edit.removed.chars().count();
            self.text.remove(edit.at..edit.at + removed_len);
            self.text.insert(edit.at, &edit.inserted);
        }
        self.selections = entry.after.clone();
        self.state = entry.state_after;
        self.text_revision += 1;
        self.history.push_undo(entry);
        true
    }

    fn place_cursor(&mut self, line: usize, column: usize, extend: bool) -> bool {
        let line = line.min(self.len_lines() - 1);
        let line_start = self.text.line_to_char(line);
        let position = line_start + column.min(self.line_content_len(line));
        let primary = *self.selections.primary();
        let selection = Selection {
            anchor: if extend { primary.anchor } else { position },
            head: position,
            goal_column: None,
        };
        let before = self.selections.clone();
        self.selections = Selections::single(selection);
        self.history.seal();
        self.selections != before
    }

    fn move_cursors(&mut self, motion: Motion, extend: bool) -> bool {
        let before = self.selections.clone();
        self.selections = before.map(|selection| self.moved(*selection, motion, extend));
        self.history.seal();
        self.selections != before
    }

    fn moved(&self, selection: Selection, motion: Motion, extend: bool) -> Selection {
        let slice = self.text.slice(..);
        let collapse = !extend && !selection.is_empty();
        let (head, goal_column) = match motion {
            Motion::Left if collapse => (selection.start(), None),
            Motion::Right if collapse => (selection.end(), None),
            Motion::Left => (prev_boundary(&slice, selection.head), None),
            Motion::Right => (next_boundary(&slice, selection.head), None),
            Motion::Up => self.vertical(selection, -1),
            Motion::Down => self.vertical(selection, 1),
            Motion::PageUp(lines) => self.vertical(selection, -(lines.max(1) as isize)),
            Motion::PageDown(lines) => self.vertical(selection, lines.max(1) as isize),
            Motion::LineStart => {
                let line = self.text.char_to_line(selection.head);
                let line_start = self.text.line_to_char(line);
                let first_non_blank = line_start
                    + self
                        .text
                        .line(line)
                        .chars()
                        .take(self.line_content_len(line))
                        .take_while(|ch| ch.is_whitespace())
                        .count();
                let head = if selection.head == first_non_blank {
                    line_start
                } else {
                    first_non_blank
                };
                (head, None)
            }
            Motion::LineEnd => {
                let line = self.text.char_to_line(selection.head);
                (
                    self.text.line_to_char(line) + self.line_content_len(line),
                    None,
                )
            }
            Motion::DocumentStart => (0, None),
            Motion::DocumentEnd => (self.len_chars(), None),
        };
        Selection {
            anchor: if extend { selection.anchor } else { head },
            head,
            goal_column,
        }
    }

    /// Moves `lines` lines up (negative) or down, keeping the visual column.
    fn vertical(&self, selection: Selection, lines: isize) -> (usize, Option<usize>) {
        let line = self.text.char_to_line(selection.head);
        let goal = selection
            .goal_column
            .unwrap_or_else(|| self.visual_column(line, selection.head));
        let last_line = self.len_lines() - 1;
        let target = line.saturating_add_signed(lines);
        if lines < 0 && line == 0 {
            return (0, None);
        }
        if lines > 0 && line == last_line {
            return (self.len_chars(), None);
        }
        let target = target.min(last_line);
        (self.char_at_visual_column(target, goal), Some(goal))
    }

    /// Visual column of `char_idx` in `line`: tabs reach the next tab stop,
    /// every other grapheme cluster counts one.
    fn visual_column(&self, line: usize, char_idx: usize) -> usize {
        let slice = self.text.slice(..);
        let mut position = self.text.line_to_char(line);
        let mut column = 0;
        while position < char_idx {
            column = self.advance(column, slice.char(position));
            position = next_boundary(&slice, position);
        }
        column
    }

    fn char_at_visual_column(&self, line: usize, goal: usize) -> usize {
        let slice = self.text.slice(..);
        let line_start = self.text.line_to_char(line);
        let line_end = line_start + self.line_content_len(line);
        let mut position = line_start;
        let mut column = 0;
        while position < line_end {
            let next_column = self.advance(column, slice.char(position));
            if next_column > goal {
                break;
            }
            column = next_column;
            position = next_boundary(&slice, position);
        }
        position.min(line_end)
    }

    fn advance(&self, column: usize, ch: char) -> usize {
        if ch == '\t' {
            (column / self.tab_width + 1) * self.tab_width
        } else {
            column + 1
        }
    }

    /// Length of a line in chars without its line ending.
    fn line_content_len(&self, line: usize) -> usize {
        let slice = self.text.line(line);
        slice.len_chars() - ending_of(&slice).map_or(0, |ending| ending.as_str().len())
    }
}

fn ending_of(line: &RopeSlice) -> Option<LineEnding> {
    let len = line.len_chars();
    match (
        len.checked_sub(2).map(|i| line.char(i)),
        len.checked_sub(1).map(|i| line.char(i)),
    ) {
        (Some('\r'), Some('\n')) => Some(LineEnding::CrLf),
        (_, Some('\n')) => Some(LineEnding::Lf),
        (_, Some('\r')) => Some(LineEnding::Cr),
        _ => None,
    }
}

fn line_of(slice: RopeSlice<'_>) -> Line<'_> {
    let ending = ending_of(&slice);
    let content = slice.slice(..slice.len_chars() - ending.map_or(0, |e| e.as_str().len()));
    Line {
        text: content.into(),
        ending,
    }
}
