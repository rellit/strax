//! Shaped lines kept between frames: only lines that are new or changed are
//! shaped again, so scrolling by one line shapes one.

use std::borrow::Cow;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::atomic::{AtomicU32, Ordering};

use iced::advanced::graphics::text::Paragraph;
use iced::advanced::text::{self, Paragraph as _};
use iced::{Color, Font, Pixels, Size, alignment, font};

use strax_app::display::{Decorations, DisplayLine, Ink};
use strax_app::highlights::{Extent, Highlights};
use strax_core::{
    Document, Highlight, HighlightSpan, InvisibleKind, InvisibleMarker, Invisibles, Line, Matcher,
    Selection, invisible_markers,
};

use super::FindMarks;
use crate::fonts::FontVersion;
use crate::theme::EditorTheme;

/// Labels (box abbreviations, line endings) are this much of the text size.
const LABEL_SCALE: f32 = 0.62;
/// Search matches marked per line at most; a line of one megabyte full of
/// matches would otherwise cost more than the frame.
const MATCHES_PER_LINE: usize = 10_000;

/// What the visible lines are drawn from besides their text.
#[derive(Clone, Copy)]
pub(super) struct LineSource<'a> {
    pub document: &'a Document,
    pub highlights: Option<&'a Highlights>,
    pub invisibles: Invisibles,
    /// Line endings are drawn whatever `invisibles` says.
    pub line_endings: bool,
    /// The selections touching the visible lines (for `selection` mode).
    pub selections: &'a [Selection],
    pub find: Option<FindMarks<'a>>,
}

/// A document and one of its states: [`Document::identity`] and
/// [`Document::revision`]. The editor keeps its cache when it shows another
/// document (a tab switch, a side of a comparison), and revisions count per
/// document, so a revision alone does not say whose state it is.
pub(super) type DocumentRevision = (u64, u64);

/// Document identity, revision and the char index of the cursor a bracket
/// pair was looked up for.
pub(super) type BracketKey = (u64, u64, usize);

/// Everything a drawn line depends on besides its text. A line whose key is
/// unchanged is not built again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct LineKey {
    /// [`Document::identity`], see [`DocumentRevision`].
    document: u64,
    text_revision: u64,
    window: Range<usize>,
    invisibles: Invisibles,
    line_endings: bool,
    selected: Vec<Range<usize>>,
    /// Text revision and lines covered (`Highlights::extent`) of the
    /// highlights.
    highlights: Option<(u64, Extent)>,
}

#[derive(Default)]
pub(super) struct Cache {
    /// The look the cached paragraphs were shaped with.
    theme: Option<EditorTheme>,
    /// The font system version they were shaped with; fonts added later
    /// (system fonts after the first frame) may fill in missing glyphs.
    font_version: Option<FontVersion>,
    pub char_width: f32,
    pub lines: HashMap<usize, ShapedLine>,
    pub numbers: HashMap<usize, Paragraph>,
    /// Colour and font per syntax category, looked up in the theme once.
    styles: HashMap<Highlight, (Color, Font)>,
    /// Small labels, shaped once per look.
    labels: HashMap<&'static str, Paragraph>,
    /// The bracket pair at the primary cursor for a document identity and
    /// revision.
    /// The bracket pair at a cursor, for the document revision and the
    /// cursor's char index.
    pub bracket: Option<(BracketKey, Option<(usize, usize)>)>,
    /// Search matches of the visible lines in char columns, for a document
    /// identity, text revision and query generation.
    pub matches: HashMap<usize, Vec<Range<usize>>>,
    matches_for: Option<(u64, u64, u64)>,
}

pub(super) struct ShapedLine {
    pub display: DisplayLine,
    pub paragraph: Paragraph,
    /// `None` for a line shaped on demand.
    key: Option<LineKey>,
}

impl ShapedLine {
    /// A line shaped on demand (outside the visible ones), without
    /// decorations; it has the same geometry as a decorated one.
    pub fn plain(
        document: &Document,
        line: usize,
        window: Range<usize>,
        theme: &EditorTheme,
    ) -> Self {
        let text = document.line(line).text;
        let display = DisplayLine::new(&text, document.tab_width(), window);
        let paragraph = shape(&display, theme, &mut HashMap::new());
        Self {
            display,
            paragraph,
            key: None,
        }
    }

    /// The x offset (relative to the paragraph) where `column` is drawn.
    /// Columns outside the shaped window lie far beyond its edges.
    pub fn x_of_column(&self, column: usize) -> f32 {
        match self.display.byte_of(column) {
            Some(byte) => x_of_byte(&self.paragraph, byte),
            None if column < self.display.first_column => -1.0e6,
            None => 1.0e6,
        }
    }

    /// The document column nearest to an x offset relative to the paragraph.
    pub fn column_at(&self, x: f32, line_height: f32) -> usize {
        self.display.column_of(self.byte_at(x, line_height))
    }

    /// The column whose drawn cell contains an x offset, if any.
    pub fn column_under(&self, x: f32, line_height: f32) -> Option<usize> {
        if x < 0.0 {
            return None;
        }
        let column = self.column_at(x, line_height);
        // The nearest edge may be the right one; step back to the cell.
        let column = if self.x_of_column(column) > x {
            column.checked_sub(1)?
        } else {
            column
        };
        let inside = x < self.x_of_column(column + 1);
        (inside && self.display.columns().contains(&column)).then_some(column)
    }

    fn byte_at(&self, x: f32, line_height: f32) -> usize {
        if x <= 0.0 {
            return 0;
        }
        self.paragraph
            .buffer()
            .hit(x, line_height / 2.0)
            .map_or(self.display.text.len(), |cursor| cursor.index)
    }
}

impl Cache {
    /// Drops everything shaped with another font or size.
    pub fn prepare(&mut self, theme: &EditorTheme) {
        let font_version = crate::fonts::version();
        if self.theme.as_ref() != Some(theme) || self.font_version != font_version {
            self.lines.clear();
            self.numbers.clear();
            self.styles.clear();
            self.labels.clear();
            let sample = "0123456789";
            let paragraph = shape_plain(sample, theme.font_size, theme);
            self.char_width = paragraph.min_bounds().width / sample.len() as f32;
            self.theme = Some(theme.clone());
            self.font_version = font_version;
        }
    }

    /// Shapes the visible lines that are new or changed and forgets the
    /// others. Unchanged lines are reused, so scrolling by one line shapes one.
    /// `window_of` gives the cells to shape of each line; lines without
    /// (folded away) are left out.
    pub fn shape_visible(
        &mut self,
        source: LineSource<'_>,
        theme: &EditorTheme,
        visible: Range<usize>,
        window_of: impl Fn(usize) -> Option<Range<usize>>,
    ) {
        let document = source.document;
        let text_revision = document.text_revision();
        let matches_for = source
            .find
            .map(|find| (document.identity(), text_revision, find.generation));
        if self.matches_for != matches_for {
            self.matches.clear();
            self.matches_for = matches_for;
        }
        for (index, line) in visible
            .clone()
            .zip(document.lines(visible.start, visible.len()))
        {
            let Some(window) = window_of(index) else {
                // Folded away: nothing of it is drawn.
                self.lines.remove(&index);
                self.numbers.remove(&index);
                continue;
            };
            let selected = match source.invisibles {
                Invisibles::Selection => selected_columns(document, index, source.selections),
                _ => Vec::new(),
            };
            let key = LineKey {
                document: document.identity(),
                text_revision,
                window,
                invisibles: source.invisibles,
                line_endings: source.line_endings,
                selected,
                highlights: source
                    .highlights
                    .map(|highlights| (highlights.text_revision, highlights.extent())),
            };
            if self
                .lines
                .get(&index)
                .is_none_or(|shaped| shaped.key.as_ref() != Some(&key))
            {
                self.build_line(source, theme, index, &line, key);
            }
            if let Some(find) = source.find {
                self.matches
                    .entry(index)
                    .or_insert_with(|| match_columns(find.matcher, &line.text));
            }
            self.numbers
                .entry(index)
                .or_insert_with(|| shape_plain(&(index + 1).to_string(), theme.font_size, theme));
        }
        self.lines.retain(|index, _| visible.contains(index));
        self.numbers.retain(|index, _| visible.contains(index));
        self.matches.retain(|index, _| visible.contains(index));
        self.prepare_labels(theme);
    }

    /// Builds the drawn form of a line and shapes it unless it looks the
    /// same as before (a new revision that did not touch this line).
    fn build_line(
        &mut self,
        source: LineSource<'_>,
        theme: &EditorTheme,
        index: usize,
        line: &Line<'_>,
        key: LineKey,
    ) {
        let document = source.document;
        let mut markers =
            invisible_markers(&line.text, line.ending, source.invisibles, &key.selected);
        if source.line_endings {
            add_line_ending(&mut markers, line);
        }
        let spans: Cow<'_, [HighlightSpan]> =
            source.highlights.map_or(Cow::Borrowed(&[]), |highlights| {
                highlights.spans_for(
                    index,
                    &line.text,
                    document.text_revision(),
                    document.len_lines(),
                )
            });
        let decorations = Decorations {
            markers: &markers,
            highlights: &spans,
        };
        let display = DisplayLine::decorated(
            &line.text,
            document.tab_width(),
            key.window.clone(),
            decorations,
        );
        match self.lines.get_mut(&index) {
            Some(shaped) if shaped.display == display => shaped.key = Some(key),
            _ => {
                let paragraph = shape(&display, theme, &mut self.styles);
                let shaped = ShapedLine {
                    display,
                    paragraph,
                    key: Some(key),
                };
                self.lines.insert(index, shaped);
            }
        }
    }

    /// Shapes the labels the visible lines need (box abbreviations, line
    /// endings) that are not shaped yet.
    fn prepare_labels(&mut self, theme: &EditorTheme) {
        let missing: Vec<&'static str> = self
            .lines
            .values()
            .flat_map(|shaped| {
                let boxes = shaped.display.boxes.iter().filter_map(|mark| mark.label);
                boxes.chain(shaped.display.ending.map(|ending| ending.name()))
            })
            .filter(|label| !self.labels.contains_key(label))
            .collect();
        for label in missing {
            self.labels
                .entry(label)
                .or_insert_with(|| shape_plain(label, theme.font_size * LABEL_SCALE, theme));
        }
    }

    /// Shapes signs drawn at text size beside the line numbers (the `+`
    /// and `−` of a comparison) once per look; [`Cache::label`] gives them.
    pub fn prepare_signs(&mut self, signs: &[&'static str], theme: &EditorTheme) {
        for sign in signs {
            self.labels
                .entry(sign)
                .or_insert_with(|| shape_plain(sign, theme.font_size, theme));
        }
    }

    /// A label shaped by the last [`Cache::shape_visible`].
    pub fn label(&self, label: &str) -> Option<&Paragraph> {
        self.labels.get(label)
    }
}

/// Adds the line ending of `line` after its last character unless the
/// invisibles mode already marked it.
fn add_line_ending(markers: &mut Vec<InvisibleMarker>, line: &Line<'_>) {
    let Some(ending) = line.ending else {
        return;
    };
    let marked = markers
        .last()
        .is_some_and(|marker| matches!(marker.kind, InvisibleKind::LineEnding(_)));
    if !marked {
        markers.push(InvisibleMarker {
            column: line.text.chars().count(),
            kind: InvisibleKind::LineEnding(ending),
        });
    }
}

/// The selected char columns of `line`; a range past the end of the text
/// selects the line ending (see `strax_core::invisible_markers`).
fn selected_columns(
    document: &Document,
    line: usize,
    selections: &[Selection],
) -> Vec<Range<usize>> {
    let start = document.line_to_char(line);
    let end = document.line_to_char(line + 1);
    selections
        .iter()
        .filter(|selection| !selection.is_empty())
        .filter(|selection| selection.start() < end && selection.end() > start)
        .map(|selection| selection.start().max(start) - start..selection.end().min(end) - start)
        .collect()
}

/// The matches of `matcher` in a line, as char columns.
fn match_columns(matcher: &Matcher, text: &str) -> Vec<Range<usize>> {
    let mut columns = Vec::new();
    // Bytes and chars counted so far, so the line is walked once.
    let (mut byte, mut column) = (0, 0);
    let mut advance = |to: usize| {
        column += text[byte..to].chars().count();
        byte = to;
        column
    };
    for range in matcher
        .find_in(text)
        .filter(|range| !range.is_empty())
        .take(MATCHES_PER_LINE)
    {
        let start = advance(range.start);
        let end = advance(range.end);
        columns.push(start..end);
    }
    columns
}

/// The colour and font of an ink.
fn ink_style(
    ink: Ink,
    theme: &EditorTheme,
    styles: &mut HashMap<Highlight, (Color, Font)>,
) -> (Color, Font) {
    match ink {
        Ink::Text => (theme.foreground, theme.font),
        Ink::Whitespace => (theme.whitespace, theme.font),
        Ink::UnusualSpace => (theme.control_char, theme.font),
        Ink::Syntax(highlight) => *styles.entry(highlight).or_insert_with(|| {
            let style = theme.source.syntax_style(highlight.name());
            let font = Font {
                weight: if style.bold {
                    font::Weight::Bold
                } else {
                    theme.font.weight
                },
                style: if style.italic {
                    font::Style::Italic
                } else {
                    theme.font.style
                },
                ..theme.font
            };
            (crate::theme::color(style.color), font)
        }),
    }
}

/// Shapes a display line: plain text in one colour, or spans per ink.
/// ASCII lines are shaped without complex shaping, which is faster and
/// applies no ligatures (the patched iced_graphics keeps `Basic` for spans).
fn shape(
    display: &DisplayLine,
    theme: &EditorTheme,
    styles: &mut HashMap<Highlight, (Color, Font)>,
) -> Paragraph {
    let shaping = if display.ascii {
        text::Shaping::Basic
    } else {
        text::Shaping::Advanced
    };
    let plain = match display.runs.as_slice() {
        [] => true,
        [run] => run.ink == Ink::Text,
        _ => false,
    };
    if plain {
        return Paragraph::with_text(text_of(
            display.text.as_str(),
            theme.font_size,
            theme,
            shaping,
        ));
    }
    let spans: Vec<text::Span<'_, ()>> = display
        .ink_ranges()
        .map(|(range, ink)| {
            let (color, font) = ink_style(ink, theme, styles);
            text::Span::new(&display.text[range])
                .color(color)
                .font(font)
        })
        .collect();
    Paragraph::with_spans(text_of(spans.as_slice(), theme.font_size, theme, shaping))
}

/// Shapes a short text that is never coloured by runs (numbers, labels).
fn shape_plain(content: &str, size: f32, theme: &EditorTheme) -> Paragraph {
    Paragraph::with_text(text_of(content, size, theme, text::Shaping::Basic))
}

fn text_of<T>(content: T, size: f32, theme: &EditorTheme, shaping: text::Shaping) -> text::Text<T> {
    text::Text {
        content,
        bounds: Size::new(f32::INFINITY, unique_height(theme.line_height)),
        size: Pixels(size),
        line_height: text::LineHeight::Absolute(Pixels(theme.line_height)),
        font: theme.font,
        align_x: text::Alignment::Left,
        align_y: alignment::Vertical::Top,
        shaping,
        wrapping: text::Wrapping::None,
    }
}

/// A bounds height that differs for every shaped paragraph.
///
/// iced 0.14 compares paragraphs by font, size and bounds, not by their text
/// (`PartialEq for Internal` in iced_graphics). tiny-skia's damage tracking
/// relies on that comparison, so after scrolling, a row whose new text has
/// the same width as the old one was not redrawn and showed stale text. A
/// single line without wrapping does not depend on the height, so a unique
/// height makes changed lines compare unequal without changing what is drawn.
fn unique_height(line_height: f32) -> f32 {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    // Integers up to 2^24 are exact in f32; wrapping after 2^20 shapes only
    // matters if the same row got the same number in two consecutive frames.
    let id = NEXT.fetch_add(1, Ordering::Relaxed) % (1 << 20);
    line_height + 1.0 + id as f32
}

/// The x offset of a byte position inside a shaped single-line paragraph.
fn x_of_byte(paragraph: &Paragraph, byte: usize) -> f32 {
    let buffer = paragraph.buffer();
    let Some(run) = buffer.layout_runs().next() else {
        return 0.0;
    };
    for glyph in run.glyphs {
        if glyph.start >= byte {
            return glyph.x;
        }
        if byte < glyph.end {
            // Inside a cluster (ligature, combining marks): interpolate.
            let part = (byte - glyph.start) as f32 / (glyph.end - glyph.start) as f32;
            return glyph.x + glyph.w * part;
        }
    }
    run.line_w
}
