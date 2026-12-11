//! Code folding (GOAL.md, M28). A block is the lines below a line that are
//! indented deeper than it; in Markdown, the lines below a heading up to
//! the next heading of its level or higher. Folding hides the block. Folds
//! are no part of the text, so they change neither the undo history nor
//! the saved state; a cursor that lands in a folded block unfolds it.

use std::collections::BTreeSet;
use std::ops::Range;

use ropey::RopeSlice;

use crate::document::Document;
use crate::language::Language;
use crate::selection::Selection;

impl Document {
    /// The first lines of the folded blocks, counted from 0.
    pub fn folds(&self) -> &BTreeSet<usize> {
        &self.folds
    }

    /// The last line of the block that `line` starts, if it starts one.
    /// Blank lines at the end of a block stay outside it. In Markdown a
    /// `#` line inside a code fence counts as a heading here; ask
    /// [`Document::starts_fold`] first.
    pub fn fold_end(&self, line: usize) -> Option<usize> {
        if line >= self.len_lines() {
            return None;
        }
        match self.language {
            Language::Markdown => self.heading_fold_end(line),
            _ => self.indentation_fold_end(line),
        }
    }

    /// Whether `line` starts a block. For many lines at once,
    /// [`Document::fold_starts`] is faster.
    pub fn starts_fold(&self, line: usize) -> bool {
        !self.fold_starts(line..line + 1).is_empty()
    }

    /// The lines of `lines` that start a block, in order. It looks at the
    /// next line that is not blank, not at the whole block; in Markdown it
    /// reads from the top to know the code fences.
    pub fn fold_starts(&self, lines: Range<usize>) -> Vec<usize> {
        let lines = lines.start..lines.end.min(self.len_lines());
        if lines.is_empty() {
            return Vec::new();
        }
        match self.language {
            Language::Markdown => self.markdown_fold_starts(lines),
            _ => self.indentation_fold_starts(lines),
        }
    }

    /// The lines folded away, in order and without overlaps. A folded
    /// block inside another folded block hides nothing more.
    pub fn hidden_lines(&self) -> Vec<Range<usize>> {
        if self.folds.is_empty() {
            return Vec::new();
        }
        let key = (self.text_revision, self.language, self.tab_width());
        let mut cache = self.hidden.borrow_mut();
        if let Some(cached) = cache
            .as_ref()
            .filter(|cached| cached.key == key && cached.folds == self.folds)
        {
            return cached.lines.clone();
        }
        let mut hidden: Vec<Range<usize>> = Vec::new();
        for &start in &self.folds {
            if hidden.last().is_some_and(|last| start < last.end) {
                continue;
            }
            if let Some(end) = self.fold_end(start) {
                hidden.push(start + 1..end + 1);
            }
        }
        *cache = Some(HiddenLines {
            key,
            folds: self.folds.clone(),
            lines: hidden.clone(),
        });
        hidden
    }

    /// Folds the innermost block around every cursor, or unfolds it when
    /// the cursor is on the first line of a folded block.
    pub(crate) fn toggle_folds(&mut self) -> bool {
        let lines: BTreeSet<usize> = self
            .selections
            .iter()
            .map(|selection| self.text.char_to_line(selection.head))
            .collect();
        let mut changed = false;
        for line in lines {
            if self.folds.remove(&line) {
                changed = true;
            } else if let Some(start) = self.enclosing_fold(line) {
                changed |= self.folds.insert(start);
            }
        }
        self.move_cursors_out_of_folds();
        changed
    }

    /// A click beside `line`: folds its block or unfolds it.
    pub(crate) fn toggle_fold_at(&mut self, line: usize) -> bool {
        if self.folds.remove(&line) {
            return true;
        }
        if !self.starts_fold(line) {
            return false;
        }
        self.folds.insert(line);
        self.move_cursors_out_of_folds();
        true
    }

    /// Folds every block of the text.
    pub(crate) fn fold_all(&mut self) -> bool {
        let before = self.folds.len();
        let starts = self.fold_starts(0..self.len_lines());
        self.folds.extend(starts);
        self.move_cursors_out_of_folds();
        self.folds.len() != before
    }

    pub(crate) fn unfold_all(&mut self) -> bool {
        let changed = !self.folds.is_empty();
        self.folds.clear();
        changed
    }

    /// After every command: folds whose block is gone are dropped (when
    /// the text changed), and blocks with a cursor in them unfold.
    /// Returns whether a fold changed.
    pub(crate) fn keep_folds(&mut self, text_changed: bool) -> bool {
        let before = self.folds.len();
        if text_changed {
            self.folds = match self.language {
                // One pass from the top for the code fences.
                Language::Markdown => {
                    let last = self.folds.last().map_or(0, |&line| line + 1);
                    let starts = self.fold_starts(0..last);
                    starts
                        .into_iter()
                        .filter(|line| self.folds.contains(line))
                        .collect()
                }
                _ => self
                    .folds
                    .iter()
                    .copied()
                    .filter(|&line| self.starts_fold(line))
                    .collect(),
            };
        }
        let hidden = self.hidden_lines();
        let mut heads: Vec<usize> = self
            .selections
            .iter()
            .map(|selection| self.text.char_to_line(selection.head))
            .filter(|&line| is_hidden(&hidden, line))
            .collect();
        heads.dedup();
        for line in heads {
            let mut inner = line;
            while let Some(start) = self.parent_fold(inner) {
                self.folds.remove(&start);
                inner = start;
            }
        }
        self.folds.len() != before
    }

    /// The line `lines` visible lines away from `line`, stepping over
    /// folded blocks; `None` when every line in that direction is hidden.
    pub(crate) fn visible_line_away(&self, line: usize, lines: isize) -> Option<usize> {
        let hidden = self.hidden_lines();
        let mut current = line;
        for _ in 0..lines.unsigned_abs() {
            let next = if lines < 0 {
                let Some(above) = current.checked_sub(1) else {
                    break;
                };
                hidden_range(&hidden, above).map_or(above, |range| range.start - 1)
            } else {
                let below = current + 1;
                let next = hidden_range(&hidden, below).map_or(below, |range| range.end);
                if next >= self.len_lines() {
                    break;
                }
                next
            };
            current = next;
        }
        (current != line).then_some(current)
    }

    /// Moves cursors that folding hid to the end of the first line of
    /// their block.
    fn move_cursors_out_of_folds(&mut self) {
        let hidden = self.hidden_lines();
        if hidden.is_empty() {
            return;
        }
        let moved = self.selections.map(|selection| {
            let line = self.text.char_to_line(selection.head);
            match hidden_range(&hidden, line) {
                Some(range) => {
                    let start = range.start - 1;
                    Selection::cursor(self.text.line_to_char(start) + self.line_content_len(start))
                }
                None => *selection,
            }
        });
        self.selections = moved;
    }

    /// The innermost block that contains `line` or starts at it.
    fn enclosing_fold(&self, line: usize) -> Option<usize> {
        if self.starts_fold(line) {
            return Some(line);
        }
        self.parent_fold(line)
    }

    /// The innermost block above `line` that contains it.
    fn parent_fold(&self, line: usize) -> Option<usize> {
        match self.language {
            Language::Markdown => {
                let headings = self.markdown_headings(0..line + 1);
                let mut level = match headings.last() {
                    Some(&(last, level)) if last == line => level,
                    _ => 7,
                };
                for &(start, start_level) in headings.iter().rev() {
                    if start >= line {
                        continue;
                    }
                    if start_level < level {
                        if self.fold_end(start).is_some_and(|end| end >= line) {
                            return Some(start);
                        }
                        level = start_level;
                    }
                }
                None
            }
            _ => {
                // A block contains `line` when every line with text from
                // its first line down to `line` is indented deeper.
                let mut deepest = self.indent_of(line).unwrap_or(usize::MAX);
                for start in (0..line).rev() {
                    let Some(indent) = self.indent_of(start) else {
                        continue;
                    };
                    if indent < deepest {
                        if self.fold_end(start).is_some_and(|end| end >= line) {
                            return Some(start);
                        }
                        deepest = indent;
                    }
                    if indent == 0 {
                        return None;
                    }
                }
                None
            }
        }
    }

    fn indentation_fold_end(&self, line: usize) -> Option<usize> {
        let indent = self.indent_of(line)?;
        let mut end = None;
        for next in line + 1..self.len_lines() {
            match self.indent_of(next) {
                None => {}
                Some(next_indent) if next_indent > indent => end = Some(next),
                Some(_) => break,
            }
        }
        end
    }

    /// The headings in `lines` with their levels, leaving out `#` lines in
    /// code fences; reads from the first line of the text.
    fn markdown_headings(&self, lines: Range<usize>) -> Vec<(usize, usize)> {
        let mut headings = Vec::new();
        let mut in_fence = false;
        for (line, text) in self.text.lines().take(lines.end).enumerate() {
            match markdown_line(text) {
                MarkdownLine::Fence => in_fence = !in_fence,
                MarkdownLine::Heading(level) if !in_fence && line >= lines.start => {
                    headings.push((line, level));
                }
                _ => {}
            }
        }
        headings
    }

    /// The headings in `lines` (outside code fences) that text follows
    /// before the next heading of their level or higher; one pass from
    /// the first line of the text.
    fn markdown_fold_starts(&self, lines: Range<usize>) -> Vec<usize> {
        let mut starts = Vec::new();
        let mut in_fence = false;
        // A heading in `lines` waiting for the next line with text.
        let mut open: Option<(usize, usize)> = None;
        for (line, text) in self.text.lines().enumerate() {
            let kind = markdown_line(text);
            if kind == MarkdownLine::Blank {
                continue;
            }
            let heading = match kind {
                MarkdownLine::Heading(level) if !in_fence => Some(level),
                _ => None,
            };
            if let Some((start, level)) = open.take()
                && heading.is_none_or(|next_level| next_level > level)
            {
                starts.push(start);
            }
            if line >= lines.end {
                break;
            }
            if kind == MarkdownLine::Fence {
                in_fence = !in_fence;
            }
            if let Some(level) = heading.filter(|_| line >= lines.start) {
                open = Some((line, level));
            }
        }
        starts
    }

    /// The lines in `lines` that the next line with text is indented
    /// deeper than; one pass.
    fn indentation_fold_starts(&self, lines: Range<usize>) -> Vec<usize> {
        let tab_width = self.tab_width().max(1);
        let mut starts = Vec::new();
        let mut above: Option<(usize, usize)> = None;
        for (offset, text) in self.text.lines_at(lines.start).enumerate() {
            let line = lines.start + offset;
            let Some(indent) = indentation(text, tab_width) else {
                continue;
            };
            if let Some((start, start_indent)) = above
                && indent > start_indent
            {
                starts.push(start);
            }
            if line >= lines.end {
                break;
            }
            above = Some((line, indent));
        }
        starts
    }

    fn heading_fold_end(&self, line: usize) -> Option<usize> {
        let mut lines = self.text.lines_at(line);
        let MarkdownLine::Heading(level) = markdown_line(lines.next()?) else {
            return None;
        };
        let mut end = None;
        let mut in_fence = false;
        for (offset, text) in lines.enumerate() {
            match markdown_line(text) {
                MarkdownLine::Blank => continue,
                MarkdownLine::Fence => in_fence = !in_fence,
                MarkdownLine::Heading(other) if !in_fence && other <= level => break,
                _ => {}
            }
            end = Some(line + 1 + offset);
        }
        end
    }

    /// Cells of leading whitespace (tabs to the next tab stop); `None` for
    /// a blank line.
    fn indent_of(&self, line: usize) -> Option<usize> {
        indentation(self.text.line(line), self.tab_width().max(1))
    }

    /// Moves folds with an edit from line `start_line` to `end_line` that
    /// changed the line count by `delta`, as bookmarks move; folds on the
    /// lines the edit removed go.
    pub(crate) fn move_folds(
        &mut self,
        start_line: usize,
        end_line: usize,
        delta: isize,
        pushed: bool,
    ) {
        let after = self.folds.split_off(&start_line);
        for line in after {
            if line > end_line || (pushed && line == start_line) {
                self.folds
                    .insert(line.saturating_add_signed(delta).max(start_line));
            } else if line == start_line {
                self.folds.insert(line);
            }
        }
    }

    /// After the whole text was replaced at once.
    pub(crate) fn keep_folds_in_text(&mut self) {
        let count = self.len_lines();
        self.folds.retain(|&line| line < count);
    }
}

/// The lines hidden by `folds`, as worked out for a text revision,
/// language and tab width.
#[derive(Debug)]
pub(crate) struct HiddenLines {
    key: (u64, Language, usize),
    folds: BTreeSet<usize>,
    lines: Vec<Range<usize>>,
}

/// Cells of leading whitespace of `text` (tabs to the next stop of
/// `tab_width`); `None` when it is blank.
fn indentation(text: RopeSlice<'_>, tab_width: usize) -> Option<usize> {
    let mut cell = 0;
    for byte in bytes(text) {
        match byte {
            b' ' => cell += 1,
            b'\t' => cell += tab_width - cell % tab_width,
            b'\n' | b'\r' => return None,
            _ => return Some(cell),
        }
    }
    None
}

/// The bytes of `text`; what folding looks for is ASCII, and reading
/// bytes is several times faster than reading chars.
fn bytes(text: RopeSlice<'_>) -> impl Iterator<Item = u8> {
    text.chunks().flat_map(str::bytes)
}

/// What a line is to Markdown folding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MarkdownLine {
    Blank,
    /// Opens or closes a code fence (``` or ~~~ after any indentation).
    Fence,
    /// `#` to `######` at the start, then a space, a tab or nothing.
    Heading(usize),
    Text,
}

/// Classifies `text` without copying it.
fn markdown_line(text: RopeSlice<'_>) -> MarkdownLine {
    let mut bytes = bytes(text)
        .take_while(|&byte| byte != b'\n' && byte != b'\r')
        .peekable();
    let mut hashes = 0;
    while bytes.next_if_eq(&b'#').is_some() {
        hashes += 1;
    }
    if hashes > 0 {
        let ends = bytes
            .peek()
            .is_none_or(|&byte| byte == b' ' || byte == b'\t');
        return if hashes <= 6 && ends {
            MarkdownLine::Heading(hashes)
        } else {
            MarkdownLine::Text
        };
    }
    while bytes
        .next_if(|&byte| byte == b' ' || byte == b'\t')
        .is_some()
    {}
    match bytes.next() {
        None => MarkdownLine::Blank,
        Some(mark @ (b'`' | b'~')) if bytes.next() == Some(mark) && bytes.next() == Some(mark) => {
            MarkdownLine::Fence
        }
        Some(_) => MarkdownLine::Text,
    }
}

fn hidden_range(hidden: &[Range<usize>], line: usize) -> Option<&Range<usize>> {
    let index = hidden.partition_point(|range| range.end <= line);
    hidden.get(index).filter(|range| range.contains(&line))
}

fn is_hidden(hidden: &[Range<usize>], line: usize) -> bool {
    hidden_range(hidden, line).is_some()
}
