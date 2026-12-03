//! Loading a tab's document, meant to run off the user interface thread: the
//! file (or a new document), unsaved text from its recovery copy, the cursor
//! from the session, and the settings that apply to it.

use std::io;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use strax_core::{Command, Document, Indentation, Loaded, Settings, TextEncoding};

/// What to load.
#[derive(Debug, Clone, Default)]
pub struct LoadRequest {
    /// The file; `None` for a new document.
    pub path: Option<PathBuf>,
    /// An encoding chosen by hand ("Reopen with"), by name.
    pub encoding: Option<String>,
    /// The recovery copy with unsaved text, if there is one.
    pub backup: Option<PathBuf>,
    /// Where the cursor goes (line, character column); clamped to the text.
    pub cursor: (usize, usize),
}

/// What loading gave.
#[derive(Debug)]
pub struct LoadResult {
    /// The document, or why it cannot be shown.
    pub document: Result<Document, String>,
    /// Something the user should know although loading worked.
    pub notice: Option<String>,
    /// How long it took (start-up measurement).
    pub took: Duration,
}

/// Loads a document as [`LoadRequest`] describes and applies `settings`.
pub fn load(request: &LoadRequest, settings: &Settings) -> LoadResult {
    let start = Instant::now();
    let mut notice = None;
    let document = open(request, settings).map(|mut document| {
        if let Some(backup) = &request.backup {
            match std::fs::read_to_string(backup) {
                Ok(text) => {
                    document.restore_unsaved_text(&text);
                }
                Err(error) => {
                    notice = Some(format!(
                        "The unsaved changes could not be restored ({error}); this is the file as saved."
                    ));
                }
            }
        }
        apply_settings(&mut document, settings);
        let (line, column) = request.cursor;
        if (line, column) != (0, 0) {
            document.apply(Command::PlaceCursor {
                line,
                column,
                extend: false,
            });
        }
        document
    });
    LoadResult {
        document,
        notice,
        took: start.elapsed(),
    }
}

/// An empty new document with the line ending and indentation from the
/// settings.
pub fn new_document(settings: &Settings) -> Document {
    let mut document = Document::new();
    prepare_new(&mut document, settings);
    apply_settings(&mut document, settings);
    document
}

/// Applies the settings for the document's language: automatic closing and
/// indentation (detected from the text when `detect_indentation` is on and
/// the text has any, else `tab_width` and `insert_spaces`).
pub fn apply_settings(document: &mut Document, settings: &Settings) {
    let effective = settings.for_language(document.language());
    document.set_auto_close(effective.auto_close, effective.auto_close_tags);
    let detected = if settings.detect_indentation {
        document.detect_indentation(effective.tab_width)
    } else {
        None
    };
    let configured = if effective.insert_spaces {
        Indentation::Spaces(effective.tab_width)
    } else {
        Indentation::Tabs(effective.tab_width)
    };
    let indentation = detected.unwrap_or(configured);
    if document.indentation() != indentation {
        document.set_indentation(indentation);
    }
}

fn open(request: &LoadRequest, settings: &Settings) -> Result<Document, String> {
    let Some(path) = &request.path else {
        let mut document = Document::new();
        prepare_new(&mut document, settings);
        return Ok(document);
    };
    let chosen = request
        .encoding
        .as_deref()
        .and_then(TextEncoding::from_name);
    let opened = match chosen {
        Some(encoding) => Document::open_with_encoding(path, encoding).map(Loaded::Text),
        None => Document::open(path),
    };
    match opened {
        Ok(Loaded::Text(document)) => Ok(document),
        Ok(Loaded::Binary { len }) => Err(format!(
            "{} looks like a binary file ({len} bytes) and was not opened.",
            path.display()
        )),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let mut document = Document::new_file(path);
            prepare_new(&mut document, settings);
            Ok(document)
        }
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

/// New documents get the line ending of `default_eol`. On an empty
/// document converting only sets the ending; nothing becomes unsaved.
fn prepare_new(document: &mut Document, settings: &Settings) {
    document.apply(Command::ConvertLineEndings(
        settings.default_eol.line_ending(),
    ));
}
