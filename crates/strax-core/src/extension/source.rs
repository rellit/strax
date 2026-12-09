//! The bytes a view shows: a file on disk, read piece by piece as the
//! extension asks, or bytes in memory (what saving would write), and the
//! changes made to them in the view ([`ByteEdits`]).

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::byte_edits::ByteEdits;
use crate::io::write_file_atomically_with;

/// The bytes of the one file a view shows. The length of the base is fixed
/// when it is opened: a file that grows later shows what it held then, one
/// that shrinks reads as shorter.
#[derive(Debug)]
pub struct Source {
    base: Base,
    base_len: u64,
    edits: ByteEdits,
}

#[derive(Debug)]
enum Base {
    File { file: File, path: PathBuf },
    Memory(Arc<[u8]>),
}

impl Source {
    /// The file at `path`. Opening reads nothing but its length.
    pub fn open(path: &Path) -> io::Result<Self> {
        let file = File::open(path)?;
        let len = file.metadata()?.len();
        Ok(Self {
            base: Base::File {
                file,
                path: path.to_path_buf(),
            },
            base_len: len,
            edits: ByteEdits::new(len),
        })
    }

    /// The same bytes with the same edits as a source of its own, read
    /// independently, so another thread can search them. A file is opened
    /// again; one whose length changed since this source opened it is an
    /// error, since the edits would land on other bytes.
    pub fn reopen(&self) -> io::Result<Self> {
        let base = match &self.base {
            Base::Memory(bytes) => Base::Memory(Arc::clone(bytes)),
            Base::File { path, .. } => {
                let file = File::open(path)?;
                if file.metadata()?.len() != self.base_len {
                    return Err(io::Error::other(format!(
                        "{} changed meanwhile",
                        path.display()
                    )));
                }
                Base::File {
                    file,
                    path: path.clone(),
                }
            }
        };
        Ok(Self {
            base,
            base_len: self.base_len,
            edits: self.edits.clone(),
        })
    }

    /// Bytes in memory, such as the bytes saving a document would write.
    pub fn from_bytes(bytes: impl Into<Arc<[u8]>>) -> Self {
        let bytes = bytes.into();
        let len = bytes.len() as u64;
        Self {
            base: Base::Memory(bytes),
            base_len: len,
            edits: ByteEdits::new(len),
        }
    }

    /// The length in bytes, with the edits.
    pub fn len(&self) -> u64 {
        self.edits.len()
    }

    /// Whether there are no bytes.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The length of the bytes before any edit.
    pub fn base_len(&self) -> u64 {
        self.base_len
    }

    /// The bytes in memory, shared, if the source is not a file.
    pub fn memory(&self) -> Option<Arc<[u8]>> {
        match &self.base {
            Base::Memory(bytes) => Some(Arc::clone(bytes)),
            Base::File { .. } => None,
        }
    }

    /// Shows the bytes with `edits`, which were made on a base of
    /// [`Source::base_len`] bytes.
    pub fn set_edits(&mut self, edits: ByteEdits) {
        self.edits = edits;
    }

    /// Fills `buffer` with the bytes from `offset` on, edits included;
    /// fewer at the end, none from the end on. Returns how many it read.
    pub fn read_at(&mut self, offset: u64, buffer: &mut [u8]) -> io::Result<usize> {
        let Self {
            base,
            base_len,
            edits,
        } = self;
        edits.read_at(offset, buffer, |at, target| {
            read_base(base, *base_len, at, target)
        })
    }

    /// Writes the bytes, edits included, to `path`, so that readers see
    /// either the old or the new file. `path` may be the file the bytes
    /// are read from.
    pub fn write_to(&mut self, path: &Path) -> io::Result<()> {
        let Self {
            base,
            base_len,
            edits,
        } = self;
        write_file_atomically_with(path, |out| {
            edits.write_to(out, |at, target| read_base(base, *base_len, at, target))
        })
    }
}

/// Fills `buffer` with bytes of the base from `offset` on, up to `len`.
fn read_base(base: &mut Base, len: u64, offset: u64, buffer: &mut [u8]) -> io::Result<usize> {
    let available = len.saturating_sub(offset);
    let wanted = buffer
        .len()
        .min(usize::try_from(available).unwrap_or(usize::MAX));
    let buffer = &mut buffer[..wanted];
    match base {
        Base::Memory(bytes) => {
            // `wanted` is 0 unless `offset` lies inside the bytes.
            let start = usize::try_from(offset)
                .unwrap_or(usize::MAX)
                .min(bytes.len());
            let count = wanted.min(bytes.len() - start);
            buffer[..count].copy_from_slice(&bytes[start..start + count]);
            Ok(count)
        }
        Base::File { file, .. } => {
            if wanted == 0 {
                return Ok(0);
            }
            file.seek(SeekFrom::Start(offset))?;
            read_fully(file, buffer)
        }
    }
}

/// Reads until `buffer` is full or the file ends.
fn read_fully(file: &mut File, buffer: &mut [u8]) -> io::Result<usize> {
    let mut filled = 0;
    while filled < buffer.len() {
        match file.read(&mut buffer[filled..]) {
            Ok(0) => break,
            Ok(count) => filled += count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(filled)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_stops_at_the_end_of_the_bytes() {
        let mut source = Source::from_bytes(b"abcdef".to_vec());
        let mut buffer = [0; 4];
        assert_eq!(source.read_at(4, &mut buffer).expect("read"), 2);
        assert_eq!(&buffer[..2], b"ef");
        assert_eq!(source.read_at(6, &mut buffer).expect("read"), 0);
        assert_eq!(source.read_at(u64::MAX, &mut buffer).expect("read"), 0);
    }

    #[test]
    fn a_file_is_read_where_asked() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("data.bin");
        std::fs::write(&path, b"0123456789").expect("write");
        let mut source = Source::open(&path).expect("open");
        assert_eq!(source.len(), 10);
        let mut buffer = [0; 3];
        assert_eq!(source.read_at(7, &mut buffer).expect("read"), 3);
        assert_eq!(&buffer, b"789");
        assert_eq!(source.read_at(9, &mut buffer).expect("read"), 1);
        assert_eq!(buffer[0], b'9');
    }

    #[test]
    fn edits_show_when_the_bytes_are_read() {
        let mut source = Source::from_bytes(b"abcdef".to_vec());
        let mut edits = ByteEdits::new(source.base_len());
        edits.insert(2, b"XY");
        source.set_edits(edits);
        assert_eq!(source.len(), 8);
        let mut buffer = [0; 8];
        assert_eq!(source.read_at(0, &mut buffer).expect("read"), 8);
        assert_eq!(&buffer, b"abXYcdef");
    }

    #[test]
    fn edited_bytes_can_be_written_over_the_file_they_come_from() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("data.bin");
        std::fs::write(&path, b"0123456789").expect("write");
        let mut source = Source::open(&path).expect("open");
        let mut edits = ByteEdits::new(source.base_len());
        edits.overwrite(0, &[0xff]);
        edits.delete(5..7);
        source.set_edits(edits);
        source.write_to(&path).expect("written");
        assert_eq!(std::fs::read(&path).expect("read"), b"\xff1234789");
    }

    #[test]
    fn a_reopened_source_reads_the_same_edited_bytes_on_its_own() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("data.bin");
        std::fs::write(&path, b"0123456789").expect("write");
        let mut source = Source::open(&path).expect("open");
        let mut edits = ByteEdits::new(source.base_len());
        edits.overwrite(1, b"AB");
        source.set_edits(edits);
        let mut reopened = source.reopen().expect("reopened");
        let mut first = [0; 4];
        let mut second = [0; 4];
        // Reading one moves nothing in the other.
        reopened.read_at(0, &mut second).expect("read");
        source.read_at(6, &mut first).expect("read");
        assert_eq!(&second, b"0AB3");
        assert_eq!(&first, b"6789");
        let memory = Source::from_bytes(b"xyz".to_vec());
        let shared = memory.reopen().expect("reopened");
        assert!(Arc::ptr_eq(
            &memory.memory().expect("memory"),
            &shared.memory().expect("memory")
        ));
    }

    #[test]
    fn a_file_that_changed_its_length_is_not_reopened() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("data.bin");
        std::fs::write(&path, b"0123").expect("write");
        let source = Source::open(&path).expect("open");
        std::fs::write(&path, b"012345").expect("write");
        assert!(source.reopen().is_err());
    }
}
