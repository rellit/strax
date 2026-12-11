//! Colours of own languages, line by line: comments, strings, keywords
//! and numbers, found from left to right. A block comment or a string
//! that spans lines is carried into the next line by its [`LineState`];
//! [`CustomHighlighter`] keeps the state at the start of every line read
//! so far, so colouring the visible lines only reads the lines above them
//! once.

use std::ops::Range;
use std::sync::Arc;

use ropey::Rope;

use super::LanguageDefinition;
use crate::syntax::{Highlight, HighlightSpan};

/// Where a line starts: in code, or inside a block comment or a string
/// that the line before left open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LineState(Open);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Open {
    #[default]
    Code,
    /// Inside block comment number `n` of the definition.
    Comment(u16),
    /// Inside string number `n` of the definition.
    String(u16),
}

/// What starts at a position of code.
enum Start {
    LineComment,
    Comment(u16, usize),
    String(u16, usize),
}

/// Whether `char` belongs to a word: letters, digits and `_`.
pub(crate) fn is_word_char(char: char) -> bool {
    char.is_alphanumeric() || char == '_'
}

impl LanguageDefinition {
    /// The colours of `line` (without its line ending), which starts in
    /// `state`, and the state the next line starts in. Spans are in char
    /// columns, sorted and not overlapping.
    pub fn highlight_line(&self, state: LineState, line: &str) -> (Vec<HighlightSpan>, LineState) {
        let chars: Vec<char> = line.chars().collect();
        let mut spans = Vec::new();
        let mut open = state.0;
        // Where the comment or string continued or started here begins.
        let mut from = 0;
        let mut at = 0;
        while at < chars.len() || open != Open::Code {
            match open {
                Open::Comment(index) => {
                    let end = &self.block_comments[usize::from(index)].1;
                    let found = find(&chars, at, end);
                    let stop = found.map_or(chars.len(), |found| found + end.chars().count());
                    push(&mut spans, from..stop, Highlight::Comment);
                    at = stop;
                    match found {
                        Some(_) => open = Open::Code,
                        None => break,
                    }
                }
                Open::String(index) => {
                    let (stop, closed) = self.string_end(&chars, at, index, from, &mut spans);
                    at = stop;
                    open = Open::Code;
                    if !closed && self.spans_lines(index) {
                        open = Open::String(index);
                        break;
                    }
                }
                Open::Code => {
                    from = at;
                    match self.start_at(&chars, at) {
                        Some(Start::LineComment) => {
                            push(&mut spans, at..chars.len(), Highlight::Comment);
                            at = chars.len();
                        }
                        Some(Start::Comment(index, len)) => {
                            open = Open::Comment(index);
                            at += len;
                        }
                        Some(Start::String(index, len)) => {
                            open = Open::String(index);
                            at += len;
                        }
                        None => at = self.word_at(&chars, at, &mut spans),
                    }
                }
            }
        }
        (spans, LineState(open))
    }

    /// The comment or string starting at `at`: the longest of all.
    fn start_at(&self, chars: &[char], at: usize) -> Option<Start> {
        let mut best: Option<(usize, Start)> = None;
        let mut consider = |len: usize, start: Start| {
            if best.as_ref().is_none_or(|(longest, _)| len > *longest) {
                best = Some((len, start));
            }
        };
        for token in &self.line_comments {
            if starts_with(chars, at, token) {
                consider(token.chars().count(), Start::LineComment);
            }
        }
        for (index, (start, _)) in self.block_comments.iter().enumerate() {
            if starts_with(chars, at, start) {
                let len = start.chars().count();
                consider(len, Start::Comment(index as u16, len));
            }
        }
        for (index, (start, _)) in self.strings.iter().enumerate() {
            if starts_with(chars, at, start) {
                let len = start.chars().count();
                consider(len, Start::String(index as u16, len));
            }
        }
        best.map(|(_, start)| start)
    }

    /// Whether string `index` may span lines: all but a single quote
    /// character that ends with itself.
    fn spans_lines(&self, index: u16) -> bool {
        let (start, end) = &self.strings[usize::from(index)];
        start != end || start.chars().count() > 1
    }

    /// Colours string `index` from `at` (it began at `from`) up to its end
    /// or the end of the line; where it stopped and whether it is closed.
    fn string_end(
        &self,
        chars: &[char],
        mut at: usize,
        index: u16,
        from: usize,
        spans: &mut Vec<HighlightSpan>,
    ) -> (usize, bool) {
        let end: Vec<char> = self.strings[usize::from(index)].1.chars().collect();
        let mut piece = from;
        while at < chars.len() {
            if chars[at..].starts_with(&end) {
                push(spans, piece..at + end.len(), Highlight::String);
                return (at + end.len(), true);
            }
            if Some(chars[at]) == self.escape && at + 1 < chars.len() {
                push(spans, piece..at, Highlight::String);
                push(spans, at..at + 2, Highlight::Escape);
                at += 2;
                piece = at;
                continue;
            }
            at += 1;
        }
        push(spans, piece..chars.len(), Highlight::String);
        (chars.len(), false)
    }

    /// Colours the keyword, number or word at `at`; where the next thing
    /// starts.
    fn word_at(&self, chars: &[char], at: usize, spans: &mut Vec<HighlightSpan>) -> usize {
        let after_word = at > 0 && is_word_char(chars[at - 1]);
        if !after_word && let Some((len, highlight)) = self.symbol_at(chars, at) {
            push(spans, at..at + len, highlight);
            return at + len;
        }
        if !is_word_char(chars[at]) || after_word {
            return at + 1;
        }
        if chars[at].is_ascii_digit() {
            let end = number_end(chars, at);
            if self.numbers {
                push(spans, at..end, Highlight::Number);
            }
            return end;
        }
        let end = (at..chars.len())
            .find(|&index| !is_word_char(chars[index]))
            .unwrap_or(chars.len());
        let word: String = chars[at..end].iter().collect();
        let word = if self.case_sensitive {
            word
        } else {
            word.to_lowercase()
        };
        if let Some(&highlight) = self.words.get(&word) {
            push(spans, at..end, highlight);
        }
        end
    }

    /// A keyword with punctuation at `at` that ends where a word could.
    fn symbol_at(&self, chars: &[char], at: usize) -> Option<(usize, Highlight)> {
        self.symbols.iter().find_map(|(symbol, highlight)| {
            let len = symbol.chars().count();
            let text = chars.get(at..at + len)?;
            let same = if self.case_sensitive {
                text.iter().copied().eq(symbol.chars())
            } else {
                text.iter()
                    .flat_map(|char| char.to_lowercase())
                    .eq(symbol.chars())
            };
            let ends_word = !chars
                .get(at + len)
                .is_some_and(|next| is_word_char(*next) && is_word_char(chars[at + len - 1]));
            (same && ends_word).then_some((len, *highlight))
        })
    }
}

/// The end of the number starting at `at`: digits with `_`, a fraction,
/// an exponent, hexadecimal, binary and octal forms, and a suffix of
/// letters (`10u8`, `1.5f`).
fn number_end(chars: &[char], at: usize) -> usize {
    let digit = |index: usize| chars.get(index).is_some_and(char::is_ascii_digit);
    let mut end = at;
    let radix = chars
        .get(at + 1)
        .copied()
        .map(|char| char.to_ascii_lowercase());
    if chars[at] == '0' && matches!(radix, Some('x' | 'b' | 'o')) {
        end += 2;
        while chars
            .get(end)
            .is_some_and(|char| char.is_ascii_hexdigit() || *char == '_')
        {
            end += 1;
        }
    } else {
        while chars
            .get(end)
            .is_some_and(|char| char.is_ascii_digit() || *char == '_')
        {
            end += 1;
        }
        if chars.get(end) == Some(&'.') && digit(end + 1) {
            end += 1;
            while chars
                .get(end)
                .is_some_and(|char| char.is_ascii_digit() || *char == '_')
            {
                end += 1;
            }
        }
        if matches!(chars.get(end), Some('e' | 'E')) {
            let sign = usize::from(matches!(chars.get(end + 1), Some('+' | '-')));
            if digit(end + 1 + sign) {
                end += 1 + sign;
                while digit(end) {
                    end += 1;
                }
            }
        }
    }
    while chars.get(end).is_some_and(|char| is_word_char(*char)) {
        end += 1;
    }
    end
}

/// Whether `token` stands in `chars` at `at`.
fn starts_with(chars: &[char], at: usize, token: &str) -> bool {
    (at..)
        .zip(token.chars())
        .all(|(index, char)| chars.get(index) == Some(&char))
}

/// Where `token` stands first in `chars` from `at` on.
fn find(chars: &[char], at: usize, token: &str) -> Option<usize> {
    (at..chars.len()).find(|&index| starts_with(chars, index, token))
}

/// Adds a span unless it is empty.
fn push(spans: &mut Vec<HighlightSpan>, range: Range<usize>, highlight: Highlight) {
    if range.start < range.end {
        spans.push(HighlightSpan {
            start: range.start,
            end: range.end,
            highlight,
        });
    }
}

/// The colours of a document in an own language, kept up to date as the
/// text changes. Reads lines only as far as asked for.
#[derive(Debug)]
pub struct CustomHighlighter {
    definition: Arc<LanguageDefinition>,
    /// The state at the start of each line read so far; the first line
    /// starts in code.
    states: Vec<LineState>,
}

impl CustomHighlighter {
    /// A highlighter for a document in the language `definition`.
    pub fn new(definition: Arc<LanguageDefinition>) -> Self {
        Self {
            definition,
            states: vec![LineState::default()],
        }
    }

    /// The text changed from line `line` on; what was read below it is
    /// read again when asked for.
    pub fn changed_from(&mut self, line: usize) {
        self.states.truncate(line + 1);
    }

    /// The colours of `lines` of `rope`, one list per line; lines past the
    /// end are left out.
    pub fn highlight_lines(&mut self, rope: &Rope, lines: Range<usize>) -> Vec<Vec<HighlightSpan>> {
        let end = lines.end.min(rope.len_lines());
        let start = lines.start.min(end);
        while self.states.len() <= start {
            let line = self.states.len() - 1;
            let (_, next) = self.read(rope, line);
            self.states.push(next);
        }
        (start..end)
            .map(|line| {
                let (spans, next) = self.read(rope, line);
                if self.states.len() == line + 1 {
                    self.states.push(next);
                }
                spans
            })
            .collect()
    }

    /// Colours line `line`, whose start state is known.
    fn read(&self, rope: &Rope, line: usize) -> (Vec<HighlightSpan>, LineState) {
        let mut text = rope.line(line).to_string();
        while text.ends_with(['\n', '\r']) {
            text.pop();
        }
        self.definition.highlight_line(self.states[line], &text)
    }
}
