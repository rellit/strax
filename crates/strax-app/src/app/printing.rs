//! Printing and PDF export (GOAL.md, M31; docs/DESIGN.md, "Drucken"): the
//! active tab as a PDF, set on a thread from a snapshot of its text and
//! syntax tree. Print opens the PDF in the system's viewer, which prints;
//! Export as PDF saves it where the user chooses.

use std::path::{Path, PathBuf};

use iced::{Task, window};
use rfd::AsyncFileDialog;
use ropey::Rope;

use strax_app::locale::{tr, trf};
use strax_app::paths;
use strax_app::print::{A4, PrintJob, pdf};
use strax_app::tabs::TabId;
use strax_app::update::{open_command, spawn};
use strax_core::{CustomHighlighter, HighlightSpan, SyntaxTree, Theme};

use super::folder_view::on_thread;
use super::{App, Message};
use crate::fonts;

/// Where a PDF goes.
#[derive(Debug, Clone)]
pub enum PdfTarget {
    /// A temporary file, opened in the system's PDF viewer.
    Viewer,
    File(PathBuf),
}

/// What became of a PDF.
pub type Printed = Result<(PdfTarget, PathBuf), String>;

impl App {
    /// Menu › Export as PDF: asks where to save the PDF of the active tab.
    pub(super) fn export_pdf_dialog(&mut self, id: window::Id) -> Task<Message> {
        let Some((tab, path)) = self.printable(id) else {
            return Task::none();
        };
        let name = format!(
            "{}.pdf",
            path.as_deref()
                .map_or_else(|| tr("Untitled").into(), paths::label)
        );
        let mut dialog = AsyncFileDialog::new()
            .set_title(tr("Export as PDF"))
            .set_file_name(name)
            .add_filter("PDF", &["pdf"]);
        if let Some(directory) = path.as_deref().and_then(Path::parent) {
            dialog = dialog.set_directory(directory);
        }
        window::run(id, move |handle| dialog.set_parent(handle).save_file()).then(move |chosen| {
            Task::perform(chosen, move |file| Message::PdfPathPicked {
                window: id,
                tab,
                path: file.map(|file| file.path().to_path_buf()),
            })
        })
    }

    /// Makes the PDF of tab `tab` of window `id` on a thread.
    pub(super) fn make_pdf(
        &mut self,
        id: window::Id,
        tab: TabId,
        target: PdfTarget,
    ) -> Task<Message> {
        let Some(shown) = self.tab_mut(id, tab) else {
            return Task::none();
        };
        let path = shown.path.clone();
        let Some(document) = shown.document() else {
            return Task::none();
        };
        let title = path.as_deref().map_or_else(
            || tr("Untitled").to_string(),
            |path| path.display().to_string(),
        );
        let text = document.rope();
        let syntax = document.current_syntax();
        // An own language has no tree; its file gives the colours.
        let custom = document.language().definition();
        let tab_width = document.tab_width();
        shown.notice = Some(tr("Making the PDF …").into());
        let name = path
            .as_deref()
            .map_or_else(|| tr("Untitled").into(), paths::label);
        on_thread("print", move || {
            let lines = lines_of(&text);
            let spans = match (syntax, custom) {
                (Some((tree, rope)), _) => spans_of(&tree, &rope),
                (None, Some(definition)) => {
                    CustomHighlighter::new(definition).highlight_lines(&text, 0..text.len_lines())
                }
                (None, None) => Vec::new(),
            };
            let theme = Theme::builtin("light").ok_or("the light theme is missing")?;
            let job = PrintJob {
                title: &title,
                lines: &lines,
                spans: &spans,
                tab_width,
                theme: &theme,
                page: A4,
            };
            let bytes = pdf(&job, &fonts::print_fonts()).map_err(|error| error.to_string())?;
            let file = match &target {
                PdfTarget::File(file) => file.clone(),
                PdfTarget::Viewer => viewer_file(&name)?,
            };
            std::fs::write(&file, bytes).map_err(|error| format!("{}: {error}", file.display()))?;
            if let PdfTarget::Viewer = target {
                spawn(&mut open_command(file.as_os_str())).map_err(|error| error.to_string())?;
            }
            Ok((target, file))
        })
        .map(move |printed: Printed| Message::Printed {
            window: id,
            tab,
            printed,
        })
    }

    /// The PDF is made: says so in the tab.
    pub(super) fn on_printed(&mut self, id: window::Id, tab: TabId, printed: Printed) {
        let Some(shown) = self.tab_mut(id, tab) else {
            return;
        };
        shown.notice = Some(match printed {
            Ok((PdfTarget::Viewer, _)) => {
                tr("The PDF opens in your PDF viewer; print it from there.").into()
            }
            Ok((PdfTarget::File(_), file)) => trf("Saved as {}", &[&file.display()]),
            Err(error) => trf("No PDF: {}", &[&error]),
        });
    }

    /// The active tab of window `id` if it shows text: its id and file.
    pub(super) fn printable(&self, id: window::Id) -> Option<(TabId, Option<PathBuf>)> {
        let window = self.window(id)?;
        let tab = window.tabs.active_id()?;
        let shown = window.tabs.get(tab)?;
        (shown.document().is_some() && !shown.hex_shown()).then(|| (tab, shown.path.clone()))
    }
}

/// The lines of `text` without their line endings.
fn lines_of(text: &Rope) -> Vec<String> {
    text.lines()
        .map(|line| {
            let mut line = line.to_string();
            while line.ends_with(['\n', '\r']) {
                line.pop();
            }
            line
        })
        .collect()
}

/// The syntax spans of every line.
fn spans_of(tree: &SyntaxTree, text: &Rope) -> Vec<Vec<HighlightSpan>> {
    tree.highlight_lines(text, 0..text.len_lines())
}

/// A file for the viewer in the temporary folder, named after the tab.
fn viewer_file(name: &str) -> Result<PathBuf, String> {
    let folder = std::env::temp_dir().join("strax-print");
    std::fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    Ok(folder.join(format!("{name}.pdf")))
}
