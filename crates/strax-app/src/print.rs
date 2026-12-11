//! Printing (GOAL.md, M31; docs/DESIGN.md, "Drucken"): the text as a PDF
//! with the editor font embedded, line numbers, syntax colours and a header
//! on each page. Strax does not talk to printers itself: the PDF opens in
//! the system's viewer, which knows them. Layout and PDF writing only, no
//! window, so it can be tested.
//!
//! The PDF is written by hand, it needs little: pages with text in one
//! font family, embedded whole as TrueType (`FontFile2`) and addressed by
//! glyph ids (`Identity-H`), with a `ToUnicode` map so the text can be
//! searched and copied. Nothing is compressed.

use std::collections::{BTreeMap, HashMap};
use std::fmt::{self, Write as _};
use std::ops::Range;

use strax_core::{Color, Highlight, HighlightSpan, Theme};

/// The size of a page in PostScript points (1/72 inch).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageSize {
    pub width: f32,
    pub height: f32,
}

/// ISO A4, 210 × 297 mm.
pub const A4: PageSize = PageSize {
    width: 595.28,
    height: 841.89,
};

/// 15 mm on every side.
const MARGIN: f32 = 42.52;
const FONT_SIZE: f32 = 9.0;
const LINE_HEIGHT: f32 = 11.5;
const HEADER_SIZE: f32 = 8.0;
/// From the header's baseline down to its rule and to the first line.
const RULE_GAP: f32 = 5.0;
const HEADER_GAP: f32 = 20.0;
/// Columns between the line numbers and the text.
const NUMBER_GAP: usize = 2;
/// Line numbers have at least this many digits, so short files look alike.
const MIN_DIGITS: usize = 3;

/// The four styles of the editor font, as TrueType files.
#[derive(Debug, Clone, Copy)]
pub struct PrintFonts<'a> {
    pub regular: &'a [u8],
    pub bold: &'a [u8],
    pub italic: &'a [u8],
    pub bold_italic: &'a [u8],
}

/// What to print.
#[derive(Debug, Clone, Copy)]
pub struct PrintJob<'a> {
    /// At the top of every page: the file's name or path.
    pub title: &'a str,
    /// The lines of the text, without line endings.
    pub lines: &'a [String],
    /// The syntax spans of each line; missing lines have no colours.
    pub spans: &'a [Vec<HighlightSpan>],
    pub tab_width: usize,
    /// The colours; paper is white, so a light theme.
    pub theme: &'a Theme,
    pub page: PageSize,
}

/// Why no PDF could be made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrintError {
    /// A font file could not be read.
    Font(String),
}

impl fmt::Display for PrintError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PrintError::Font(style) => write!(formatter, "the {style} editor font cannot be read"),
        }
    }
}

impl std::error::Error for PrintError {}

/// How the text fits the pages.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageLayout {
    /// Text columns beside the line numbers; longer lines wrap.
    pub columns: usize,
    pub digits: usize,
    pub rows_per_page: usize,
    char_width: f32,
}

impl PageLayout {
    /// The layout for a text of `len_lines` lines in a font whose glyphs
    /// are `advance` em wide.
    pub fn new(page: PageSize, len_lines: usize, advance: f32) -> Self {
        let char_width = FONT_SIZE * advance;
        let digits = len_lines.max(1).to_string().len().max(MIN_DIGITS);
        let all_columns = ((page.width - 2.0 * MARGIN) / char_width).floor() as usize;
        let columns = all_columns.saturating_sub(digits + NUMBER_GAP).max(1);
        let first = first_baseline(page);
        let rows_per_page = (((first - MARGIN) / LINE_HEIGHT).floor() as usize + 1).max(1);
        Self {
            columns,
            digits,
            rows_per_page,
            char_width,
        }
    }

    /// The pages `rows` rows need; at least one, also for no text.
    pub fn pages(&self, rows: usize) -> usize {
        rows.div_ceil(self.rows_per_page).max(1)
    }
}

/// The baseline of the header.
fn header_baseline(page: PageSize) -> f32 {
    page.height - MARGIN - HEADER_SIZE
}

/// The baseline of the first row of text.
fn first_baseline(page: PageSize) -> f32 {
    header_baseline(page) - HEADER_GAP
}

/// One printed cell: a character and the highlight it has.
type Cell = (char, Option<Highlight>);

/// The cells of a line: tabs expanded to the next tab stop, control
/// characters as spaces.
pub fn cells(
    text: &str,
    spans: &[HighlightSpan],
    tab_width: usize,
) -> Vec<(char, Option<Highlight>)> {
    let tab_width = tab_width.max(1);
    let mut cells: Vec<Cell> = Vec::with_capacity(text.len());
    let mut spans = spans.iter().peekable();
    for (index, char) in text.chars().enumerate() {
        while spans.next_if(|span| span.end <= index).is_some() {}
        let highlight = spans
            .peek()
            .filter(|span| span.start <= index)
            .map(|span| span.highlight);
        if char == '\t' {
            let width = tab_width - cells.len() % tab_width;
            cells.extend(std::iter::repeat_n((' ', highlight), width));
        } else if char.is_control() {
            cells.push((' ', highlight));
        } else {
            cells.push((char, highlight));
        }
    }
    cells
}

/// The rows of a line of `cells` at `columns` columns, as ranges of
/// cells. As in the editor (GOAL.md, M27) a row breaks after its last
/// space, else inside the word; spaces at the edge stay on the row and are
/// not drawn. An empty line is one empty row.
pub fn rows(cells: &[(char, Option<Highlight>)], columns: usize) -> Vec<Range<usize>> {
    let columns = columns.max(1);
    let mut rows = Vec::new();
    let mut start = 0;
    while cells.len() - start > columns {
        let edge = start + columns;
        let mut end = (start + 1..=edge)
            .rev()
            .find(|&end| cells[end - 1].0 == ' ')
            .unwrap_or(edge);
        while end < cells.len() && cells[end].0 == ' ' {
            end += 1;
        }
        rows.push(start..end);
        start = end;
    }
    rows.push(start..cells.len());
    rows
}

/// The PDF of `job`, set in `fonts`.
pub fn pdf(job: &PrintJob<'_>, fonts: &PrintFonts<'_>) -> Result<Vec<u8>, PrintError> {
    let mut faces = Faces::new(fonts)?;
    let layout = PageLayout::new(job.page, job.lines.len(), faces.advance());
    let lines: Vec<Vec<Cell>> = job
        .lines
        .iter()
        .enumerate()
        .map(|(index, text)| {
            let spans = job.spans.get(index).map_or(&[][..], Vec::as_slice);
            cells(text, spans, job.tab_width)
        })
        .collect();
    let line_rows: Vec<Vec<Range<usize>>> = lines
        .iter()
        .map(|cells| rows(cells, layout.columns))
        .collect();
    let pages = layout.pages(line_rows.iter().map(Vec::len).sum());

    let mut writer = Writer::new();
    let catalog = writer.reserve();
    let pages_id = writer.reserve();
    let info = writer.reserve();
    let resources = writer.reserve();
    let mut page_ids = Vec::with_capacity(pages);
    let mut painter = Painter::new(job, &layout, &mut faces);
    let mut page_rows: Vec<Row<'_>> = Vec::with_capacity(layout.rows_per_page);
    let mut add_page = |rows: &[Row<'_>], painter: &mut Painter<'_, '_>| {
        let number = page_ids.len() + 1;
        let content = painter.page(rows, number, pages);
        let content_id = writer.reserve();
        writer.stream(content_id, "", content.as_bytes());
        let page_id = writer.reserve();
        writer.object(
            page_id,
            &format!(
                "<< /Type /Page /Parent {pages_id} 0 R /MediaBox [0 0 {} {}] /Resources {resources} 0 R /Contents {content_id} 0 R >>",
                number_text(job.page.width),
                number_text(job.page.height),
            ),
        );
        page_ids.push(page_id);
    };
    for (index, (cells, ranges)) in lines.iter().zip(&line_rows).enumerate() {
        for (part, range) in ranges.iter().enumerate() {
            page_rows.push(Row {
                number: (part == 0).then_some(index + 1),
                cells: &cells[range.clone()],
            });
            if page_rows.len() == layout.rows_per_page {
                add_page(&page_rows, &mut painter);
                page_rows.clear();
            }
        }
    }
    if !page_rows.is_empty() || lines.is_empty() {
        add_page(&page_rows, &mut painter);
    }
    drop(add_page);
    drop(painter);

    let fonts = faces.write(&mut writer);
    writer.object(resources, &format!("<< /Font << {fonts} >> >>"));
    let kids: Vec<String> = page_ids.iter().map(|id| format!("{id} 0 R")).collect();
    writer.object(
        pages_id,
        &format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids.join(" "),
            page_ids.len()
        ),
    );
    writer.object(
        catalog,
        &format!("<< /Type /Catalog /Pages {pages_id} 0 R >>"),
    );
    writer.object(
        info,
        &format!("<< /Title {} /Producer (Strax) >>", text_string(job.title)),
    );
    Ok(writer.finish(catalog, info))
}

/// A row of a page: the start of a line with its number, or the rest of a
/// wrapped line.
struct Row<'a> {
    number: Option<usize>,
    cells: &'a [Cell],
}

/// Turns rows into the content of pages.
struct Painter<'job, 'font> {
    job: &'job PrintJob<'job>,
    layout: &'job PageLayout,
    faces: &'job mut Faces<'font>,
    styles: HashMap<Option<Highlight>, (Color, usize)>,
}

impl<'job, 'font> Painter<'job, 'font> {
    fn new(
        job: &'job PrintJob<'job>,
        layout: &'job PageLayout,
        faces: &'job mut Faces<'font>,
    ) -> Self {
        Self {
            job,
            layout,
            faces,
            styles: HashMap::new(),
        }
    }

    /// Colour and font of a highlight.
    fn style(&mut self, highlight: Option<Highlight>) -> (Color, usize) {
        let theme = self.job.theme;
        *self
            .styles
            .entry(highlight)
            .or_insert_with(|| match highlight {
                None => (theme.editor.foreground, REGULAR),
                Some(highlight) => {
                    let style = theme.syntax_style(highlight.name());
                    let font = match (style.bold, style.italic) {
                        (false, false) => REGULAR,
                        (true, false) => BOLD,
                        (false, true) => ITALIC,
                        (true, true) => BOLD_ITALIC,
                    };
                    (style.color, font)
                }
            })
    }

    /// The content stream of page `number` of `pages`.
    fn page(&mut self, rows: &[Row<'_>], number: usize, pages: usize) -> String {
        let page = self.job.page;
        let layout = *self.layout;
        let mut text = Text::default();
        let muted = self.job.theme.editor.line_number;
        let header_y = header_baseline(page);
        let header_char = HEADER_SIZE * self.faces.advance();
        let counter = format!("{number} / {pages}");
        let counter_width = counter.chars().count() as f32 * header_char;
        let title_room = ((page.width - 2.0 * MARGIN - counter_width) / header_char) as usize;
        let title = shortened(self.job.title, title_room.saturating_sub(2));
        text.show(
            self.faces,
            REGULAR,
            HEADER_SIZE,
            muted,
            MARGIN,
            header_y,
            &title,
        );
        let counter_x = page.width - MARGIN - counter_width;
        text.show(
            self.faces,
            REGULAR,
            HEADER_SIZE,
            muted,
            counter_x,
            header_y,
            &counter,
        );
        let text_x = MARGIN + (layout.digits + NUMBER_GAP) as f32 * layout.char_width;
        for (index, row) in rows.iter().enumerate() {
            let y = first_baseline(page) - index as f32 * LINE_HEIGHT;
            if let Some(line) = row.number {
                let label = line.to_string();
                let x = MARGIN
                    + (layout.digits - label.len().min(layout.digits)) as f32 * layout.char_width;
                text.show(self.faces, REGULAR, FONT_SIZE, muted, x, y, &label);
            }
            let mut start = 0;
            while start < row.cells.len() {
                let highlight = row.cells[start].1;
                let end = row.cells[start..]
                    .iter()
                    .position(|cell| cell.1 != highlight)
                    .map_or(row.cells.len(), |offset| start + offset);
                let run: String = row.cells[start..end].iter().map(|cell| cell.0).collect();
                let trimmed = run.trim_end();
                if !trimmed.trim_start().is_empty() {
                    let (color, font) = self.style(highlight);
                    let x = text_x + start as f32 * layout.char_width;
                    text.show(self.faces, font, FONT_SIZE, color, x, y, trimmed);
                }
                start = end;
            }
        }
        let rule_y = header_y - RULE_GAP;
        let mut content = text.finish();
        let _ = writeln!(
            content,
            "{} RG 0.5 w {} {} m {} {} l S",
            color_text(muted),
            number_text(MARGIN),
            number_text(rule_y),
            number_text(page.width - MARGIN),
            number_text(rule_y),
        );
        content
    }
}

/// The end of a title that does not fit, with "…" in front.
fn shortened(title: &str, room: usize) -> String {
    let len = title.chars().count();
    if len <= room {
        return title.to_string();
    }
    let kept: String = title.chars().skip(len - room.saturating_sub(1)).collect();
    format!("…{kept}")
}

/// The text operators of one page, switching font and colour only when
/// they change.
#[derive(Default)]
struct Text {
    content: String,
    font: Option<(usize, u32)>,
    color: Option<Color>,
}

impl Text {
    #[allow(clippy::too_many_arguments)] // Position, font and colour of one run, kept flat.
    fn show(
        &mut self,
        faces: &mut Faces<'_>,
        font: usize,
        size: f32,
        color: Color,
        x: f32,
        y: f32,
        text: &str,
    ) {
        if self.content.is_empty() {
            self.content.push_str("BT\n");
        }
        let size_key = size.to_bits();
        if self.font != Some((font, size_key)) {
            let _ = writeln!(self.content, "/F{font} {} Tf", number_text(size));
            self.font = Some((font, size_key));
        }
        if self.color != Some(color) {
            let _ = writeln!(self.content, "{} rg", color_text(color));
            self.color = Some(color);
        }
        let glyphs = faces.glyphs(font, text);
        let _ = writeln!(
            self.content,
            "1 0 0 1 {} {} Tm <{glyphs}> Tj",
            number_text(x),
            number_text(y)
        );
    }

    fn finish(self) -> String {
        if self.content.is_empty() {
            return String::new();
        }
        self.content + "ET\n"
    }
}

const REGULAR: usize = 0;
const BOLD: usize = 1;
const ITALIC: usize = 2;
const BOLD_ITALIC: usize = 3;
const STYLE_NAMES: [&str; 4] = ["regular", "bold", "italic", "bold italic"];

/// The four font files, parsed, and the glyphs used of each.
struct Faces<'a> {
    files: [&'a [u8]; 4],
    faces: [ttf_parser::Face<'a>; 4],
    glyphs: [HashMap<char, u16>; 4],
    /// The glyphs used, with the character each stands for.
    used: [BTreeMap<u16, char>; 4],
}

impl<'a> Faces<'a> {
    fn new(fonts: &PrintFonts<'a>) -> Result<Self, PrintError> {
        let files = [fonts.regular, fonts.bold, fonts.italic, fonts.bold_italic];
        let parse = |index: usize| {
            ttf_parser::Face::parse(files[index], 0)
                .map_err(|_| PrintError::Font(STYLE_NAMES[index].to_string()))
        };
        Ok(Self {
            files,
            faces: [parse(0)?, parse(1)?, parse(2)?, parse(3)?],
            glyphs: Default::default(),
            used: Default::default(),
        })
    }

    /// The width of a glyph of the regular style in em; the editor font
    /// is monospaced.
    fn advance(&self) -> f32 {
        let face = &self.faces[REGULAR];
        let width = face
            .glyph_index('0')
            .and_then(|glyph| face.glyph_hor_advance(glyph))
            .unwrap_or(600);
        f32::from(width) / f32::from(face.units_per_em())
    }

    /// The glyph ids of `text` in `font` as hex; characters the font lacks
    /// become its "missing" glyph.
    fn glyphs(&mut self, font: usize, text: &str) -> String {
        let mut hex = String::with_capacity(text.len() * 4);
        for char in text.chars() {
            let face = &self.faces[font];
            let glyph = *self.glyphs[font]
                .entry(char)
                .or_insert_with(|| face.glyph_index(char).map_or(0, |glyph| glyph.0));
            if glyph != 0 {
                self.used[font].entry(glyph).or_insert(char);
            }
            let _ = write!(hex, "{glyph:04X}");
        }
        hex
    }

    /// Writes the fonts used and returns their entries for the resources.
    fn write(&self, writer: &mut Writer) -> String {
        let mut entries = String::new();
        for font in 0..4 {
            if self.glyphs[font].is_empty() {
                continue;
            }
            let id = self.write_font(writer, font);
            let _ = write!(entries, "/F{font} {id} 0 R ");
        }
        entries
    }

    fn write_font(&self, writer: &mut Writer, font: usize) -> usize {
        let face = &self.faces[font];
        let scale = 1000.0 / f32::from(face.units_per_em());
        let scaled = |value: i16| (f32::from(value) * scale).round() as i32;
        let name = postscript_name(face).unwrap_or_else(|| format!("StraxFont{font}"));
        let file = self.files[font];
        let file_id = writer.reserve();
        writer.stream(file_id, &format!(" /Length1 {}", file.len()), file);
        let bounds = face.global_bounding_box();
        let mut flags = 1 | 32; // FixedPitch, Nonsymbolic
        if face.is_italic() {
            flags |= 64;
        }
        let descriptor = writer.reserve();
        writer.object(
            descriptor,
            &format!(
                "<< /Type /FontDescriptor /FontName /{name} /Flags {flags} /FontBBox [{} {} {} {}] /ItalicAngle {} /Ascent {} /Descent {} /CapHeight {} /StemV 80 /FontFile2 {file_id} 0 R >>",
                scaled(bounds.x_min),
                scaled(bounds.y_min),
                scaled(bounds.x_max),
                scaled(bounds.y_max),
                number_text(face.italic_angle()),
                scaled(face.ascender()),
                scaled(face.descender()),
                scaled(face.capital_height().unwrap_or(face.ascender())),
            ),
        );
        let default_width = (self.advance() * 1000.0).round() as i32;
        let widths: Vec<String> = self.used[font]
            .keys()
            .filter_map(|&glyph| {
                let advance = face.glyph_hor_advance(ttf_parser::GlyphId(glyph))?;
                let width = (f32::from(advance) * scale).round() as i32;
                (width != default_width).then(|| format!("{glyph} [{width}]"))
            })
            .collect();
        let cid_font = writer.reserve();
        writer.object(
            cid_font,
            &format!(
                "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /{name} /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor {descriptor} 0 R /DW {default_width} /W [{}] /CIDToGIDMap /Identity >>",
                widths.join(" ")
            ),
        );
        let to_unicode = writer.reserve();
        writer.stream(to_unicode, "", to_unicode_map(&self.used[font]).as_bytes());
        let id = writer.reserve();
        writer.object(
            id,
            &format!(
                "<< /Type /Font /Subtype /Type0 /BaseFont /{name} /Encoding /Identity-H /DescendantFonts [{cid_font} 0 R] /ToUnicode {to_unicode} 0 R >>"
            ),
        );
        id
    }
}

/// The font's PostScript name, reduced to what a PDF name may hold
/// without escapes.
fn postscript_name(face: &ttf_parser::Face<'_>) -> Option<String> {
    let name = face
        .names()
        .into_iter()
        .filter(|name| name.name_id == ttf_parser::name_id::POST_SCRIPT_NAME)
        .find_map(|name| name.to_string())?;
    let name: String = name
        .chars()
        .filter(|char| char.is_ascii_alphanumeric() || matches!(char, '-' | '_'))
        .collect();
    (!name.is_empty()).then_some(name)
}

/// The `ToUnicode` CMap: which characters the glyphs stand for, so the text
/// can be searched and copied.
fn to_unicode_map(used: &BTreeMap<u16, char>) -> String {
    let mut map = String::from(
        "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n/CMapName /Adobe-Identity-UCS def\n/CMapType 2 def\n1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n",
    );
    let entries: Vec<(&u16, &char)> = used.iter().collect();
    // At most 100 entries per block (PDF reference, 9.10.3).
    for block in entries.chunks(100) {
        let _ = writeln!(map, "{} beginbfchar", block.len());
        for (glyph, char) in block {
            let mut units = [0u16; 2];
            let utf16: String = char
                .encode_utf16(&mut units)
                .iter()
                .map(|unit| format!("{unit:04X}"))
                .collect();
            let _ = writeln!(map, "<{glyph:04X}> <{utf16}>");
        }
        map.push_str("endbfchar\n");
    }
    map.push_str("endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n");
    map
}

/// A text string for the document information: UTF-16 with a byte order
/// mark, as hex, so no character needs an escape.
fn text_string(text: &str) -> String {
    let mut hex = String::from("<FEFF");
    for unit in text.encode_utf16() {
        let _ = write!(hex, "{unit:04X}");
    }
    hex.push('>');
    hex
}

/// A number with at most two decimals, without trailing zeros.
fn number_text(value: f32) -> String {
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}

/// A colour as the three numbers of `rg`.
fn color_text(color: Color) -> String {
    let part = |value: u8| number_text(f32::from(value) / 255.0);
    format!("{} {} {}", part(color.r), part(color.g), part(color.b))
}

/// Writes the objects of a PDF and remembers where each starts.
struct Writer {
    out: Vec<u8>,
    offsets: Vec<Option<usize>>,
}

impl Writer {
    fn new() -> Self {
        let mut out = Vec::new();
        // The binary comment tells programs the file is not plain text.
        out.extend_from_slice(b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n");
        Self {
            out,
            offsets: Vec::new(),
        }
    }

    /// The number of a new object, written later.
    fn reserve(&mut self) -> usize {
        self.offsets.push(None);
        self.offsets.len()
    }

    fn begin(&mut self, id: usize) {
        self.offsets[id - 1] = Some(self.out.len());
        self.out
            .extend_from_slice(format!("{id} 0 obj\n").as_bytes());
    }

    fn object(&mut self, id: usize, body: &str) {
        self.begin(id);
        self.out.extend_from_slice(body.as_bytes());
        self.out.extend_from_slice(b"\nendobj\n");
    }

    /// A stream object; `entries` are added to its dictionary.
    fn stream(&mut self, id: usize, entries: &str, data: &[u8]) {
        self.begin(id);
        self.out.extend_from_slice(
            format!("<< /Length {}{entries} >>\nstream\n", data.len()).as_bytes(),
        );
        self.out.extend_from_slice(data);
        self.out.extend_from_slice(b"\nendstream\nendobj\n");
    }

    /// The cross-reference table and trailer after the objects.
    fn finish(mut self, root: usize, info: usize) -> Vec<u8> {
        let start = self.out.len();
        let mut table = format!("xref\n0 {}\n0000000000 65535 f \n", self.offsets.len() + 1);
        for offset in &self.offsets {
            match offset {
                Some(offset) => {
                    let _ = writeln!(table, "{offset:010} 00000 n ");
                }
                None => table.push_str("0000000000 65535 f \n"),
            }
        }
        let _ = write!(
            table,
            "trailer\n<< /Size {} /Root {root} 0 R /Info {info} 0 R >>\nstartxref\n{start}\n%%EOF\n",
            self.offsets.len() + 1
        );
        self.out.extend_from_slice(table.as_bytes());
        self.out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(start: usize, end: usize, highlight: Highlight) -> HighlightSpan {
        HighlightSpan {
            start,
            end,
            highlight,
        }
    }

    #[test]
    fn tabs_reach_the_next_tab_stop() {
        let found = cells("a\tb", &[], 4);
        let text: String = found.iter().map(|cell| cell.0).collect();
        assert_eq!(text, "a   b");
    }

    #[test]
    fn cells_keep_the_highlight_of_their_character() {
        let found = cells("fn x", &[span(0, 2, Highlight::Keyword)], 4);
        let kinds: Vec<Option<Highlight>> = found.iter().map(|cell| cell.1).collect();
        assert_eq!(
            kinds,
            [
                Some(Highlight::Keyword),
                Some(Highlight::Keyword),
                None,
                None
            ]
        );
    }

    fn plain(text: &str) -> Vec<Cell> {
        cells(text, &[], 4)
    }

    #[test]
    fn an_empty_line_takes_a_row() {
        assert_eq!(rows(&plain(""), 80), vec![(0..0)]);
        assert_eq!(rows(&plain(&"x".repeat(80)), 80), vec![(0..80)]);
    }

    #[test]
    fn a_row_breaks_after_its_last_space() {
        assert_eq!(rows(&plain("abc def ghi"), 9), [0..8, 8..11]);
    }

    #[test]
    fn spaces_at_the_edge_stay_on_their_row() {
        assert_eq!(rows(&plain("abc   def"), 3), [0..6, 6..9]);
    }

    #[test]
    fn a_word_longer_than_a_row_breaks_inside() {
        assert_eq!(rows(&plain("abcdefgh"), 3), [0..3, 3..6, 6..8]);
    }

    #[test]
    fn a_long_title_keeps_its_end() {
        assert_eq!(shortened("/home/someone/file.rs", 9), "…/file.rs");
        assert_eq!(shortened("file.rs", 9), "file.rs");
    }

    #[test]
    fn numbers_have_no_trailing_zeros() {
        assert_eq!(number_text(42.0), "42");
        assert_eq!(number_text(0.5), "0.5");
        assert_eq!(number_text(-0.001), "0");
    }
}
