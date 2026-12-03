//! Grapheme cluster boundaries on a rope (emoji, combining marks, CRLF).
//!
//! Adapted from the grapheme example in the ropey documentation.

use ropey::RopeSlice;
use ropey::str_utils::byte_to_char_idx;
use unicode_segmentation::{GraphemeCursor, GraphemeIncomplete};

/// The grapheme boundary before `char_idx` (0 at the start).
pub(crate) fn prev_boundary(slice: &RopeSlice, char_idx: usize) -> usize {
    if char_idx == 0 {
        return 0;
    }
    let byte_idx = slice.char_to_byte(char_idx);
    let (mut chunk, mut chunk_byte_idx, mut chunk_char_idx, _) = slice.chunk_at_byte(byte_idx);
    let mut cursor = GraphemeCursor::new(byte_idx, slice.len_bytes(), true);
    loop {
        match cursor.prev_boundary(chunk, chunk_byte_idx) {
            Ok(None) => return 0,
            Ok(Some(n)) => return chunk_char_idx + byte_to_char_idx(chunk, n - chunk_byte_idx),
            Err(GraphemeIncomplete::PrevChunk) => {
                (chunk, chunk_byte_idx, chunk_char_idx, _) =
                    slice.chunk_at_byte(chunk_byte_idx - 1);
            }
            Err(GraphemeIncomplete::PreContext(n)) => {
                let context = slice.chunk_at_byte(n - 1).0;
                cursor.provide_context(context, n - context.len());
            }
            Err(_) => unreachable!("unexpected grapheme cursor state"),
        }
    }
}

/// The grapheme boundary after `char_idx` (the length at the end).
pub(crate) fn next_boundary(slice: &RopeSlice, char_idx: usize) -> usize {
    if char_idx >= slice.len_chars() {
        return slice.len_chars();
    }
    let byte_idx = slice.char_to_byte(char_idx);
    let (mut chunk, mut chunk_byte_idx, mut chunk_char_idx, _) = slice.chunk_at_byte(byte_idx);
    let mut cursor = GraphemeCursor::new(byte_idx, slice.len_bytes(), true);
    loop {
        match cursor.next_boundary(chunk, chunk_byte_idx) {
            Ok(None) => return slice.len_chars(),
            Ok(Some(n)) => return chunk_char_idx + byte_to_char_idx(chunk, n - chunk_byte_idx),
            Err(GraphemeIncomplete::NextChunk) => {
                chunk_byte_idx += chunk.len();
                (chunk, _, chunk_char_idx, _) = slice.chunk_at_byte(chunk_byte_idx);
            }
            Err(GraphemeIncomplete::PreContext(n)) => {
                let context = slice.chunk_at_byte(n - 1).0;
                cursor.provide_context(context, n - context.len());
            }
            Err(_) => unreachable!("unexpected grapheme cursor state"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ropey::Rope;

    #[test]
    fn boundaries_across_chunks() {
        // Long enough to span several rope chunks.
        let text = "👩‍💻".repeat(2000) + "x\r\ny";
        let rope = Rope::from_str(&text);
        let slice = rope.slice(..);
        let mut position = 0;
        let mut steps = 0;
        while position < slice.len_chars() {
            position = next_boundary(&slice, position);
            steps += 1;
        }
        assert_eq!(steps, 2000 + 3);
        let end = slice.len_chars();
        assert_eq!(prev_boundary(&slice, end), end - 1);
        assert_eq!(
            prev_boundary(&slice, end - 1),
            end - 3,
            "CRLF is one cluster"
        );
    }
}
