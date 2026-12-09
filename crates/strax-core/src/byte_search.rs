//! Finding bytes in bytes that are read piece by piece, for the search of
//! the hex editor (GOAL.md, M20): a file of any size is searched a chunk at
//! a time, forward or backward, and the search can be stopped between
//! chunks.

use memchr::memmem;

/// Bytes read per step: large enough that reading dominates, small enough
/// that a stop request is noticed quickly.
const CHUNK: usize = 1 << 20;

/// Which way a search goes from where it starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByteDirection {
    /// The first match that starts at or after the start.
    Forward,
    /// The last match that ends at or before the start.
    Backward,
}

/// Finds `needle` in `len` bytes that `read` fills in (`read(offset,
/// buffer)` returns how many bytes it put into `buffer`, 0 at the end).
/// Returns the offset of the match; `None` without one, for an empty
/// needle, and when `stop` returns true before the search is through.
pub fn find_bytes<E>(
    needle: &[u8],
    len: u64,
    start: u64,
    direction: ByteDirection,
    read: impl FnMut(u64, &mut [u8]) -> Result<usize, E>,
    stop: impl Fn() -> bool,
) -> Result<Option<u64>, E> {
    find_in_chunks(needle, len, start, direction, CHUNK, read, stop)
}

fn find_in_chunks<E>(
    needle: &[u8],
    len: u64,
    start: u64,
    direction: ByteDirection,
    chunk: usize,
    mut read: impl FnMut(u64, &mut [u8]) -> Result<usize, E>,
    stop: impl Fn() -> bool,
) -> Result<Option<u64>, E> {
    let needle_len = needle.len() as u64;
    if needle.is_empty() || needle_len > len {
        return Ok(None);
    }
    // Neighbouring windows overlap by one byte less than the needle, so a
    // match across their border is found in one of them.
    let window = chunk.max(1) + needle.len() - 1;
    let mut buffer = vec![0; window];
    match direction {
        ByteDirection::Forward => {
            let finder = memmem::Finder::new(needle);
            let mut at = start;
            while at.saturating_add(needle_len) <= len {
                if stop() {
                    return Ok(None);
                }
                let wanted = window.min(usize::try_from(len - at).unwrap_or(usize::MAX));
                let filled = fill(&mut read, at, &mut buffer[..wanted])?;
                if let Some(index) = finder.find(&buffer[..filled]) {
                    return Ok(Some(at + index as u64));
                }
                if filled < wanted {
                    // The bytes ended early.
                    return Ok(None);
                }
                at += (filled + 1 - needle.len()) as u64;
            }
            Ok(None)
        }
        ByteDirection::Backward => {
            let finder = memmem::FinderRev::new(needle);
            let mut end = start.min(len);
            while end >= needle_len {
                if stop() {
                    return Ok(None);
                }
                let from = end.saturating_sub(window as u64);
                // At most `window` bytes, which is a usize.
                let wanted = (end - from) as usize;
                let filled = fill(&mut read, from, &mut buffer[..wanted])?;
                if let Some(index) = finder.rfind(&buffer[..filled]) {
                    return Ok(Some(from + index as u64));
                }
                if from == 0 {
                    return Ok(None);
                }
                end = from + needle_len - 1;
            }
            Ok(None)
        }
    }
}

/// Reads until `buffer` is full or `read` has no more.
fn fill<E>(
    read: &mut impl FnMut(u64, &mut [u8]) -> Result<usize, E>,
    offset: u64,
    buffer: &mut [u8],
) -> Result<usize, E> {
    let mut filled = 0;
    while filled < buffer.len() {
        let count = read(offset + filled as u64, &mut buffer[filled..])?;
        if count == 0 {
            break;
        }
        filled += count;
    }
    Ok(filled)
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    /// Searches `bytes` in chunks of four bytes, so borders are crossed.
    fn find(bytes: &[u8], needle: &[u8], start: u64, direction: ByteDirection) -> Option<u64> {
        let read = |offset: u64, buffer: &mut [u8]| -> Result<usize, ()> {
            let from = (offset as usize).min(bytes.len());
            let count = buffer.len().min(bytes.len() - from);
            buffer[..count].copy_from_slice(&bytes[from..from + count]);
            Ok(count)
        };
        find_in_chunks(
            needle,
            bytes.len() as u64,
            start,
            direction,
            4,
            read,
            || false,
        )
        .expect("no read error")
    }

    const BYTES: &[u8] = b"abcXYZdefXYZghi";

    #[test]
    fn forward_finds_the_first_match_from_the_start_on() {
        assert_eq!(find(BYTES, b"XYZ", 0, ByteDirection::Forward), Some(3));
        assert_eq!(find(BYTES, b"XYZ", 3, ByteDirection::Forward), Some(3));
        assert_eq!(find(BYTES, b"XYZ", 4, ByteDirection::Forward), Some(9));
        assert_eq!(find(BYTES, b"XYZ", 10, ByteDirection::Forward), None);
    }

    #[test]
    fn backward_finds_the_last_match_that_ends_before_the_start() {
        let end = BYTES.len() as u64;
        assert_eq!(find(BYTES, b"XYZ", end, ByteDirection::Backward), Some(9));
        assert_eq!(find(BYTES, b"XYZ", 12, ByteDirection::Backward), Some(9));
        assert_eq!(find(BYTES, b"XYZ", 11, ByteDirection::Backward), Some(3));
        assert_eq!(find(BYTES, b"XYZ", 5, ByteDirection::Backward), None);
    }

    #[test]
    fn matches_across_chunk_borders_are_found() {
        // With chunks of four bytes, "defX" and "YZgh" fall into different
        // chunks; the windows overlap by the needle's length minus one.
        let needle = b"fXYZg";
        assert_eq!(find(BYTES, needle, 0, ByteDirection::Forward), Some(8));
        let end = BYTES.len() as u64;
        assert_eq!(find(BYTES, needle, end, ByteDirection::Backward), Some(8));
    }

    #[test]
    fn a_match_at_the_very_end_and_the_very_start_is_found() {
        assert_eq!(find(BYTES, b"ghi", 0, ByteDirection::Forward), Some(12));
        assert_eq!(find(BYTES, b"abc", 15, ByteDirection::Backward), Some(0));
        assert_eq!(find(BYTES, BYTES, 0, ByteDirection::Forward), Some(0));
    }

    #[test]
    fn no_match_for_an_empty_or_too_long_needle() {
        assert_eq!(find(BYTES, b"", 0, ByteDirection::Forward), None);
        assert_eq!(find(b"ab", b"abc", 0, ByteDirection::Forward), None);
        assert_eq!(find(b"ab", b"abc", 2, ByteDirection::Backward), None);
    }

    #[test]
    fn a_start_past_the_end_finds_nothing_forward_and_everything_backward() {
        assert_eq!(find(BYTES, b"a", u64::MAX, ByteDirection::Forward), None);
        assert_eq!(
            find(BYTES, b"XYZ", u64::MAX, ByteDirection::Backward),
            Some(9)
        );
    }

    #[test]
    fn a_stopped_search_finds_nothing() {
        let calls = Cell::new(0);
        let read = |_: u64, buffer: &mut [u8]| -> Result<usize, ()> {
            calls.set(calls.get() + 1);
            buffer.fill(b'x');
            Ok(buffer.len())
        };
        let found = find_in_chunks(b"y", 1 << 30, 0, ByteDirection::Forward, 4, read, || {
            calls.get() >= 3
        });
        assert_eq!(found, Ok(None));
        assert_eq!(calls.get(), 3, "stops between chunks");
    }

    #[test]
    fn a_read_error_ends_the_search() {
        let read = |_: u64, _: &mut [u8]| -> Result<usize, &str> { Err("gone") };
        let found = find_bytes(b"x", 10, 0, ByteDirection::Forward, read, || false);
        assert_eq!(found, Err("gone"));
    }

    #[test]
    fn the_whole_chunk_size_is_searched_at_once() {
        let mut bytes = vec![0u8; CHUNK * 2 + 10];
        bytes[CHUNK - 1..CHUNK + 2].copy_from_slice(b"end");
        let read = |offset: u64, buffer: &mut [u8]| -> Result<usize, ()> {
            let from = offset as usize;
            let count = buffer.len().min(bytes.len() - from);
            buffer[..count].copy_from_slice(&bytes[from..from + count]);
            Ok(count)
        };
        let len = bytes.len() as u64;
        let found = find_bytes(b"end", len, 0, ByteDirection::Forward, read, || false);
        assert_eq!(found, Ok(Some(CHUNK as u64 - 1)));
    }
}
