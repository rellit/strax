//! Reading and atomically writing files.

use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use memmap2::Mmap;

use crate::document::{Document, Loaded};
use crate::encoding::{self, EncodeError};
use crate::language::Language;

/// Files from this size on are memory-mapped instead of read into a buffer.
const MMAP_THRESHOLD: u64 = 1024 * 1024;

/// Why saving failed. The file on disk is unchanged in every case.
#[derive(Debug)]
pub enum SaveError {
    /// The document has never been saved; use `save_as`.
    NoPath,
    Io(io::Error),
    /// A character cannot be represented in the document's encoding.
    Unmappable {
        line: usize,
        column: usize,
        ch: char,
        encoding: &'static str,
    },
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoPath => write!(f, "the document has no file name yet"),
            Self::Io(error) => write!(f, "{error}"),
            Self::Unmappable {
                line,
                column,
                ch,
                encoding,
            } => write!(
                f,
                "'{ch}' (U+{:04X}) at line {line}, column {column} cannot be written in {encoding}",
                u32::from(*ch)
            ),
        }
    }
}

impl std::error::Error for SaveError {}

impl From<io::Error> for SaveError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl Document {
    /// Opens a file. Large files are memory-mapped.
    pub fn open(path: &Path) -> io::Result<Loaded> {
        let file = File::open(path)?;
        let len = file.metadata()?.len();
        let loaded = if len >= MMAP_THRESHOLD {
            // SAFETY: Mapping a file is unsafe because another process could
            // change or truncate it while it is mapped. The map lives only for
            // this call: its bytes are decoded and copied into the rope right
            // away, then it is dropped. A concurrent truncation could at worst
            // fault (SIGBUS) during that copy; for files of at least 1 MiB the
            // saved copy is worth this documented risk of memory maps.
            let map = unsafe { Mmap::map(&file)? };
            Document::from_bytes(&map)
        } else {
            let mut bytes = Vec::with_capacity(len as usize);
            (&file).read_to_end(&mut bytes)?;
            Document::from_bytes(&bytes)
        };
        Ok(match loaded {
            Loaded::Text(mut document) => {
                document.path = Some(path.to_path_buf());
                let first_line = document.line(0).text.into_owned();
                document.language = Language::detect(Some(path), &first_line);
                Loaded::Text(document)
            }
            binary => binary,
        })
    }

    /// Saves to the file the document came from.
    pub fn save(&mut self) -> Result<(), SaveError> {
        let path = self.path.clone().ok_or(SaveError::NoPath)?;
        self.write_file(&path)?;
        self.saved_state = self.state;
        Ok(())
    }

    /// Saves to a new path, which becomes the document's path.
    pub fn save_as(&mut self, path: &Path) -> Result<(), SaveError> {
        self.write_file(path)?;
        self.path = Some(path.to_path_buf());
        self.saved_state = self.state;
        Ok(())
    }

    /// The bytes `save` would write.
    pub fn to_bytes(&self) -> Result<Vec<u8>, SaveError> {
        let mut bytes = Vec::with_capacity(self.text.len_bytes());
        encoding::write_encoded(&mut bytes, self.text.chunks(), self.encoding)
            .map_err(|error| self.save_error(error))?;
        Ok(bytes)
    }

    fn write_file(&self, path: &Path) -> Result<(), SaveError> {
        let target = resolve_symlink(path);
        write_atomically(&target, |out| {
            encoding::write_encoded(out, self.text.chunks(), self.encoding)
                .map_err(|error| self.save_error(error))
        })
    }

    fn save_error(&self, error: EncodeError) -> SaveError {
        match error {
            EncodeError::Io(error) => SaveError::Io(error),
            EncodeError::Unmappable { char_index, ch } => {
                let (line, column) = self.char_to_line_col(char_index);
                SaveError::Unmappable {
                    line: line + 1,
                    column: column + 1,
                    ch,
                    encoding: self.encoding.encoding.name(),
                }
            }
        }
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
