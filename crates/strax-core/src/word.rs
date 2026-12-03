//! Words for word jumps, Ctrl+D and double clicks: runs of letters, digits
//! and `_`; runs of other non-blank characters count as one word as well.

use std::ops::Range;

use ropey::RopeSlice;

/// The kind of a character for word movement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CharClass {
    Word,
    Punctuation,
    Blank,
    LineBreak,
}

pub(crate) fn class(ch: char) -> CharClass {
    if ch == '\n' || ch == '\r' {
        CharClass::LineBreak
    } else if ch.is_whitespace() {
        CharClass::Blank
    } else if ch.is_alphanumeric() || ch == '_' {
        CharClass::Word
    } else {
        CharClass::Punctuation
    }
}

/// Ctrl+Right: skip blanks, then one run of word or punctuation characters.
/// At the end of a line it moves to the start of the next one.
pub(crate) fn next_word_end(text: &RopeSlice, position: usize) -> usize {
    let len = text.len_chars();
    let mut at = position;
    if at < len && class(text.char(at)) == CharClass::LineBreak {
        return skip_line_break_forward(text, at);
    }
    while at < len && class(text.char(at)) == CharClass::Blank {
        at += 1;
    }
    if at < len {
        let run = class(text.char(at));
        if run == CharClass::LineBreak {
            return at;
        }
        while at < len && class(text.char(at)) == run {
            at += 1;
        }
    }
    at
}

/// Ctrl+Left: skip blanks backwards, then one run of word or punctuation
/// characters. At the start of a line it moves to the end of the previous one.
pub(crate) fn previous_word_start(text: &RopeSlice, position: usize) -> usize {
    let mut at = position;
    if at > 0 && class(text.char(at - 1)) == CharClass::LineBreak {
        return skip_line_break_backward(text, at);
    }
    while at > 0 && class(text.char(at - 1)) == CharClass::Blank {
        at -= 1;
    }
    if at > 0 {
        let run = class(text.char(at - 1));
        if run == CharClass::LineBreak {
            return at;
        }
        while at > 0 && class(text.char(at - 1)) == run {
            at -= 1;
        }
    }
    at
}

fn skip_line_break_forward(text: &RopeSlice, at: usize) -> usize {
    let crlf = text.char(at) == '\r' && at + 1 < text.len_chars() && text.char(at + 1) == '\n';
    at + if crlf { 2 } else { 1 }
}

fn skip_line_break_backward(text: &RopeSlice, at: usize) -> usize {
    let crlf = text.char(at - 1) == '\n' && at >= 2 && text.char(at - 2) == '\r';
    at - if crlf { 2 } else { 1 }
}

/// The word (letters, digits, `_`) touching `position`, preferring the one
/// after it. `None` if neither neighbour is a word character.
pub(crate) fn word_at(text: &RopeSlice, position: usize) -> Option<Range<usize>> {
    let len = text.len_chars();
    let is_word = |at: usize| at < len && class(text.char(at)) == CharClass::Word;
    let inside = if is_word(position) {
        position
    } else if position > 0 && is_word(position - 1) {
        position - 1
    } else {
        return None;
    };
    let mut start = inside;
    while start > 0 && is_word(start - 1) {
        start -= 1;
    }
    let mut end = inside;
    while is_word(end) {
        end += 1;
    }
    Some(start..end)
}

/// Whether `range` is a whole word: no word characters right before or after.
pub(crate) fn is_whole_word(text: &RopeSlice, range: Range<usize>) -> bool {
    let before = range.start > 0 && class(text.char(range.start - 1)) == CharClass::Word;
    let after = range.end < text.len_chars() && class(text.char(range.end)) == CharClass::Word;
    !before && !after
}
