//! Editor core of Strax.
//!
//! Pure Rust without any GUI, window or graphics dependency. The user interface
//! sends [`Command`]s and asks a [`Document`] only for the visible lines.

mod command;
mod config;
mod document;
mod encoding;
mod grapheme;
mod history;
mod io;
mod language;
mod line_ending;
mod selection;
mod session;
mod settings;

pub use command::{Command, Motion};
pub use config::{Problem, Severity};
pub use document::{Document, Line, Loaded};
pub use encoding::{
    BINARY_SNIFF_LEN, Detection, EncodingInfo, EncodingOrigin, TextEncoding, detect,
};
pub use io::{SaveError, write_file_atomically};
pub use language::{CommentTokens, Context, Language, Scope};
pub use line_ending::{LineEnding, LineEndingStats};
pub use selection::{Selection, Selections};
pub use session::{RECENT_LIMIT, Session, TabState, WindowState};
pub use settings::{
    DefaultEol, EffectiveSettings, Invisibles, LanguageSettings, RemoteMode, RendererChoice,
    SETTINGS_TEMPLATE, Settings, TabPosition,
};

/// Re-exported so callers can name legacy encodings such as Windows-1252.
pub use encoding_rs;
