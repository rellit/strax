//! Feeding a rope to tree-sitter chunk by chunk, without copying the text.

use ropey::Rope;
use tree_sitter::{Node, TextProvider};

/// The bytes of `rope` from `byte` to the end of the chunk containing it;
/// empty at or past the end. This is the input callback for parsing.
pub(crate) fn chunk_from(rope: &Rope, byte: usize) -> &[u8] {
    if byte >= rope.len_bytes() {
        return &[];
    }
    let (chunk, chunk_start, _, _) = rope.chunk_at_byte(byte);
    chunk
        .as_bytes()
        .get(byte - chunk_start..)
        .unwrap_or_default()
}

/// The bytes of `range` as rope chunks. Works on any byte offsets, also
/// inside a multi-byte char, so a tree that does not match the rope cannot
/// cause a panic.
pub(crate) fn chunks_in(rope: &Rope, range: std::ops::Range<usize>) -> ByteChunks<'_> {
    let end = range.end.min(rope.len_bytes());
    let start = range.start.min(end);
    let (chunks, chunk_start, _, _) = rope.chunks_at_byte(start);
    ByteChunks {
        chunks,
        skip: start - chunk_start,
        remaining: end - start,
    }
}

/// Iterator over the byte slices of a range of a rope.
pub(crate) struct ByteChunks<'a> {
    chunks: ropey::iter::Chunks<'a>,
    skip: usize,
    remaining: usize,
}

impl<'a> Iterator for ByteChunks<'a> {
    type Item = &'a [u8];

    fn next(&mut self) -> Option<&'a [u8]> {
        if self.remaining == 0 {
            return None;
        }
        let chunk = self.chunks.next()?.as_bytes();
        let chunk = chunk.get(self.skip..).unwrap_or_default();
        self.skip = 0;
        let taken = chunk.len().min(self.remaining);
        self.remaining -= taken;
        Some(&chunk[..taken])
    }
}

/// Node text for query predicates such as `#match?` and `#eq?`.
pub(crate) struct RopeText<'a> {
    rope: &'a Rope,
}

impl<'a> RopeText<'a> {
    pub fn new(rope: &'a Rope) -> Self {
        RopeText { rope }
    }
}

impl<'a> TextProvider<&'a [u8]> for RopeText<'a> {
    type I = ByteChunks<'a>;

    fn text(&mut self, node: Node) -> Self::I {
        chunks_in(self.rope, node.byte_range())
    }
}

/// The whole text of a byte range as a `String`, for short node texts such
/// as the language name of a Markdown code fence.
pub(crate) fn text_of(rope: &Rope, range: std::ops::Range<usize>) -> String {
    let bytes: Vec<u8> = chunks_in(rope, range).flatten().copied().collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunks_cover_exactly_the_range() {
        let text = "abc".repeat(2000);
        let rope = Rope::from_str(&text);
        let joined: Vec<u8> = chunks_in(&rope, 10..5000).flatten().copied().collect();
        assert_eq!(joined, text.as_bytes()[10..5000]);
    }

    #[test]
    fn ranges_past_the_end_are_clamped() {
        let rope = Rope::from_str("abc");
        assert_eq!(text_of(&rope, 1..99), "bc");
        assert!(chunk_from(&rope, 3).is_empty());
    }
}
