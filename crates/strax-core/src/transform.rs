//! Text transforms for the selection: Base64 and URL encoding in both
//! directions, and JSON formatting that keeps key order, numbers and strings
//! exactly as written.

use std::fmt;
use std::ops::Range;

use crate::document::Document;
use crate::history::EditKind;
use crate::indent::map_selections;
use crate::selection::{Selection, Selections};
use crate::transaction::Change;

/// A transform that turns text into other text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Transform {
    /// The UTF-8 bytes of the text as Base64 (RFC 4648, standard alphabet,
    /// padded with `=`, no line breaks).
    Base64Encode,
    /// Base64 back to text. Accepts the standard and the URL-safe alphabet
    /// and missing padding, and ignores ASCII whitespace and line breaks. The
    /// decoded bytes must be UTF-8.
    Base64Decode,
    /// Percent-encoding like JavaScript's `encodeURIComponent`: letters,
    /// digits and `- _ . ! ~ * ' ( )` stay, every other UTF-8 byte becomes
    /// `%XX` with uppercase hex digits.
    UrlEncode,
    /// `%XX` sequences back to bytes; the result must be UTF-8. `+` stays
    /// `+`, other characters stay as they are.
    UrlDecode,
    /// Re-indents JSON: one value per line, `": "` after keys, empty `{}` and
    /// `[]` on one line. Key order, numbers, strings and literals stay
    /// exactly as written in the source.
    FormatJson,
}

/// Why a transform cannot be applied. Positions refer to the input text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransformError {
    /// The character at `char_index` (0-based) cannot stand there in Base64:
    /// it is in neither alphabet, it is padding too early or too much, or it
    /// follows the padding.
    InvalidBase64 { char_index: usize, ch: char },
    /// The Base64 text ends one character into a group of four, which cannot
    /// hold a whole byte. `char_index` (0-based) is that last character.
    IncompleteBase64 { char_index: usize },
    /// The decoded bytes are not UTF-8. `char_index` (0-based) is where in
    /// the input the first byte that does not fit comes from.
    NotUtf8 { char_index: usize },
    /// The `%` at `char_index` (0-based) is not followed by two hex digits.
    InvalidPercentEscape { char_index: usize },
    /// The text is not JSON. `line` and `column` are 1-based, the column
    /// counts characters; `char_index` is the same place, 0-based. `found`
    /// is the character there, `None` at the end of the text.
    InvalidJson {
        line: usize,
        column: usize,
        char_index: usize,
        expected: &'static str,
        found: Option<char>,
    },
}

impl TransformError {
    /// The 0-based char index in the input where the problem is, for
    /// placing the cursor there.
    pub fn char_index(&self) -> usize {
        match *self {
            Self::InvalidBase64 { char_index, .. }
            | Self::IncompleteBase64 { char_index }
            | Self::NotUtf8 { char_index }
            | Self::InvalidPercentEscape { char_index }
            | Self::InvalidJson { char_index, .. } => char_index,
        }
    }
}

impl fmt::Display for TransformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidBase64 { char_index, ch } => write!(
                f,
                "invalid Base64: unexpected {ch:?} at character {}",
                char_index + 1
            ),
            Self::IncompleteBase64 { char_index } => write!(
                f,
                "invalid Base64: the text ends with a single character of a group at character {}",
                char_index + 1
            ),
            Self::NotUtf8 { char_index } => write!(
                f,
                "the decoded bytes are not UTF-8 text (from character {})",
                char_index + 1
            ),
            Self::InvalidPercentEscape { char_index } => write!(
                f,
                "invalid URL encoding: '%' at character {} is not followed by two hex digits",
                char_index + 1
            ),
            Self::InvalidJson {
                line,
                column,
                expected,
                found,
                ..
            } => {
                write!(
                    f,
                    "invalid JSON at line {line}, column {column}: expected {expected}, found "
                )?;
                match found {
                    Some(ch) => write!(f, "{ch:?}"),
                    None => write!(f, "the end of the text"),
                }
            }
        }
    }
}

impl std::error::Error for TransformError {}

/// Applies `transform` to `text`. `indent_unit` (one level of indentation)
/// and `line_ending` only matter for [`Transform::FormatJson`].
pub fn apply_transform(
    transform: Transform,
    text: &str,
    indent_unit: &str,
    line_ending: &str,
) -> Result<String, TransformError> {
    match transform {
        Transform::Base64Encode => Ok(base64_encode(text)),
        Transform::Base64Decode => base64_decode(text),
        Transform::UrlEncode => Ok(url_encode(text)),
        Transform::UrlDecode => url_decode(text),
        Transform::FormatJson => format_json(text, indent_unit, line_ending),
    }
}

// Base64 (RFC 4648)

const BASE64_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64_encode(text: &str) -> String {
    let symbol = |bits: u32| char::from(BASE64_ALPHABET[(bits & 0x3F) as usize]);
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let group = chunk
            .iter()
            .enumerate()
            .fold(0u32, |group, (index, &byte)| {
                group | (u32::from(byte) << (16 - 8 * index))
            });
        // One byte needs two symbols, two bytes three, three bytes four.
        for index in 0..=chunk.len() {
            out.push(symbol(group >> (18 - 6 * index)));
        }
        for _ in chunk.len()..3 {
            out.push('=');
        }
    }
    out
}

/// The 6-bit value of a symbol of the standard or the URL-safe alphabet.
fn base64_value(ch: char) -> Option<u8> {
    let value = match ch {
        'A'..='Z' => ch as u32 - 'A' as u32,
        'a'..='z' => ch as u32 - 'a' as u32 + 26,
        '0'..='9' => ch as u32 - '0' as u32 + 52,
        '+' | '-' => 62,
        '/' | '_' => 63,
        _ => return None,
    };
    // At most 63, so the conversion always succeeds.
    u8::try_from(value).ok()
}

fn base64_decode(text: &str) -> Result<String, TransformError> {
    let mut bytes = Vec::with_capacity(text.len() / 4 * 3 + 2);
    let mut group = [0u8; 4];
    let mut filled = 0;
    let mut padding = 0;
    let mut last_symbol = 0;
    for (char_index, ch) in text.chars().enumerate() {
        if ch.is_ascii_whitespace() {
            continue;
        }
        let invalid = TransformError::InvalidBase64 { char_index, ch };
        if ch == '=' {
            // Padding completes a group of two or three symbols to four.
            if filled < 2 || filled + padding >= 4 {
                return Err(invalid);
            }
            padding += 1;
            continue;
        }
        let Some(value) = base64_value(ch) else {
            return Err(invalid);
        };
        if padding > 0 {
            return Err(invalid);
        }
        group[filled] = value;
        filled += 1;
        last_symbol = char_index;
        if filled == 4 {
            push_base64_group(&mut bytes, &group, 4);
            filled = 0;
        }
    }
    if filled == 1 {
        return Err(TransformError::IncompleteBase64 {
            char_index: last_symbol,
        });
    }
    push_base64_group(&mut bytes, &group, filled);
    String::from_utf8(bytes).map_err(|error| TransformError::NotUtf8 {
        char_index: base64_source(text, error.utf8_error().valid_up_to()),
    })
}

/// Appends the bytes `filled` symbols of `group` encode: none for zero or
/// one symbol, one byte for two, two for three, three for four.
fn push_base64_group(bytes: &mut Vec<u8>, group: &[u8; 4], filled: usize) {
    let [a, b, c, d] = *group;
    let decoded = [(a << 2) | (b >> 4), (b << 4) | (c >> 2), (c << 6) | d];
    bytes.extend_from_slice(&decoded[..filled.saturating_sub(1)]);
}

/// The char index of the Base64 symbol where decoded byte `byte_index`
/// starts: byte `3g + k` of group `g` starts in symbol `4g + k`.
fn base64_source(text: &str, byte_index: usize) -> usize {
    let symbol = byte_index / 3 * 4 + byte_index % 3;
    text.chars()
        .enumerate()
        .filter(|&(_, ch)| !ch.is_ascii_whitespace() && ch != '=')
        .nth(symbol)
        .map_or(0, |(char_index, _)| char_index)
}

// URL encoding (encodeURIComponent)

const HEX_DIGITS: &[u8; 16] = b"0123456789ABCDEF";

fn url_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for &byte in text.as_bytes() {
        let kept = byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte);
        if kept {
            out.push(char::from(byte));
        } else {
            out.push('%');
            out.push(char::from(HEX_DIGITS[usize::from(byte >> 4)]));
            out.push(char::from(HEX_DIGITS[usize::from(byte & 0x0F)]));
        }
    }
    out
}

fn hex_value(byte: u8) -> Option<u8> {
    // A single hex digit always fits into a byte.
    char::from(byte)
        .to_digit(16)
        .and_then(|digit| u8::try_from(digit).ok())
}

fn url_decode(text: &str) -> Result<String, TransformError> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut position = 0;
    while let Some(&byte) = bytes.get(position) {
        if byte != b'%' {
            out.push(byte);
            position += 1;
            continue;
        }
        let digit = |offset: usize| bytes.get(position + offset).copied().and_then(hex_value);
        let (Some(high), Some(low)) = (digit(1), digit(2)) else {
            return Err(TransformError::InvalidPercentEscape {
                char_index: char_index_at(text, position),
            });
        };
        out.push((high << 4) | low);
        position += 3;
    }
    String::from_utf8(out).map_err(|error| TransformError::NotUtf8 {
        char_index: url_source(text, error.utf8_error().valid_up_to()),
    })
}

/// The char index in a valid URL-encoded `text` where decoded byte
/// `byte_index` comes from: each `%XX` gives one byte, every other byte
/// stands for itself.
fn url_source(text: &str, byte_index: usize) -> usize {
    let bytes = text.as_bytes();
    let mut position = 0;
    for _ in 0..byte_index {
        position += if bytes.get(position) == Some(&b'%') {
            3
        } else {
            1
        };
    }
    char_index_at(text, position)
}

/// The number of chars that start before byte `byte` of `text`.
fn char_index_at(text: &str, byte: usize) -> usize {
    text.char_indices()
        .take_while(|&(start, _)| start < byte)
        .count()
}

// JSON (RFC 8259)

fn format_json(text: &str, indent_unit: &str, line_ending: &str) -> Result<String, TransformError> {
    let mut formatter = JsonFormatter {
        text,
        position: 0,
        out: String::with_capacity(text.len() + text.len() / 2),
        open: Vec::new(),
        indent_unit,
        line_ending,
    };
    formatter.run()?;
    Ok(formatter.out)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Container {
    Object,
    Array,
}

impl Container {
    fn brackets(self) -> (u8, u8) {
        match self {
            Self::Object => (b'{', b'}'),
            Self::Array => (b'[', b']'),
        }
    }
}

/// What the formatter reads next.
enum Next {
    Value,
    /// A comma or the end of the innermost open container, or the end of
    /// the text when no container is open.
    AfterValue,
}

/// A tokenizer and structural validator in one pass that copies every token
/// from the source. It keeps open containers on its own stack instead of
/// recursing, so deep nesting cannot overflow the call stack.
struct JsonFormatter<'t> {
    text: &'t str,
    /// Byte position in `text`; always at a char boundary, because the
    /// formatter only steps over ASCII bytes or whole strings.
    position: usize,
    out: String,
    open: Vec<Container>,
    indent_unit: &'t str,
    line_ending: &'t str,
}

impl JsonFormatter<'_> {
    fn run(&mut self) -> Result<(), TransformError> {
        let mut next = Next::Value;
        loop {
            self.skip_whitespace();
            next = match next {
                Next::Value => self.value()?,
                Next::AfterValue => match self.open.last() {
                    Some(&container) => self.after_member(container)?,
                    None => break,
                },
            };
        }
        if self.peek().is_some() {
            return Err(self.error("the end of the text"));
        }
        Ok(())
    }

    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.position).copied()
    }

    fn skip_whitespace(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.position += 1;
        }
    }

    fn new_line(&mut self) {
        self.out.push_str(self.line_ending);
        // Without an indent unit, deep nesting must not cost a loop per line.
        if !self.indent_unit.is_empty() {
            for _ in 0..self.open.len() {
                self.out.push_str(self.indent_unit);
            }
        }
    }

    fn value(&mut self) -> Result<Next, TransformError> {
        match self.peek() {
            Some(b'{') => self.open_container(Container::Object),
            Some(b'[') => self.open_container(Container::Array),
            Some(b'"') => {
                self.string()?;
                Ok(Next::AfterValue)
            }
            Some(b'-' | b'0'..=b'9') => {
                self.number()?;
                Ok(Next::AfterValue)
            }
            Some(b't') => self.literal("true", "'true'"),
            Some(b'f') => self.literal("false", "'false'"),
            Some(b'n') => self.literal("null", "'null'"),
            _ => Err(self.error("a value")),
        }
    }

    fn open_container(&mut self, container: Container) -> Result<Next, TransformError> {
        let (open, close) = container.brackets();
        self.position += 1;
        self.skip_whitespace();
        self.out.push(char::from(open));
        if self.peek() == Some(close) {
            self.position += 1;
            self.out.push(char::from(close));
            return Ok(Next::AfterValue);
        }
        self.open.push(container);
        self.new_line();
        if container == Container::Object {
            self.key("a key in double quotes or '}'")?;
        }
        Ok(Next::Value)
    }

    fn after_member(&mut self, container: Container) -> Result<Next, TransformError> {
        let (_, close) = container.brackets();
        match self.peek() {
            Some(b',') => {
                self.position += 1;
                self.out.push(',');
                self.new_line();
                if container == Container::Object {
                    self.skip_whitespace();
                    self.key("a key in double quotes")?;
                }
                Ok(Next::Value)
            }
            Some(byte) if byte == close => {
                self.position += 1;
                self.open.pop();
                self.new_line();
                self.out.push(char::from(close));
                Ok(Next::AfterValue)
            }
            _ => Err(self.error(match container {
                Container::Object => "',' or '}'",
                Container::Array => "',' or ']'",
            })),
        }
    }

    /// A key and its colon; the value follows.
    fn key(&mut self, expected: &'static str) -> Result<(), TransformError> {
        if self.peek() != Some(b'"') {
            return Err(self.error(expected));
        }
        self.string()?;
        self.skip_whitespace();
        if self.peek() != Some(b':') {
            return Err(self.error("':'"));
        }
        self.position += 1;
        self.out.push_str(": ");
        Ok(())
    }

    fn string(&mut self) -> Result<(), TransformError> {
        let start = self.position;
        self.position += 1;
        loop {
            match self.peek() {
                None => return Err(self.error("'\"' to close the string")),
                Some(b'"') => break,
                Some(b'\\') => {
                    self.position += 1;
                    self.escape()?;
                }
                Some(0x00..=0x1F) => {
                    return Err(self.error("an escape sequence instead of a control character"));
                }
                // Bytes of multi-byte characters are all 0x80 or above, so
                // the loop never stops inside a character.
                Some(_) => self.position += 1,
            }
        }
        self.position += 1;
        self.copy_from(start);
        Ok(())
    }

    fn escape(&mut self) -> Result<(), TransformError> {
        match self.peek() {
            Some(b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't') => {
                self.position += 1;
                Ok(())
            }
            Some(b'u') => {
                self.position += 1;
                for _ in 0..4 {
                    if !self.peek().is_some_and(|byte| byte.is_ascii_hexdigit()) {
                        return Err(self.error("four hex digits after \\u"));
                    }
                    self.position += 1;
                }
                Ok(())
            }
            _ => Err(self.error(
                "an escape sequence: \\\" \\\\ \\/ \\b \\f \\n \\r \\t or \\u and four hex digits",
            )),
        }
    }

    /// `-? (0 | [1-9][0-9]*) (. [0-9]+)? ([eE] [+-]? [0-9]+)?`
    fn number(&mut self) -> Result<(), TransformError> {
        let start = self.position;
        if self.peek() == Some(b'-') {
            self.position += 1;
        }
        match self.peek() {
            Some(b'0') => {
                self.position += 1;
                if self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                    return Err(self.error("no digit after a leading zero"));
                }
            }
            Some(b'1'..=b'9') => self.digits("a digit")?,
            _ => return Err(self.error("a digit after '-'")),
        }
        if self.peek() == Some(b'.') {
            self.position += 1;
            self.digits("a digit after '.'")?;
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.position += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.position += 1;
            }
            self.digits("a digit in the exponent")?;
        }
        self.copy_from(start);
        Ok(())
    }

    /// One or more digits.
    fn digits(&mut self, expected: &'static str) -> Result<(), TransformError> {
        if !self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
            return Err(self.error(expected));
        }
        while self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
            self.position += 1;
        }
        Ok(())
    }

    fn literal(&mut self, word: &str, expected: &'static str) -> Result<Next, TransformError> {
        let rest = &self.text.as_bytes()[self.position..];
        if !rest.starts_with(word.as_bytes()) {
            return Err(self.error(expected));
        }
        self.position += word.len();
        self.out.push_str(word);
        Ok(Next::AfterValue)
    }

    /// Copies the source text of the token that started at `start`.
    fn copy_from(&mut self, start: usize) {
        if let Some(token) = self.text.get(start..self.position) {
            self.out.push_str(token);
        }
    }

    fn error(&self, expected: &'static str) -> TransformError {
        let (line, column, char_index) = line_and_column(self.text, self.position);
        TransformError::InvalidJson {
            line,
            column,
            char_index,
            expected,
            found: self
                .text
                .get(self.position..)
                .and_then(|rest| rest.chars().next()),
        }
    }
}

/// 1-based line and column (in chars) and the 0-based char index of byte
/// `byte`. Lines end with LF, CR or CRLF.
fn line_and_column(text: &str, byte: usize) -> (usize, usize, usize) {
    let (mut line, mut column, mut char_index) = (1, 1, 0);
    let mut after_cr = false;
    for (_, ch) in text.char_indices().take_while(|&(start, _)| start < byte) {
        char_index += 1;
        match ch {
            '\n' if after_cr => {}
            '\r' | '\n' => {
                line += 1;
                column = 1;
            }
            _ => column += 1,
        }
        after_cr = ch == '\r';
    }
    (line, column, char_index)
}

/// A transform that failed on a document: the error and where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransformFailure {
    pub error: TransformError,
    /// Char index in the document, for placing the cursor there.
    pub position: usize,
}

impl fmt::Display for TransformFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.error.fmt(f)
    }
}

impl std::error::Error for TransformFailure {}

impl Document {
    /// Applies `transform` to every non-empty selection, or to the whole
    /// text when nothing is selected, as one undo step. JSON is indented
    /// with the document's indentation and line ending. If any part fails,
    /// nothing changes. Returns whether the text changed.
    pub fn transform(&mut self, transform: Transform) -> Result<bool, TransformFailure> {
        let whole = self.selections.iter().all(Selection::is_empty);
        let unit = self.indentation().unit();
        let eol = self.line_ending.as_str();
        let ranges: Vec<Range<usize>> = if whole {
            std::iter::once(0..self.len_chars()).collect()
        } else {
            self.selections
                .iter()
                .filter(|selection| !selection.is_empty())
                .map(Selection::range)
                .collect()
        };
        let mut changes = Vec::with_capacity(ranges.len());
        for range in ranges {
            let text = self.text.slice(range.clone()).to_string();
            let result = apply_transform(transform, &text, &unit, eol).map_err(|error| {
                TransformFailure {
                    position: range.start + error.char_index(),
                    error,
                }
            })?;
            if result != text {
                changes.push(Change {
                    start: range.start,
                    end: range.end,
                    text: result,
                });
            }
        }
        if changes.is_empty() {
            return Ok(false);
        }
        let changed = if whole {
            self.transact(EditKind::Other, false, changes, map_selections)
        } else {
            let starts: Vec<usize> = changes.iter().map(|change| change.start).collect();
            self.transact(EditKind::Other, false, changes, |applied, before| {
                let mapped = before
                    .iter()
                    .map(|selection| {
                        let changed = starts.binary_search(&selection.start()).ok();
                        match changed {
                            Some(index) if !selection.is_empty() => {
                                let (start, end) = (applied.start_of(index), applied.end_of(index));
                                let (anchor, head) = if selection.anchor <= selection.head {
                                    (start, end)
                                } else {
                                    (end, start)
                                };
                                Selection {
                                    anchor,
                                    head,
                                    goal_column: None,
                                }
                            }
                            _ => applied.map_selection(selection),
                        }
                    })
                    .collect();
                Selections::with_primary(mapped, before.primary_index())
            })
        };
        if changed {
            self.revision += 1;
        }
        Ok(changed)
    }
}
