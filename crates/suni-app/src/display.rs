//! Turning a document line into the text that is shaped and drawn.
//!
//! Only a window of each line is shaped: the cells that can be visible plus a
//! margin. A line of one megabyte therefore costs as much as a short one.
//! Tabs become spaces up to the next tab stop, control characters become
//! visible symbols. Every document character maps to exactly one place in the
//! drawn text, so cursor positions and mouse clicks can be translated both ways.

use std::ops::Range;

/// The drawn text of one line, or of a window of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayLine {
    /// The text that is shaped.
    pub text: String,
    /// Character column of the document line where `text` begins.
    pub first_column: usize,
    /// Cell (monospace column, tabs expanded) where `text` begins.
    pub first_cell: usize,
    /// Byte offset in `text` of each character from `first_column` on, plus
    /// the end of `text`.
    byte_of_column: Vec<u32>,
}

impl DisplayLine {
    /// Builds the window of `line` that covers `cells`. Characters that start
    /// before `cells.start` are left out; the window ends after the first
    /// character that reaches `cells.end`.
    pub fn new(line: &str, tab_width: usize, cells: Range<usize>) -> Self {
        let tab_width = tab_width.max(1);
        let mut text = String::new();
        let mut byte_of_column = Vec::new();
        let mut first_column = None;
        let mut first_cell = 0;
        let mut cell = 0;
        for (column, ch) in line.chars().enumerate() {
            if cell >= cells.end {
                break;
            }
            let width = if ch == '\t' {
                tab_width - cell % tab_width
            } else {
                1
            };
            if cell >= cells.start {
                if first_column.is_none() {
                    first_column = Some(column);
                    first_cell = cell;
                }
                byte_of_column.push(text.len() as u32);
                if ch == '\t' {
                    text.extend(std::iter::repeat_n(' ', width));
                } else {
                    text.push(visible(ch));
                }
            }
            cell += width;
        }
        let first_column = first_column.unwrap_or_else(|| line.chars().count());
        if byte_of_column.is_empty() {
            first_cell = cell;
        }
        byte_of_column.push(text.len() as u32);
        Self {
            text,
            first_column,
            first_cell,
            byte_of_column,
        }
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
    /// Inside an expanded tab the nearer edge wins.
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
}

/// The cell where `column` starts (tabs expanded). Used to scroll to the
/// cursor without shaping the line.
pub fn cell_of(line: &str, column: usize, tab_width: usize) -> usize {
    let tab_width = tab_width.max(1);
    line.chars().take(column).fold(0, |cell, ch| {
        if ch == '\t' {
            cell + tab_width - cell % tab_width
        } else {
            cell + 1
        }
    })
}

/// Control characters are drawn as symbols so they neither vanish nor break
/// the line.
fn visible(ch: char) -> char {
    match ch {
        '\0'..='\u{1f}' => char::from_u32(0x2400 + ch as u32).unwrap_or('\u{fffd}'),
        '\u{7f}' => '\u{2421}',
        '\u{85}' | '\u{2028}' => '\u{2424}',
        '\u{2029}' => '\u{b6}',
        '\u{80}'..='\u{9f}' => '\u{fffd}',
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: Range<usize> = 0..usize::MAX;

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
    fn control_characters_become_visible_and_keep_one_place() {
        let line = DisplayLine::new("a\u{c}b\u{2028}c", 4, ALL);
        assert_eq!(line.text, "a\u{240c}b\u{2424}c");
        assert!(!line.text.contains(['\n', '\r']));
        assert_eq!(line.columns(), 0..5);
        assert_eq!(line.byte_of(2), Some(4), "U+240C takes three bytes");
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
    }
}
