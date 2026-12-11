//! Printing (GOAL.md, M31): the PDF that the system's viewer prints.

use strax_app::print::{A4, PageLayout, PrintFonts, PrintJob, pdf};
use strax_core::{Highlight, HighlightSpan, Theme};

const FONTS: PrintFonts<'static> = PrintFonts {
    regular: include_bytes!("../fonts/JetBrainsMono-Regular.ttf"),
    bold: include_bytes!("../fonts/JetBrainsMono-Bold.ttf"),
    italic: include_bytes!("../fonts/JetBrainsMono-Italic.ttf"),
    bold_italic: include_bytes!("../fonts/JetBrainsMono-BoldItalic.ttf"),
};

fn light() -> Theme {
    Theme::builtin("light").expect("the light theme is built in")
}

fn print(lines: &[&str], spans: &[Vec<HighlightSpan>]) -> String {
    let lines: Vec<String> = lines.iter().map(|line| line.to_string()).collect();
    let theme = light();
    let job = PrintJob {
        title: "notes.txt",
        lines: &lines,
        spans,
        tab_width: 4,
        theme: &theme,
        page: A4,
    };
    let bytes = pdf(&job, &FONTS).expect("the bundled fonts can be read");
    // Fonts are binary; everything this test looks at is ASCII.
    String::from_utf8_lossy(&bytes).into_owned()
}

fn page_count(document: &str) -> usize {
    let at = document.find("/Count ").expect("a page tree");
    let rest = &document[at + 7..];
    let end = rest
        .find(|char: char| !char.is_ascii_digit())
        .unwrap_or(rest.len());
    rest[..end].parse().expect("a number")
}

#[test]
fn a_pdf_starts_with_its_version_and_ends_with_eof() {
    let document = print(&["hello"], &[]);
    assert!(document.starts_with("%PDF-1.7\n"));
    assert!(document.ends_with("%%EOF\n"));
}

#[test]
fn every_cross_reference_points_at_its_object() {
    let bytes = {
        let lines = vec!["fn main() {}".to_string(); 150];
        let theme = light();
        let spans = vec![
            vec![HighlightSpan {
                start: 0,
                end: 2,
                highlight: Highlight::Keyword
            }];
            150
        ];
        let job = PrintJob {
            title: "main.rs",
            lines: &lines,
            spans: &spans,
            tab_width: 4,
            theme: &theme,
            page: A4,
        };
        pdf(&job, &FONTS).expect("a PDF")
    };
    let text = String::from_utf8_lossy(&bytes);
    let start: usize = text
        .rsplit("startxref\n")
        .next()
        .and_then(|rest| rest.lines().next())
        .and_then(|number| number.parse().ok())
        .expect("startxref");
    let table = &bytes[start..];
    let table = std::str::from_utf8(&table[..table.len().min(20 * 400)]).unwrap_or_default();
    assert!(table.starts_with("xref\n0 "));
    let entries: Vec<&str> = table
        .lines()
        .skip(3)
        .take_while(|line| !line.starts_with("trailer"))
        .collect();
    assert!(entries.len() > 10);
    for (index, entry) in entries.iter().enumerate() {
        let offset: usize = entry[..10].parse().expect("an offset");
        let expected = format!("{} 0 obj", index + 1);
        assert!(
            bytes[offset..].starts_with(expected.as_bytes()),
            "object {}",
            index + 1
        );
    }
}

#[test]
fn a_page_holds_as_many_rows_as_fit_and_the_rest_goes_on() {
    let layout = PageLayout::new(A4, 1_000, 0.6);
    let per_page = layout.rows_per_page;
    assert!((60..70).contains(&per_page), "{per_page}");
    let lines = vec!["x"; per_page];
    assert_eq!(page_count(&print(&lines, &[])), 1);
    let lines = vec!["x"; per_page + 1];
    assert_eq!(page_count(&print(&lines, &[])), 2);
}

#[test]
fn long_lines_wrap_onto_more_rows() {
    let layout = PageLayout::new(A4, 10, 0.6);
    let long = "y".repeat(layout.columns * 3);
    let mut lines = vec!["x"; layout.rows_per_page - 2];
    lines.push(&long);
    assert_eq!(page_count(&print(&lines, &[])), 2);
}

#[test]
fn an_empty_text_prints_one_page_with_its_header() {
    assert_eq!(page_count(&print(&[], &[])), 1);
}

#[test]
fn line_numbers_leave_room_for_the_longest() {
    assert_eq!(PageLayout::new(A4, 99, 0.6).digits, 3);
    assert_eq!(PageLayout::new(A4, 12_345, 0.6).digits, 5);
    let narrow = PageLayout::new(A4, 12_345, 0.6).columns;
    assert!(narrow < PageLayout::new(A4, 99, 0.6).columns);
}

#[test]
fn plain_text_embeds_only_the_regular_font() {
    let document = print(&["plain"], &[]);
    assert_eq!(document.matches("/FontFile2").count(), 1);
    assert!(document.contains("/BaseFont /JetBrainsMono-Regular"));
}

#[test]
fn syntax_colours_and_styles_reach_the_page() {
    let theme = light();
    let keyword = theme.syntax_style("keyword");
    let spans = vec![vec![HighlightSpan {
        start: 0,
        end: 2,
        highlight: Highlight::Keyword,
    }]];
    let document = print(&["fn main"], &spans);
    let red = format!("{:.2}", f32::from(keyword.color.r) / 255.0);
    let red = red.trim_end_matches('0').trim_end_matches('.');
    assert!(document.contains(&format!("\n{red} ")), "keyword colour");
    let fonts = 1 + usize::from(keyword.bold || keyword.italic);
    assert_eq!(document.matches("/FontFile2").count(), fonts);
}

#[test]
fn the_text_can_be_searched_and_copied() {
    let document = print(&["A"], &[]);
    assert!(document.contains("/ToUnicode"));
    assert!(
        document.contains("> <0041>\n"),
        "glyph of A maps back to U+0041"
    );
}

#[test]
fn the_title_is_in_the_document_information() {
    let document = print(&["x"], &[]);
    // "notes.txt" as UTF-16 with a byte order mark.
    assert!(document.contains("/Title <FEFF006E006F007400650073002E007400780074>"));
}
