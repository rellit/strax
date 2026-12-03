//! Editor core of Strax.
//!
//! Pure Rust without any GUI, window or graphics dependency. The user interface
//! sends [`Command`]s and asks a [`Document`] only for the visible lines.

mod command;
mod diff;
mod document;
mod encoding;
mod grapheme;
mod history;
mod io;
mod language;
mod line_ending;
mod selection;

pub use command::{Command, Motion};
pub use diff::{
    BlockEdit, Cancelled, DiffOptions, Direction, Hunk, InlineDiff, LineBoundary, LineDiff,
    Whitespace, diff_inline, diff_lines, take_block,
};
pub use document::{Document, Line, Loaded};
pub use encoding::{
    BINARY_SNIFF_LEN, Detection, EncodingInfo, EncodingOrigin, TextEncoding, detect,
};
pub use io::SaveError;
pub use language::{CommentTokens, Context, Language, Scope};
pub use line_ending::{LineEnding, LineEndingStats};
pub use selection::{Selection, Selections};

/// Re-exported so callers can name legacy encodings such as Windows-1252.
pub use encoding_rs;
