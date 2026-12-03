//! Editor core of Strax.
//!
//! Pure Rust without any GUI, window or graphics dependency. The user interface
//! sends [`Command`]s and asks a [`Document`] only for the visible lines.

mod command;
mod document;
mod encoding;
mod grapheme;
mod history;
mod io;
mod language;
mod line_ending;
mod selection;
mod syntax;

pub use command::{Command, Motion};
pub use document::{Document, Line, Loaded};
pub use encoding::{
    BINARY_SNIFF_LEN, Detection, EncodingInfo, EncodingOrigin, TextEncoding, detect,
};
pub use io::SaveError;
pub use language::{CommentTokens, Context, Language, Scope};
pub use line_ending::{LineEnding, LineEndingStats};
pub use selection::{Selection, Selections};
pub use syntax::{Highlight, HighlightSpan, Syntax, SyntaxError, SyntaxTree, TextChange};

/// Re-exported so callers can name legacy encodings such as Windows-1252.
pub use encoding_rs;
