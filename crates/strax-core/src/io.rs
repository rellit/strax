//! Reading and atomically writing files.

use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use memmap2::Mmap;
use ropey::Rope;

use crate::document::{Document, Loaded};
use crate::encoding::{self, EncodeError, EncodingInfo, EncodingOrigin, TextEncoding};
use crate::history::{EditKind, Edits, Meta};
use crate::language::Language;
use crate::selection::{Selection, Selections};
use crate::transaction::Change;

/// Files from this size on are memory-mapped instead of read into a buffer.
const MMAP_THRESHOLD: u64 = 1024 * 1024;

/// Why saving failed. The file on disk is unchanged in every case.
#[derive(Debug)]
pub enum SaveError {
    /// The document has never been saved; use `save_as`.
    NoPath,
    Io(io::Error),
    /// A character cannot be represented in the document's encoding.
    Unmappable(UnmappableChar),
    /// The file had bytes that are invalid in its encoding; they became
    /// U+FFFD and saving would lose them. Call
    /// [`Document::allow_lossy_save`] once the user agrees.
    LossyDecode {
        encoding: &'static str,
    },
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoPath => write!(f, "the document has no file name yet"),
            Self::Io(error) => write!(f, "{error}"),
            Self::Unmappable(unmappable) => write!(f, "{unmappable}"),
            Self::LossyDecode { encoding } => write!(
                f,
                "the file has bytes that are invalid in {encoding}; saving replaces them with U+FFFD"
            ),
        }
    }
}

/// The first character an encoding cannot represent; positions count from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnmappableChar {
    pub line: usize,
    pub column: usize,
    pub ch: char,
    pub encoding: &'static str,
}

impl fmt::Display for UnmappableChar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "'{}' (U+{:04X}) at line {}, column {} cannot be written in {}",
            self.ch,
            u32::from(self.ch),
            self.line,
            self.column,
            self.encoding
        )
    }
}

impl std::error::Error for UnmappableChar {}

impl std::error::Error for SaveError {}

impl From<io::Error> for SaveError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl Document {
    /// Opens a file and detects its encoding. Large files are memory-mapped.
    pub fn open(path: &Path) -> io::Result<Loaded> {
        Ok(match read(path, Document::from_bytes)? {
            Loaded::Text(mut document) => {
                document.attach_path(path);
                Loaded::Text(document)
            }
            binary => binary,
        })
    }

    /// Reads a file again in an encoding the user chose ("reopen with"),
    /// without looking for binary content. A byte order mark of that
    /// encoding stays out of the text. The file is not changed.
    pub fn open_with_encoding(path: &Path, encoding: TextEncoding) -> io::Result<Document> {
        let mut document = read(path, |bytes| {
            Document::from_bytes_with_encoding(bytes, encoding)
        })?;
        document.attach_path(path);
        Ok(document)
    }

    /// Decodes bytes in the given encoding (see [`Document::open_with_encoding`]).
    pub fn from_bytes_with_encoding(bytes: &[u8], encoding: TextEncoding) -> Document {
        let info = EncodingInfo {
            encoding,
            bom: encoding.has_bom() && bytes.starts_with(encoding.bom()),
            origin: EncodingOrigin::Chosen,
        };
        let decoded = encoding::decode(bytes, info);
        Document::from_text(Rope::from_str(&decoded.text), info, decoded.had_errors)
    }

    /// Replaces the whole text with `bytes` read in the document's
    /// encoding, as one undo step: bytes edited in the hex editor become
    /// text again. A byte order mark stays only if the bytes still start
    /// with it. Bytes that are invalid in the encoding are refused, since
    /// the text could not hold them: then nothing changes and the result
    /// is `false`.
    pub fn replace_with_bytes(&mut self, bytes: &[u8]) -> bool {
        let info = EncodingInfo {
            bom: self.encoding.bom && bytes.starts_with(self.encoding.encoding.bom()),
            ..self.encoding
        };
        let decoded = encoding::decode(bytes, info);
        if decoded.had_errors {
            return false;
        }
        let text = decoded.text.into_owned();
        let new_len = text.chars().count();
        let changes = vec![Change {
            start: 0,
            end: self.len_chars(),
            text,
        }];
        let meta = Meta {
            encoding: info,
            ..self.meta()
        };
        // The file on disk changed, or the hex editor saved it: the text
        // follows it, also when the user may not change it.
        let read_only = std::mem::replace(&mut self.read_only, false);
        // One change replaces everything; the bookmarks keep their lines.
        let bookmarks = std::mem::take(&mut self.bookmarks);
        self.transact_with_meta(
            EditKind::Other,
            false,
            changes,
            |_, before| {
                let position = before.primary().head.min(new_len);
                Selections::single(Selection::cursor(position))
            },
            meta,
        );
        self.read_only = read_only;
        self.set_bookmarks(bookmarks);
        true
    }

    fn attach_path(&mut self, path: &Path) {
        self.path = Some(path.to_path_buf());
        let first_line = self.line(0).text.into_owned();
        self.language = Language::detect(Some(path), &first_line);
    }

    /// Changes the encoding the document is saved in ("save with"), as an
    /// undo step that marks the document as changed. Refused with the first
    /// character the encoding cannot represent; then nothing changes. The
    /// byte order mark applies to UTF-8 and UTF-16 only.
    pub fn set_encoding(
        &mut self,
        encoding: TextEncoding,
        bom: bool,
    ) -> Result<bool, UnmappableChar> {
        let bom = bom && encoding.has_bom();
        if self.encoding.encoding == encoding && self.encoding.bom == bom {
            return Ok(false);
        }
        if let Some((char_index, ch)) = encoding::first_unmappable(self.text.chunks(), encoding) {
            let (line, column) = self.char_to_line_col(char_index);
            return Err(UnmappableChar {
                line: line + 1,
                column: column + 1,
                ch,
                encoding: encoding.name(),
            });
        }
        let meta_before = self.meta();
        self.encoding = EncodingInfo {
            encoding,
            bom,
            origin: EncodingOrigin::Chosen,
        };
        let selections = self.selections.clone();
        self.record(
            Edits::Ranges(Vec::new()),
            selections,
            EditKind::Other,
            false,
            meta_before,
        );
        self.revision += 1;
        Ok(true)
    }

    /// The user agreed to save a file whose invalid bytes became U+FFFD.
    pub fn allow_lossy_save(&mut self) {
        self.lossy_save_allowed = true;
    }

    /// Saves to the file the document came from.
    pub fn save(&mut self) -> Result<(), SaveError> {
        let path = self.path.clone().ok_or(SaveError::NoPath)?;
        self.check_lossy()?;
        self.write_file(&path)?;
        self.saved(None);
        Ok(())
    }

    /// Saves to a new path, which becomes the document's path.
    pub fn save_as(&mut self, path: &Path) -> Result<(), SaveError> {
        self.check_lossy()?;
        self.write_file(path)?;
        self.saved(Some(path));
        Ok(())
    }

    fn check_lossy(&self) -> Result<(), SaveError> {
        if self.had_decode_errors && !self.lossy_save_allowed {
            return Err(SaveError::LossyDecode {
                encoding: self.encoding.encoding.name(),
            });
        }
        Ok(())
    }

    /// After a save the file holds exactly the text, replacement characters
    /// included.
    fn saved(&mut self, path: Option<&Path>) {
        if let Some(path) = path {
            self.path = Some(path.to_path_buf());
        }
        self.saved_state = self.state;
        self.had_decode_errors = false;
        self.lossy_save_allowed = false;
    }

    /// The bytes `save` would write.
    pub fn to_bytes(&self) -> Result<Vec<u8>, SaveError> {
        self.save_snapshot().to_bytes()
    }

    /// What saving would write, taken now and encoded later, on any
    /// thread (see [`SaveSnapshot`]).
    pub fn save_snapshot(&self) -> SaveSnapshot {
        SaveSnapshot {
            text: self.text.clone(),
            encoding: self.encoding,
        }
    }

    fn write_file(&self, path: &Path) -> Result<(), SaveError> {
        let target = resolve_symlink(path);
        write_atomically(&target, |out| {
            encoding::write_encoded(out, self.text.chunks(), self.encoding)
                .map_err(|error| save_error(error, &self.text, self.encoding))
        })
    }
}

/// The text of a document and its encoding at one moment: what saving
/// would have written then. Taking it copies nothing (it shares the
/// document's text blocks), so a large text can be encoded on another
/// thread while the document is edited on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveSnapshot {
    text: Rope,
    encoding: EncodingInfo,
}

impl SaveSnapshot {
    /// The bytes [`Document::save`] would have written when the snapshot
    /// was taken.
    pub fn to_bytes(&self) -> Result<Vec<u8>, SaveError> {
        let mut bytes = Vec::with_capacity(self.text.len_bytes());
        encoding::write_encoded(&mut bytes, self.text.chunks(), self.encoding)
            .map_err(|error| save_error(error, &self.text, self.encoding))?;
        Ok(bytes)
    }
}

fn save_error(error: EncodeError, text: &Rope, info: EncodingInfo) -> SaveError {
    match error {
        EncodeError::Io(error) => SaveError::Io(error),
        EncodeError::Unmappable { char_index, ch } => {
            let line = text.char_to_line(char_index);
            let column = char_index - text.line_to_char(line);
            SaveError::Unmappable(UnmappableChar {
                line: line + 1,
                column: column + 1,
                ch,
                encoding: info.encoding.name(),
            })
        }
    }
}

/// Reads a file and hands its bytes to `decode`. Large files are
/// memory-mapped.
fn read<T>(path: &Path, decode: impl FnOnce(&[u8]) -> T) -> io::Result<T> {
    let file = File::open(path)?;
    let len = file.metadata()?.len();
    if len >= MMAP_THRESHOLD {
        // SAFETY: Mapping a file is unsafe because another process could
        // change or truncate it while it is mapped. The map lives only for
        // this call: its bytes are decoded and copied into the rope right
        // away, then it is dropped. A concurrent truncation could at worst
        // fault (SIGBUS) during that copy; for files of at least 1 MiB the
        // saved copy is worth this documented risk of memory maps.
        let map = unsafe { Mmap::map(&file)? };
        Ok(decode(&map))
    } else {
        let mut bytes = Vec::with_capacity(len as usize);
        (&file).read_to_end(&mut bytes)?;
        Ok(decode(&bytes))
    }
}

/// Writes `bytes` to `path` so that readers see either the old or the new
/// file, never a partial one (session, recovery copies, settings template).
pub fn write_file_atomically(path: &Path, bytes: &[u8]) -> io::Result<()> {
    write_atomically(path, |out| Ok(out.write_all(bytes)?)).map_err(|error| match error {
        SaveError::Io(error) => error,
        other => io::Error::other(other.to_string()),
    })
}

/// Writes what `write` produces to `path` like [`write_file_atomically`],
/// for output too large to hold in memory, such as edited bytes of a large
/// file. A link is followed, as when a document is saved.
pub fn write_file_atomically_with(
    path: &Path,
    write: impl FnOnce(&mut BufWriter<File>) -> io::Result<()>,
) -> io::Result<()> {
    let target = resolve_symlink(path);
    write_atomically(&target, |out| Ok(write(out)?)).map_err(|error| match error {
        SaveError::Io(error) => error,
        other => io::Error::other(other.to_string()),
    })
}

/// Saving through a symbolic link writes the file it points to and keeps the link.
fn resolve_symlink(path: &Path) -> PathBuf {
    let is_link = fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink());
    if is_link {
        fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
    } else {
        path.to_path_buf()
    }
}

/// Writes into a temporary file next to the target, then renames it over the
/// target. Readers see either the old or the new file, never a partial one.
fn write_atomically(
    target: &Path,
    write: impl FnOnce(&mut BufWriter<File>) -> Result<(), SaveError>,
) -> Result<(), SaveError> {
    let directory = match target.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    let name = target
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no file name"))?;
    let temporary = directory.join(format!(
        ".{}.{}.strax-tmp",
        name.to_string_lossy(),
        std::process::id()
    ));

    let result = (|| {
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        let mut out = BufWriter::with_capacity(256 * 1024, file);
        write(&mut out)?;
        out.flush()?;
        let file = out.into_inner().map_err(io::IntoInnerError::into_error)?;
        if let Ok(metadata) = fs::metadata(target) {
            file.set_permissions(metadata.permissions())?;
        }
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, target)?;
        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    } else {
        sync_directory(directory);
    }
    result
}

/// Makes the rename durable. Best effort: not every platform supports it.
fn sync_directory(directory: &Path) {
    #[cfg(unix)]
    if let Ok(dir) = File::open(directory) {
        let _ = dir.sync_all();
    }
    #[cfg(not(unix))]
    let _ = directory;
}
