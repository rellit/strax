//! Loading a tab's document, meant to run off the user interface thread: the
//! file (or a new document), unsaved text from its recovery copy, the cursor
//! from the session, and the settings that apply to it.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use strax_core::{Command, Document, Indentation, Loaded, Settings, SshPath, TextEncoding};

use crate::locale::{tr, trf};
use crate::sftp::{RemoteFolders, Sftp};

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
    /// `path` is the copy of a file on a server, fetched first.
    pub remote: Option<RemoteRequest>,
    /// The tab was read-only. A file the user may not write opens
    /// read-only anyway.
    pub read_only: bool,
}

/// A file on a server whose copy is loaded (GOAL.md, M22).
#[derive(Debug, Clone)]
pub struct RemoteRequest {
    pub folders: RemoteFolders,
    pub file: SshPath,
    /// Not before the first frame: the result says to load it later, so a
    /// slow server does not hold up the start.
    pub later: bool,
}

/// What loading gave.
#[derive(Debug)]
pub struct LoadResult {
    /// The document, or why it cannot be shown.
    pub document: Result<Document, NotLoaded>,
    /// Something the user should know although loading worked.
    pub notice: Option<String>,
    /// How long it took (start-up measurement).
    pub took: Duration,
    /// Nothing was loaded: a file on a server waits until the window is
    /// there ([`RemoteRequest::later`]).
    pub later: bool,
}

/// Why a file was not loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotLoaded {
    /// What the user reads.
    pub reason: String,
    /// The file looks binary; its bytes can be shown as hex.
    pub binary: bool,
}

impl NotLoaded {
    /// A file that could not be loaded for `reason`.
    pub fn failed(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
            binary: false,
        }
    }
}

impl fmt::Display for NotLoaded {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.reason)
    }
}

/// Loads a document as [`LoadRequest`] describes and applies `settings`.
pub fn load(request: &LoadRequest, settings: &Settings) -> LoadResult {
    let start = Instant::now();
    let mut notice = None;
    if let Some(remote) = &request.remote {
        if remote.later {
            return LoadResult {
                document: Err(NotLoaded::failed(tr("Waiting for the window."))),
                notice: None,
                took: start.elapsed(),
                later: true,
            };
        }
        match fetch(remote) {
            Ok(fetched) => notice = fetched,
            Err(reason) => {
                return LoadResult {
                    document: Err(NotLoaded::failed(reason)),
                    notice: None,
                    took: start.elapsed(),
                    later: false,
                };
            }
        }
    }
    let document = open(request, settings).map(|mut document| {
        if let Some(backup) = &request.backup {
            match std::fs::read_to_string(backup) {
                Ok(text) => {
                    document.restore_unsaved_text(&text);
                }
                Err(error) => {
                    notice = Some(trf(
                        "The unsaved changes could not be restored ({}); this is the file as saved.",
                        &[&error],
                    ));
                }
            }
        }
        apply_settings(&mut document, settings);
        let write_protected = request.path.as_deref().is_some_and(is_write_protected);
        if request.read_only || write_protected {
            document.set_read_only(true);
        }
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
        later: false,
    }
}

/// Fetches a file on a server into its copy. `Ok` with a notice when the
/// copy there is shown instead: one saved but not sent yet (it must not be
/// fetched over), or the last one when the server cannot be reached.
fn fetch(remote: &RemoteRequest) -> Result<Option<String>, String> {
    let RemoteRequest { folders, file, .. } = remote;
    let copy = folders.copy_of(file);
    if folders.is_unsent(file) {
        return Ok(Some(trf(
            "This copy was saved but has not reached {} yet. Save again to send it.",
            &[&file.host()],
        )));
    }
    let fetched = Sftp::find().and_then(|sftp| sftp.fetch(file, &copy));
    match fetched {
        Ok(()) => Ok(None),
        Err(reason) if copy.exists() => Ok(Some(trf(
            "Not fetched from {}: {} This is the copy from the last time.",
            &[&file.host(), &reason],
        ))),
        Err(reason) => Err(trf("Not fetched from {}: {}", &[&file.host(), &reason])),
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

fn open(request: &LoadRequest, settings: &Settings) -> Result<Document, NotLoaded> {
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
        Ok(Loaded::Binary { len }) => Err(NotLoaded {
            reason: format!(
                "{} looks like a binary file ({len} bytes) and was not opened as text.",
                path.display()
            ),
            binary: true,
        }),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let mut document = Document::new_file(path);
            prepare_new(&mut document, settings);
            Ok(document)
        }
        Err(error) => Err(NotLoaded::failed(format!("{}: {error}", path.display()))),
    }
}

/// Whether the file exists and the user may not write it: no write
/// permission on Unix, the read-only attribute on Windows.
pub fn is_write_protected(path: &Path) -> bool {
    let Ok(metadata) = std::fs::metadata(path) else {
        return false;
    };
    if metadata.permissions().readonly() {
        return true;
    }
    may_not_write(path)
}

/// Unix: the permission bits of the owner, group and others, and who the
/// user is, decide; `access` asks the system that decides.
#[cfg(unix)]
fn may_not_write(path: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Ok(name) = std::ffi::CString::new(path.as_os_str().as_bytes()) else {
        return false;
    };
    // SAFETY: `name` is a valid NUL-terminated string that lives for the
    // call; `access` only reads it.
    let result = unsafe { libc::access(name.as_ptr(), libc::W_OK) };
    result != 0
}

/// Windows: only the read-only attribute counts; rights in access control
/// lists show when saving.
#[cfg(not(unix))]
fn may_not_write(_path: &Path) -> bool {
    false
}

/// New documents get the line ending of `default_eol`. On an empty
/// document converting only sets the ending; nothing becomes unsaved.
fn prepare_new(document: &mut Document, settings: &Settings) {
    document.apply(Command::ConvertLineEndings(
        settings.default_eol.line_ending(),
    ));
}
