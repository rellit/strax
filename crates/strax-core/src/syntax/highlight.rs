//! Highlight categories and painting query captures onto the visible lines.

use std::ops::Range;

use ropey::Rope;
use tree_sitter::{QueryCursor, StreamingIterator};

use super::grammar::GrammarConfig;
use super::input::RopeText;
use super::layer::Layer;

/// A syntax category a theme gives a colour and style. Names follow the
/// tree-sitter capture names (`keyword`, `string` …).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Highlight {
    Keyword,
    String,
    /// Escape sequences inside strings (`\n`).
    Escape,
    Comment,
    /// Functions and methods, defined or called.
    Function,
    /// Types and constructors.
    Type,
    Number,
    /// Constants and built-in values (`true`, `None`, `ALL_CAPS`).
    Constant,
    /// Markup tag names.
    Tag,
    /// Markup attributes, decorators and annotations.
    Attribute,
    /// Fields, properties and keys.
    Property,
    Operator,
    Punctuation,
    Variable,
    /// Labels and lifetimes.
    Label,
    /// Modules and namespaces.
    Module,
    /// Markdown headings.
    Heading,
    /// Markdown emphasis (`*text*`).
    Emphasis,
    /// Markdown strong emphasis (`**text**`).
    Strong,
    /// Links and URLs.
    Link,
    /// Code spans and code blocks in Markdown, CDATA in XML.
    Raw,
}

impl Highlight {
    /// Every category, in the order of the theme file.
    pub const ALL: &'static [Highlight] = &[
        Highlight::Keyword,
        Highlight::String,
        Highlight::Escape,
        Highlight::Comment,
        Highlight::Function,
        Highlight::Type,
        Highlight::Number,
        Highlight::Constant,
        Highlight::Tag,
        Highlight::Attribute,
        Highlight::Property,
        Highlight::Operator,
        Highlight::Punctuation,
        Highlight::Variable,
        Highlight::Label,
        Highlight::Module,
        Highlight::Heading,
        Highlight::Emphasis,
        Highlight::Strong,
        Highlight::Link,
        Highlight::Raw,
    ];

    /// The stable key of the category in theme files.
    pub fn name(self) -> &'static str {
        match self {
            Highlight::Keyword => "keyword",
            Highlight::String => "string",
            Highlight::Escape => "escape",
            Highlight::Comment => "comment",
            Highlight::Function => "function",
            Highlight::Type => "type",
            Highlight::Number => "number",
            Highlight::Constant => "constant",
            Highlight::Tag => "tag",
            Highlight::Attribute => "attribute",
            Highlight::Property => "property",
            Highlight::Operator => "operator",
            Highlight::Punctuation => "punctuation",
            Highlight::Variable => "variable",
            Highlight::Label => "label",
            Highlight::Module => "module",
            Highlight::Heading => "heading",
            Highlight::Emphasis => "emphasis",
            Highlight::Strong => "strong",
            Highlight::Link => "link",
            Highlight::Raw => "raw",
        }
    }

    /// The category with this [`name`](Self::name).
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|highlight| highlight.name() == name)
    }
}

/// A highlighted run within one line, in char columns of the line (end
/// exclusive, line ending not included).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HighlightSpan {
    pub start: usize,
    pub end: usize,
    pub highlight: Highlight,
}

/// What a query capture does to the text it covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CaptureEffect {
    /// Not a highlight (`@injection.content`, `@_name`, `@spell`).
    Ignore,
    /// Back to plain text, for code embedded in a string or block
    /// (`@embedded`, `@none`).
    Clear,
    Paint(Highlight),
}

/// Maps a capture name to its effect: the full name first, then shorter
/// prefixes, so `keyword.control.import` falls back to `keyword`.
pub(crate) fn capture_effect(name: &str) -> CaptureEffect {
    let mut name = name;
    loop {
        if let Some(effect) = effect_of_exact_name(name) {
            return effect;
        }
        match name.rfind('.') {
            Some(dot) => name = &name[..dot],
            None => return CaptureEffect::Ignore,
        }
    }
}

fn effect_of_exact_name(name: &str) -> Option<CaptureEffect> {
    use CaptureEffect::{Clear, Paint};
    Some(match name {
        "keyword" | "conditional" | "repeat" | "include" | "exception" | "storageclass" => {
            Paint(Highlight::Keyword)
        }
        // `self`, `this`, `super`: themes colour them like keywords.
        "variable.builtin" => Paint(Highlight::Keyword),
        "string" | "character" => Paint(Highlight::String),
        "string.special.key" => Paint(Highlight::Property),
        "escape" | "string.escape" => Paint(Highlight::Escape),
        "comment" => Paint(Highlight::Comment),
        "function" | "method" => Paint(Highlight::Function),
        "type" | "constructor" => Paint(Highlight::Type),
        "number" | "float" => Paint(Highlight::Number),
        "constant" | "boolean" => Paint(Highlight::Constant),
        "tag" => Paint(Highlight::Tag),
        "attribute" => Paint(Highlight::Attribute),
        "property" | "field" => Paint(Highlight::Property),
        "operator" => Paint(Highlight::Operator),
        "punctuation" | "delimiter" => Paint(Highlight::Punctuation),
        "variable" | "parameter" => Paint(Highlight::Variable),
        "label" => Paint(Highlight::Label),
        "module" | "namespace" => Paint(Highlight::Module),
        "text.title" | "markup.heading" => Paint(Highlight::Heading),
        "text.emphasis" | "markup.italic" => Paint(Highlight::Emphasis),
        "text.strong" | "markup.bold" => Paint(Highlight::Strong),
        "text.uri" | "text.reference" | "markup.link" => Paint(Highlight::Link),
        "text.literal" | "markup.raw" => Paint(Highlight::Raw),
        "embedded" | "none" => Clear,
        _ => return None,
    })
}

/// The visible lines being highlighted: one cell per char, painted layer by
/// layer and capture by capture; the last paint of a cell wins.
pub(crate) struct Canvas {
    /// Byte range of the painted text.
    bytes: Range<usize>,
    /// Char index of the first cell.
    first_char: usize,
    cells: Vec<Option<Highlight>>,
}

struct Capture {
    bytes: Range<usize>,
    /// Higher wins among captures of the same range.
    priority: (u32, usize),
    effect: CaptureEffect,
}

impl Canvas {
    /// A blank canvas for the chars `chars` of `rope`; `chars` must lie
    /// within the rope.
    pub fn new(rope: &Rope, chars: Range<usize>) -> Self {
        Canvas {
            bytes: rope.char_to_byte(chars.start)..rope.char_to_byte(chars.end),
            first_char: chars.start,
            cells: vec![None; chars.end - chars.start],
        }
    }

    pub fn bytes(&self) -> Range<usize> {
        self.bytes.clone()
    }

    /// Paints the highlight captures of one layer. Larger nodes are painted
    /// first, so a node inside another (an escape in a string) wins; among
    /// captures of the same range the more specific, then the later pattern
    /// wins (see `grammar::specificity`).
    pub fn paint_layer(&mut self, rope: &Rope, layer: &Layer, config: &GrammarConfig) {
        let mut captures = Vec::new();
        let mut cursor = QueryCursor::new();
        cursor.set_byte_range(self.bytes.clone());
        let mut matches = cursor.matches(
            &config.highlights,
            layer.tree.root_node(),
            RopeText::new(rope),
        );
        while let Some(found) = matches.next() {
            for capture in found.captures() {
                let effect = config
                    .capture_effects
                    .get(capture.index as usize)
                    .copied()
                    .unwrap_or(CaptureEffect::Ignore);
                if effect == CaptureEffect::Ignore {
                    continue;
                }
                let specificity = config
                    .pattern_specificity
                    .get(found.pattern_index)
                    .copied()
                    .unwrap_or_default();
                captures.push(Capture {
                    bytes: capture.node.byte_range(),
                    priority: (specificity, found.pattern_index),
                    effect,
                });
            }
        }
        captures.sort_by(|a, b| {
            let a_len = a.bytes.end - a.bytes.start;
            let b_len = b.bytes.end - b.bytes.start;
            b_len.cmp(&a_len).then(a.priority.cmp(&b.priority))
        });
        for capture in captures {
            let paint = match capture.effect {
                CaptureEffect::Paint(highlight) => Some(highlight),
                _ => None,
            };
            for bytes in layer.clip(capture.bytes) {
                self.fill(rope, bytes, paint);
            }
        }
    }

    fn fill(&mut self, rope: &Rope, bytes: Range<usize>, paint: Option<Highlight>) {
        let start = bytes.start.max(self.bytes.start);
        let end = bytes.end.min(self.bytes.end);
        if start >= end {
            return;
        }
        let first = rope.byte_to_char(start) - self.first_char;
        let last = rope.byte_to_char(end) - self.first_char;
        if let Some(cells) = self.cells.get_mut(first..last) {
            cells.fill(paint);
        }
    }

    /// The painted cells of each line in `lines` as spans; line endings are
    /// left out.
    pub fn into_spans(self, rope: &Rope, lines: Range<usize>) -> Vec<Vec<HighlightSpan>> {
        lines
            .map(|line| {
                let start = rope.line_to_char(line);
                let slice = rope.line(line);
                let len = slice.len_chars() - line_ending_len(&slice);
                let from = start.saturating_sub(self.first_char).min(self.cells.len());
                let to = (from + len).min(self.cells.len());
                spans_of(&self.cells[from..to])
            })
            .collect()
    }
}

fn line_ending_len(line: &ropey::RopeSlice) -> usize {
    let len = line.len_chars();
    let last = len.checked_sub(1).map(|index| line.char(index));
    let before_last = len.checked_sub(2).map(|index| line.char(index));
    match (before_last, last) {
        (Some('\r'), Some('\n')) => 2,
        (_, Some('\n' | '\r')) => 1,
        _ => 0,
    }
}

fn spans_of(cells: &[Option<Highlight>]) -> Vec<HighlightSpan> {
    let mut spans: Vec<HighlightSpan> = Vec::new();
    for (column, cell) in cells.iter().enumerate() {
        let Some(highlight) = *cell else { continue };
        match spans.last_mut() {
            Some(last) if last.end == column && last.highlight == highlight => last.end += 1,
            _ => spans.push(HighlightSpan {
                start: column,
                end: column + 1,
                highlight,
            }),
        }
    }
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlight_names_round_trip() {
        for &highlight in Highlight::ALL {
            assert_eq!(Highlight::from_name(highlight.name()), Some(highlight));
        }
    }

    #[test]
    fn capture_names_fall_back_to_their_prefix() {
        assert_eq!(
            capture_effect("keyword.control.import"),
            CaptureEffect::Paint(Highlight::Keyword)
        );
        assert_eq!(
            capture_effect("function.method.builtin"),
            CaptureEffect::Paint(Highlight::Function)
        );
        assert_eq!(
            capture_effect("string.escape"),
            CaptureEffect::Paint(Highlight::Escape)
        );
        assert_eq!(capture_effect("injection.content"), CaptureEffect::Ignore);
        assert_eq!(capture_effect("embedded"), CaptureEffect::Clear);
    }

    #[test]
    fn equal_neighbouring_cells_merge_into_one_span() {
        let keyword = Some(Highlight::Keyword);
        let spans = spans_of(&[keyword, keyword, None, keyword]);
        assert_eq!(
            spans,
            vec![
                HighlightSpan {
                    start: 0,
                    end: 2,
                    highlight: Highlight::Keyword
                },
                HighlightSpan {
                    start: 3,
                    end: 4,
                    highlight: Highlight::Keyword
                },
            ]
        );
    }
}
