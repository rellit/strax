//! The bytes a view shows: a file on disk, read piece by piece as the
//! extension asks, or bytes in memory (what saving would write).

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::Arc;

/// The bytes of the one file a view shows. Its length is fixed when it is
/// opened: a file that grows later shows what it held then, one that
/// shrinks reads as shorter.
#[derive(Debug)]
pub struct Source {
    bytes: Bytes,
    len: u64,
}

#[derive(Debug)]
enum Bytes {
    File(File),
    Memory(Arc<[u8]>),
}

impl Source {
    /// The file at `path`. Opening reads nothing but its length.
    pub fn open(path: &Path) -> io::Result<Self> {
        let file = File::open(path)?;
        let len = file.metadata()?.len();
        Ok(Self {
            bytes: Bytes::File(file),
            len,
        })
    }

    /// Bytes in memory, such as the bytes saving a document would write.
    pub fn from_bytes(bytes: impl Into<Arc<[u8]>>) -> Self {
        let bytes = bytes.into();
        Self {
            len: bytes.len() as u64,
            bytes: Bytes::Memory(bytes),
        }
    }

    /// The length in bytes.
    pub fn len(&self) -> u64 {
        self.len
    }

    /// Whether there are no bytes.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Fills `buffer` with the bytes from `offset` on; fewer at the end,
    /// none from the end on. Returns how many it read.
    pub(crate) fn read_at(&mut self, offset: u64, buffer: &mut [u8]) -> io::Result<usize> {
        let available = self.len.saturating_sub(offset);
        let wanted = buffer
            .len()
            .min(usize::try_from(available).unwrap_or(usize::MAX));
        let buffer = &mut buffer[..wanted];
        match &mut self.bytes {
            Bytes::Memory(bytes) => {
                // `wanted` is 0 unless `offset` lies inside the bytes.
                let start = usize::try_from(offset)
                    .unwrap_or(usize::MAX)
                    .min(bytes.len());
                buffer.copy_from_slice(&bytes[start..start + wanted]);
                Ok(wanted)
            }
            Bytes::File(file) => {
                if wanted == 0 {
                    return Ok(0);
                }
                file.seek(SeekFrom::Start(offset))?;
                read_fully(file, buffer)
            }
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
}
