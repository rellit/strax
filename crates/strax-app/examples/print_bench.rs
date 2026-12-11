//! How long printing a file takes: syntax spans for all lines and the PDF
//! (GOAL.md, M31). Writes the PDF so it can be checked with other tools:
//!
//! ```text
//! cargo xtask build-grammars
//! cargo run --release -p strax-app --example print_bench -- FILE OUT.pdf
//! ```
//!
//! The grammars come from `target/grammars` (or the folder
//! `STRAX_GRAMMARS` names); a file without a grammar prints without
//! colours. Results: `docs/measurements/results-linux-print.md`.

use std::path::{Path, PathBuf};
use std::time::Instant;

use ropey::Rope;
use strax_app::print::{A4, PrintFonts, PrintJob, pdf};
use strax_core::{
    Document, Grammars, HighlightSpan, Language, Loaded, Syntax, SyntaxParser, Theme,
};

const FONTS: PrintFonts<'static> = PrintFonts {
    regular: include_bytes!("../fonts/JetBrainsMono-Regular.ttf"),
    bold: include_bytes!("../fonts/JetBrainsMono-Bold.ttf"),
    italic: include_bytes!("../fonts/JetBrainsMono-Italic.ttf"),
    bold_italic: include_bytes!("../fonts/JetBrainsMono-BoldItalic.ttf"),
};

fn main() {
    let mut args = std::env::args_os().skip(1);
    let (Some(file), Some(out)) = (args.next(), args.next()) else {
        eprintln!("usage: print_bench FILE OUT.pdf");
        std::process::exit(2);
    };
    let file = PathBuf::from(file);
    let bytes = std::fs::read(&file).expect("the file can be read");
    let Loaded::Text(document) = Document::from_bytes(&bytes) else {
        eprintln!("print_bench: the file looks binary");
        std::process::exit(1);
    };
    let lines: Vec<String> = (0..document.len_lines())
        .map(|index| document.line(index).text.into_owned())
        .collect();
    let rope = Rope::from_str(&document.contents());

    let started = Instant::now();
    let spans = highlights(&file, &lines, &rope);
    let highlighted = started.elapsed();
    let theme = Theme::builtin("light").expect("the light theme is built in");
    let job = PrintJob {
        title: &file.display().to_string(),
        lines: &lines,
        spans: &spans,
        tab_width: 4,
        theme: &theme,
        page: A4,
    };
    let started = Instant::now();
    let printed = pdf(&job, &FONTS).expect("the fonts can be read");
    let written = started.elapsed();
    std::fs::write(&out, &printed).expect("the PDF can be written");
    println!(
        "{} lines, {} bytes: spans {:.1} ms, PDF {:.1} ms, {} bytes PDF",
        lines.len(),
        bytes.len(),
        highlighted.as_secs_f64() * 1000.0,
        written.as_secs_f64() * 1000.0,
        printed.len()
    );
}

/// The syntax spans of every line, or none without a grammar.
fn highlights(file: &Path, lines: &[String], rope: &Rope) -> Vec<Vec<HighlightSpan>> {
    let folder = std::env::var_os("STRAX_GRAMMARS")
        .map_or_else(|| PathBuf::from("target/grammars"), PathBuf::from);
    let mut parser = SyntaxParser::new(Grammars::new(vec![folder]));
    let first = lines.first().map_or("", String::as_str);
    let language = Language::detect(Some(file), first);
    let Ok(mut syntax) = Syntax::new(&mut parser, language) else {
        return Vec::new();
    };
    if syntax.parse(&mut parser, rope).is_err() {
        return Vec::new();
    }
    syntax.highlight_lines(rope, 0..lines.len())
}
