//! Files changed on disk (GOAL.md, M24): the new bytes of an open file
//! replace only the part of the text that differs, and a followed file
//! (`tail -f`) gets what was appended.

use crate::document::Document;
use crate::encoding::{self, EncodingInfo, TextEncoding};
use crate::history::{EditKind, Meta};
use crate::indent::map_selections;
use crate::transaction::Change;

impl Document {
    /// Takes the bytes the file has now, read in the document's encoding.
    /// Only the part that differs is replaced, as one undo step, so
    /// cursors before and after it keep their place; the document then
    /// counts as saved. Works in a read-only document too. Bytes that are
    /// invalid in the encoding are refused: then nothing changes and the
    /// result is `false`.
    pub fn reload(&mut self, bytes: &[u8]) -> bool {
        let info = EncodingInfo {
            bom: self.encoding.bom && bytes.starts_with(self.encoding.encoding.bom()),
            ..self.encoding
        };
        let decoded = encoding::decode(bytes, info);
        if decoded.had_errors {
            return false;
        }
        let change = self.difference(&decoded.text);
        if let Some(change) = change {
            let meta = Meta {
                encoding: info,
                ..self.meta()
            };
            self.unprotected(|document| {
                document.transact_with_meta(
                    EditKind::Other,
                    false,
                    vec![change],
                    map_selections,
                    meta,
                );
            });
        }
        self.saved_state = self.state;
        true
    }

    /// Appends text that was added to the file on disk, as when following
    /// a log file; the document then counts as saved. Works in a read-only
    /// document too.
    pub fn append_from_disk(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        let end = self.len_chars();
        let change = Change {
            start: end,
            end,
            text: text.to_string(),
        };
        self.unprotected(|document| {
            document.transact(EditKind::Other, false, vec![change], map_selections);
        });
        self.saved_state = self.state;
    }

    /// The smallest change from the current text to `new`: the text
    /// between their common start and their common end. `None` when they
    /// are equal.
    fn difference(&self, new: &str) -> Option<Change> {
        let old_len = self.text.len_chars();
        let mut prefix = 0;
        let mut prefix_bytes = 0;
        for (old, ch) in self.text.chars().zip(new.chars()) {
            if old != ch {
                break;
            }
            prefix += 1;
            prefix_bytes += ch.len_utf8();
        }
        let new_len = new[prefix_bytes..].chars().count() + prefix;
        if prefix == old_len && prefix == new_len {
            return None;
        }
        // The common end may not reach into the common start.
        let room = old_len.min(new_len) - prefix;
        let mut old_chars = self.text.chars_at(old_len);
        let mut suffix = 0;
        let mut suffix_bytes = 0;
        for ch in new.chars().rev().take(room) {
            if old_chars.prev() != Some(ch) {
                break;
            }
            suffix += 1;
            suffix_bytes += ch.len_utf8();
        }
        Some(Change {
            start: prefix,
            end: old_len - suffix,
            text: new[prefix_bytes..new.len() - suffix_bytes].to_string(),
        })
    }

    /// Runs `change` with the protection of a read-only document lifted:
    /// the file changed, and the text follows it.
    fn unprotected(&mut self, change: impl FnOnce(&mut Self)) {
        let read_only = std::mem::replace(&mut self.read_only, false);
        change(self);
        self.read_only = read_only;
    }
}

/// Decodes bytes appended to a followed file. A character whose bytes are
/// split between two reads is held back until the rest arrives.
pub struct TailDecoder {
    decoder: encoding_rs::Decoder,
}

impl TailDecoder {
    /// A decoder for text in `encoding` that follows the start of the file
    /// (any byte order mark is already behind).
    pub fn new(encoding: TextEncoding) -> Self {
        let encoding = match encoding {
            TextEncoding::Utf8 => encoding_rs::UTF_8,
            TextEncoding::Utf16Le => encoding_rs::UTF_16LE,
            TextEncoding::Utf16Be => encoding_rs::UTF_16BE,
            TextEncoding::Legacy(encoding) => encoding,
        };
        Self {
            decoder: encoding.new_decoder_without_bom_handling(),
        }
    }

    /// The text of `bytes` that is complete so far.
    pub fn decode(&mut self, bytes: &[u8]) -> String {
        let capacity = self
            .decoder
            .max_utf8_buffer_length(bytes.len())
            .unwrap_or(bytes.len() * 3 + 16);
        let mut text = String::with_capacity(capacity);
        let _ = self.decoder.decode_to_string(bytes, &mut text, false);
        text
    }
}
