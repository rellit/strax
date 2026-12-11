//! Turning a document line into the text that is shaped and drawn.
//!
//! Only a window of each line is shaped: the cells that can be visible plus a
//! margin. A line of one megabyte therefore costs as much as a short one.
//! Tabs become spaces up to the next tab stop; shown whitespace becomes `·`
//! and `———→`; control and invisible Unicode characters reserve cells for a
//! box the editor draws around them. Every document character maps to exactly
//! one place in the drawn text, so cursor positions and mouse clicks can be
//! translated both ways, and every byte of the drawn text has an [`Ink`].

use std::ops::Range;

use strax_core::{Highlight, HighlightSpan, InvisibleKind, InvisibleMarker, LineEnding, box_label};

/// How a run of drawn text is coloured; the editor maps inks to the theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ink {
    /// The plain text colour.
    Text,
    /// A syntax category of the theme.
    Syntax(Highlight),
    /// Shown spaces and tabs.
    Whitespace,
    /// No-break and other special spaces, in the warning colour.
    UnusualSpace,
}

/// The bytes of `text` up to `end` (from the end of the previous run) have
/// one ink.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Run {
    pub end: usize,
    pub ink: Ink,
}

/// A character drawn as a box over the cells it reserves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoxMark {
    /// Document column of the character.
    pub column: usize,
    /// The abbreviation inside the box (`NUL`, `ESC`, `LSEP`); `None` for
    /// the narrow, empty box of an invisible format character (`ZWSP`,
    /// bidi controls), whose name only the tooltip tells.
    pub label: Option<&'static str>,
}

/// What is drawn on top of the plain text of a line.
#[derive(Debug, Clone, Copy, Default)]
pub struct Decorations<'a> {
    /// The line's markers from [`strax_core::invisible_markers`], in column
    /// order. Boxes are drawn whether or not they are among them.
    pub markers: &'a [InvisibleMarker],
    /// Syntax spans in char columns of the line, sorted by start.
    pub highlights: &'a [HighlightSpan],
}

/// The drawn text of one line, or of a window of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayLine {
    /// The text that is shaped.
    pub text: String,
    /// Character column of the document line where `text` begins.
    pub first_column: usize,
    /// Cell (monospace column, tabs and boxes expanded) where `text` begins.
    pub first_cell: usize,
    /// Byte offset in `text` of each character from `first_column` on, plus
    /// the end of `text`.
    byte_of_column: Vec<u32>,
    /// Inks of `text`, in order, covering all of it.
    pub runs: Vec<Run>,
    /// Boxed characters inside the window.
    pub boxes: Vec<BoxMark>,
    /// The line ending to name after the text: shown and inside the window.
    pub ending: Option<LineEnding>,
    /// The characters of the window are ASCII, so no complex shaping is
    /// needed (the marker symbols are simple too).
    pub ascii: bool,
}

impl DisplayLine {
    /// Builds the window of `line` that covers `cells`, without decorations.
    pub fn new(line: &str, tab_width: usize, cells: Range<usize>) -> Self {
        Self::decorated(line, tab_width, cells, Decorations::default())
    }

    /// Builds the window of `line` that covers `cells`. Characters that
    /// start before `cells.start` are left out; the window ends after the
    /// first character that reaches `cells.end`.
    pub fn decorated(
        line: &str,
        tab_width: usize,
        cells: Range<usize>,
        decorations: Decorations<'_>,
    ) -> Self {
        let mut builder = Builder::new(decorations);
        let mut cell = 0;
        let mut reached_end = true;
        for (column, ch) in line.chars().enumerate() {
            if cell >= cells.end {
                reached_end = false;
                break;
            }
            let width = cell_width(ch, cell, tab_width);
            if cell >= cells.start {
                builder.push(column, cell, ch, width);
            }
            cell += width;
        }
        builder.finish(line, cell, reached_end)
    }

    /// Columns of the document line covered by this window.
    pub fn columns(&self) -> Range<usize> {
        self.first_column..self.first_column + self.byte_of_column.len() - 1
    }

    /// Byte offset in `text` where the character at `column` is drawn. The
    /// column right after the window maps to the end of `text`.
    pub fn byte_of(&self, column: usize) -> Option<usize> {
        let index = column.checked_sub(self.first_column)?;
        self.byte_of_column.get(index).map(|&byte| byte as usize)
    }

    /// The document column nearest to a byte offset in `text` (for clicks).
    /// Inside an expanded tab or a box the nearer edge wins.
    pub fn column_of(&self, byte: usize) -> usize {
        let byte = byte as u32;
        let index = match self.byte_of_column.binary_search(&byte) {
            Ok(index) => index,
            Err(0) => 0,
            Err(index) if index >= self.byte_of_column.len() => self.byte_of_column.len() - 1,
            Err(index) => {
                let (before, after) = (self.byte_of_column[index - 1], self.byte_of_column[index]);
                if byte - before < after - byte {
                    index - 1
                } else {
                    index
                }
            }
        };
        self.first_column + index
    }

    /// The runs as byte ranges of `text` with their inks.
    pub fn ink_ranges(&self) -> impl Iterator<Item = (Range<usize>, Ink)> + '_ {
        let starts = std::iter::once(0).chain(self.runs.iter().map(|run| run.end));
        starts
            .zip(&self.runs)
            .map(|(start, run)| (start..run.end, run.ink))
    }
}

/// Collects the drawn text of a window character by character.
struct Builder<'a> {
    decorations: Decorations<'a>,
    /// Index of the next marker and highlight that may apply.
    next_marker: usize,
    next_highlight: usize,
    text: String,
    byte_of_column: Vec<u32>,
    runs: Vec<Run>,
    boxes: Vec<BoxMark>,
    first: Option<(usize, usize)>,
    ascii: bool,
}

impl<'a> Builder<'a> {
    fn new(decorations: Decorations<'a>) -> Self {
        Self {
            decorations,
            next_marker: 0,
            next_highlight: 0,
            text: String::new(),
            byte_of_column: Vec::new(),
            runs: Vec::new(),
            boxes: Vec::new(),
            first: None,
            ascii: true,
        }
    }

    fn push(&mut self, column: usize, cell: usize, ch: char, width: usize) {
        self.first.get_or_insert((column, cell));
        self.byte_of_column.push(self.text.len() as u32);
        self.ascii &= ch.is_ascii();
        let marker = self.marker_at(column);
        let ink = if let Some(label) = box_label(ch) {
            self.boxes.push(BoxMark {
                column,
                label: is_labelled(ch).then_some(label),
            });
            // Blank cells; the box and its label are drawn over them.
            self.text.extend(std::iter::repeat_n(' ', width));
            Ink::Text
        } else {
            match (ch, marker) {
                ('\t', Some(InvisibleKind::Tab)) => {
                    // Em dashes and the arrow share their stroke in the
                    // editor font, so together they read as one long arrow.
                    self.text.extend(std::iter::repeat_n('—', width - 1));
                    self.text.push('→');
                    Ink::Whitespace
                }
                ('\t', _) => {
                    self.text.extend(std::iter::repeat_n(' ', width));
                    self.highlight_at(column)
                }
                (_, Some(InvisibleKind::Space)) => {
                    self.text.push('·');
                    Ink::Whitespace
                }
                (_, Some(InvisibleKind::UnusualSpace)) => {
                    self.text.push('·');
                    Ink::UnusualSpace
                }
                _ => {
                    self.text.push(ch);
                    self.highlight_at(column)
                }
            }
        };
        self.paint(ink);
    }

    /// Extends the last run or starts a new one up to the end of the text.
    fn paint(&mut self, ink: Ink) {
        let end = self.text.len();
        match self.runs.last_mut() {
            Some(run) if run.ink == ink => run.end = end,
            _ => self.runs.push(Run { end, ink }),
        }
    }

    fn marker_at(&mut self, column: usize) -> Option<InvisibleKind> {
        let markers = self.decorations.markers;
        while markers
            .get(self.next_marker)
            .is_some_and(|marker| marker.column < column)
        {
            self.next_marker += 1;
        }
        markers
            .get(self.next_marker)
            .filter(|marker| marker.column == column)
            .map(|marker| marker.kind)
    }

    fn highlight_at(&mut self, column: usize) -> Ink {
        let spans = self.decorations.highlights;
        while spans
            .get(self.next_highlight)
            .is_some_and(|span| span.end <= column)
        {
            self.next_highlight += 1;
        }
        match spans.get(self.next_highlight) {
            Some(span) if span.start <= column => Ink::Syntax(span.highlight),
            _ => Ink::Text,
        }
    }

    fn finish(self, line: &str, end_cell: usize, reached_end: bool) -> DisplayLine {
        let (first_column, first_cell) = self
            .first
            .unwrap_or_else(|| (line.chars().count(), end_cell));
        let ending = self
            .decorations
            .markers
            .iter()
            .find_map(|marker| match marker.kind {
                InvisibleKind::LineEnding(ending) if reached_end => Some(ending),
                _ => None,
            });
        let mut byte_of_column = self.byte_of_column;
        byte_of_column.push(self.text.len() as u32);
        DisplayLine {
            text: self.text,
            first_column,
            first_cell,
            byte_of_column,
            runs: self.runs,
            boxes: self.boxes,
            ending,
            ascii: self.ascii,
        }
    }
}

/// Control characters and line separators get their abbreviation in the
/// box; invisible format characters a narrow empty one (docs/KONZEPT-LANG.md,
/// "Unsichtbare Zeichen anzeigen").
fn is_labelled(ch: char) -> bool {
    ch.is_control() || matches!(ch, '\u{2028}' | '\u{2029}')
}

/// Cells a character takes at `cell`: tabs reach the next tab stop, a
/// labelled box is as wide as its abbreviation, everything else one cell.
fn cell_width(ch: char, cell: usize, tab_width: usize) -> usize {
    let tab_width = tab_width.max(1);
    if ch == '\t' {
        return tab_width - cell % tab_width;
    }
    match box_label(ch) {
        Some(label) if is_labelled(ch) => label.len(),
        _ => 1,
    }
}

/// The cell where `column` starts (tabs and boxes expanded). Used to scroll
/// to the cursor without shaping the line.
pub fn cell_of(line: &str, column: usize, tab_width: usize) -> usize {
    line.chars()
        .take(column)
        .fold(0, |cell, ch| cell + cell_width(ch, cell, tab_width))
}

/// Where a row of a wrapped line starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RowStart {
    /// Character column of the document line.
    pub column: usize,
    /// Cell of the line (tabs and boxes expanded), as [`cell_of`] counts.
    pub cell: usize,
}

/// Where the rows of `line` start when it is wrapped at `width` cells; the
/// first row starts at column 0 (GOAL.md, M27). A row breaks after
/// a space or tab where one is in it, else inside the word; spaces at the
/// end of a row may reach past the edge. Wide East Asian characters and
/// emoji count two cells here, so their rows do not run over.
pub fn row_starts(line: &str, tab_width: usize, width: usize) -> Vec<RowStart> {
    let width = width.max(1);
    let mut starts = vec![RowStart { column: 0, cell: 0 }];
    // Cells in the current row, and the logical cell for tab stops.
    let mut used = 0;
    let mut cell = 0;
    // Where the row after the last space of the row starts, and the
    // cells of the row up to it.
    let mut after_space: Option<(RowStart, usize)> = None;
    for (column, ch) in line.chars().enumerate() {
        let blank = ch == ' ' || ch == '\t';
        let logical = cell_width(ch, cell, tab_width);
        let needed = if is_wide(ch) { 2 } else { logical };
        if used + needed > width && used > 0 && !blank {
            match after_space {
                Some((start, before)) => {
                    starts.push(start);
                    used -= before;
                }
                None => {
                    starts.push(RowStart { column, cell });
                    used = 0;
                }
            }
            after_space = None;
        }
        used += needed;
        cell += logical;
        if blank {
            let start = RowStart {
                column: column + 1,
                cell,
            };
            after_space = Some((start, used));
        }
    }
    starts
}

/// The column of the row starting at `start` that is `goal` cells into
/// it, or the last one before it there; at most `last`. For moving up
/// and down by the rows of wrapped lines.
pub fn column_in_row(
    line: &str,
    start: RowStart,
    goal: usize,
    last: usize,
    tab_width: usize,
) -> usize {
    let target = start.cell + goal;
    let mut cell = start.cell;
    let mut column = start.column;
    for ch in line.chars().skip(start.column) {
        let width = cell_width(ch, cell, tab_width);
        if column >= last || cell + width > target {
            break;
        }
        cell += width;
        column += 1;
    }
    column.min(last)
}

/// Characters that take two cells in a terminal: East Asian wide ones and
/// emoji (the main blocks; a rough test is enough for wrapping).
fn is_wide(ch: char) -> bool {
    matches!(
        ch as u32,
        0x1100..=0x115F
            | 0x2E80..=0xA4CF
            | 0xAC00..=0xD7A3
            | 0xF900..=0xFAFF
            | 0xFE30..=0xFE4F
            | 0xFF00..=0xFF60
            | 0xFFE0..=0xFFE6
            | 0x1F300..=0x1F64F
            | 0x1F900..=0x1F9FF
            | 0x20000..=0x3FFFD
    )
}

#[cfg(test)]
mod tests {
    use strax_core::{Invisibles, invisible_markers};

    use super::*;

    const ALL: Range<usize> = 0..usize::MAX;

    fn span(start: usize, end: usize, highlight: Highlight) -> HighlightSpan {
        HighlightSpan {
            start,
            end,
            highlight,
        }
    }

    /// The drawn text of each run with its ink.
    fn inked(line: &DisplayLine) -> Vec<(&str, Ink)> {
        line.ink_ranges()
            .map(|(range, ink)| (&line.text[range], ink))
            .collect()
    }

    fn shown(line: &str, ending: Option<LineEnding>, mode: Invisibles) -> DisplayLine {
        let markers = invisible_markers(line, ending, mode, &[]);
        let decorations = Decorations {
            markers: &markers,
            highlights: &[],
        };
        DisplayLine::decorated(line, 4, ALL, decorations)
    }

    #[test]
    fn tabs_expand_to_the_next_tab_stop() {
        let line = DisplayLine::new("a\tbc\td", 4, ALL);
        assert_eq!(line.text, "a   bc  d");
        assert_eq!(line.byte_of(1), Some(1), "the tab starts after 'a'");
        assert_eq!(line.byte_of(2), Some(4), "'b' after the tab stop");
        assert_eq!(line.byte_of(6), Some(9), "end of line");
        assert_eq!(line.byte_of(7), None);
        assert_eq!(cell_of("a\tbc\td", 5, 4), 8);
    }

    #[test]
    fn clicks_inside_a_tab_go_to_the_nearer_edge() {
        let line = DisplayLine::new("\tx", 4, ALL);
        assert_eq!(line.column_of(1), 0);
        assert_eq!(line.column_of(3), 1);
        assert_eq!(line.column_of(4), 1);
        assert_eq!(line.column_of(5), 2);
        assert_eq!(line.column_of(99), 2);
    }

    #[test]
    fn control_characters_reserve_cells_for_their_labelled_box() {
        let line = DisplayLine::new("a\u{c}b\u{2028}c", 4, ALL);
        assert_eq!(line.text, "a  b    c", "FF takes two cells, LSEP four");
        assert!(!line.text.contains(['\n', '\r']));
        assert_eq!(line.columns(), 0..5);
        assert_eq!(line.byte_of(2), Some(3));
        assert_eq!(
            line.boxes,
            [
                BoxMark {
                    column: 1,
                    label: Some("FF")
                },
                BoxMark {
                    column: 3,
                    label: Some("LSEP")
                },
            ]
        );
        assert_eq!(cell_of("a\u{c}b\u{2028}c", 4, 4), 8);
    }

    #[test]
    fn invisible_format_characters_get_a_narrow_empty_box() {
        let line = DisplayLine::new("a\u{200b}\u{202e}b", 4, ALL);
        assert_eq!(line.text, "a  b");
        assert_eq!(
            line.boxes,
            [
                BoxMark {
                    column: 1,
                    label: None
                },
                BoxMark {
                    column: 2,
                    label: None
                },
            ]
        );
        assert_eq!(cell_of("a\u{200b}\u{202e}b", 3, 4), 3);
    }

    #[test]
    fn boxes_stay_when_no_whitespace_is_shown() {
        let line = shown("\0 x", None, Invisibles::None);
        assert_eq!(line.text, "    x");
        assert_eq!(line.boxes.len(), 1);
    }

    #[test]
    fn shown_spaces_and_tabs_become_symbols_in_the_whitespace_ink() {
        let line = shown("a \tb", None, Invisibles::All);
        assert_eq!(line.text, "a·—→b");
        assert_eq!(
            inked(&line),
            [("a", Ink::Text), ("·—→", Ink::Whitespace), ("b", Ink::Text)]
        );
        assert_eq!(line.byte_of(2), Some(3), "'·' takes two bytes");
        assert_eq!(line.byte_of(3), Some(9), "the arrow covers the tab");
        assert!(line.ascii, "the document characters are ASCII");
    }

    #[test]
    fn a_tab_of_one_cell_is_just_the_arrow() {
        let line = shown("abc\td", None, Invisibles::All);
        assert_eq!(line.text, "abc→d");
    }

    #[test]
    fn special_spaces_are_dots_in_the_warning_ink() {
        let line = shown("a\u{a0}b", None, Invisibles::All);
        assert_eq!(
            inked(&line),
            [("a", Ink::Text), ("·", Ink::UnusualSpace), ("b", Ink::Text)]
        );
        assert!(!line.ascii);
    }

    #[test]
    fn the_line_ending_is_named_when_the_window_reaches_the_end() {
        let line = shown("ab", Some(LineEnding::CrLf), Invisibles::All);
        assert_eq!(line.ending, Some(LineEnding::CrLf));
        let markers = invisible_markers("abcdef", Some(LineEnding::Lf), Invisibles::All, &[]);
        let decorations = Decorations {
            markers: &markers,
            highlights: &[],
        };
        let window = DisplayLine::decorated("abcdef", 4, 0..3, decorations);
        assert_eq!(window.ending, None);
    }

    #[test]
    fn syntax_spans_colour_their_columns() {
        let highlights = [
            span(0, 2, Highlight::Keyword),
            span(3, 8, Highlight::String),
        ];
        let decorations = Decorations {
            markers: &[],
            highlights: &highlights,
        };
        let line = DisplayLine::decorated("fn \"ä\tb\";", 4, ALL, decorations);
        assert_eq!(
            inked(&line),
            [
                ("fn", Ink::Syntax(Highlight::Keyword)),
                (" ", Ink::Text),
                ("\"ä   b\"", Ink::Syntax(Highlight::String)),
                (";", Ink::Text),
            ]
        );
    }

    #[test]
    fn a_shown_space_wins_over_the_syntax_colour() {
        let markers = invisible_markers("\" a\"", None, Invisibles::All, &[]);
        let highlights = [span(0, 4, Highlight::String)];
        let decorations = Decorations {
            markers: &markers,
            highlights: &highlights,
        };
        let line = DisplayLine::decorated("\" a\"", 4, ALL, decorations);
        assert_eq!(
            inked(&line),
            [
                ("\"", Ink::Syntax(Highlight::String)),
                ("·", Ink::Whitespace),
                ("a\"", Ink::Syntax(Highlight::String)),
            ]
        );
    }

    #[test]
    fn spans_are_cut_to_the_window() {
        let highlights = [span(1, 6, Highlight::Keyword)];
        let decorations = Decorations {
            markers: &[],
            highlights: &highlights,
        };
        let line = DisplayLine::decorated("abcdefgh", 4, 4..8, decorations);
        assert_eq!(
            inked(&line),
            [("ef", Ink::Syntax(Highlight::Keyword)), ("gh", Ink::Text)]
        );
    }

    #[test]
    fn multibyte_characters_map_to_their_byte_offsets() {
        let line = DisplayLine::new("ä👍🏽x", 4, ALL);
        assert_eq!(line.byte_of(1), Some(2));
        assert_eq!(line.byte_of(3), Some(10));
        assert_eq!(line.column_of(10), 3);
    }

    #[test]
    fn only_a_window_of_a_long_line_is_built() {
        let long = "x".repeat(1_000_000);
        let line = DisplayLine::new(&long, 4, 500_000..500_100);
        assert_eq!(line.text.len(), 100);
        assert_eq!(line.first_column, 500_000);
        assert_eq!(line.first_cell, 500_000);
        assert_eq!(line.byte_of(500_050), Some(50));
        assert_eq!(line.byte_of(499_999), None);
        assert_eq!(line.column_of(0), 500_000);
    }

    #[test]
    fn a_window_past_the_end_is_empty() {
        let line = DisplayLine::new("abc", 4, 10..20);
        assert_eq!(line.text, "");
        assert_eq!(line.first_column, 3);
        assert_eq!(line.columns(), 3..3);
        assert_eq!(line.byte_of(3), Some(0));
        assert!(line.runs.is_empty());
    }

    #[test]
    fn a_goal_inside_a_row_finds_its_column() {
        let start = RowStart { column: 4, cell: 4 };
        assert_eq!(column_in_row("abc defgh", start, 2, 9, 4), 6);
    }

    #[test]
    fn a_goal_past_the_end_of_a_row_stops_at_its_last_column() {
        let start = RowStart { column: 4, cell: 4 };
        assert_eq!(column_in_row("abc defgh", start, 20, 7, 4), 7);
    }

    #[test]
    fn a_goal_inside_a_tab_stays_before_it() {
        let start = RowStart { column: 0, cell: 0 };
        assert_eq!(column_in_row("a\tb", start, 2, 3, 4), 1);
    }

    fn columns(starts: Vec<RowStart>) -> Vec<usize> {
        starts.iter().map(|start| start.column).collect()
    }

    #[test]
    fn a_short_line_is_one_row() {
        assert_eq!(columns(row_starts("abc", 4, 10)), [0]);
        assert_eq!(columns(row_starts("", 4, 10)), [0]);
    }

    #[test]
    fn rows_break_after_the_last_space_that_fits() {
        assert_eq!(columns(row_starts("ab cdef", 4, 5)), [0, 3]);
    }

    #[test]
    fn spaces_at_the_end_of_a_full_row_stay_on_it() {
        assert_eq!(columns(row_starts("hello world foo", 4, 11)), [0, 12]);
    }

    #[test]
    fn a_word_longer_than_a_row_is_broken_inside() {
        assert_eq!(columns(row_starts("abcdefghij", 4, 4)), [0, 4, 8]);
    }

    #[test]
    fn a_tab_takes_its_cells_and_counts_as_a_space() {
        let starts = row_starts("\tab", 4, 5);
        assert_eq!(columns(starts.clone()), [0, 1]);
        assert_eq!(starts[1].cell, 4);
    }

    #[test]
    fn wide_characters_take_two_cells() {
        assert_eq!(columns(row_starts("日本語です", 4, 4)), [0, 2, 4]);
    }
}
