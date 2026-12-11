//! Editor core of Strax.
//!
//! Pure Rust without any GUI, window or graphics dependency. The user interface
//! sends [`Command`]s and asks a [`Document`] only for the visible lines.

mod autoclose;
mod bookmarks;
mod brackets;
mod byte_edits;
mod byte_search;
mod checksum;
mod clipboard;
mod command;
mod comment;
mod completion;
mod config;
mod context;
mod cursors;
mod custom_language;
mod date_time;
mod diff;
mod document;
mod encoding;
mod enter;
pub mod extension;
mod folder;
mod folder_search;
mod folding;
mod fuzzy;
mod git;
mod grapheme;
mod hex_text;
mod history;
mod indent;
mod invisibles;
mod io;
mod language;
mod line_changes;
mod line_ending;
mod lines;
mod macros;
mod markup;
mod motion;
mod named_session;
mod number_sequence;
mod parked;
mod recovery;
mod reload;
mod search;
mod selection;
mod session;
mod settings;
mod ssh_path;
mod syntax;
mod text_changes;
mod theme;
mod transaction;
mod transform;
mod word;

pub use byte_edits::{ByteEdits, ByteHistory};
pub use byte_search::{ByteDirection, find_bytes};
pub use checksum::Checksum;
pub use command::{ClipboardText, Command, Motion, Paste};
pub use completion::WordCompletion;
pub use config::{Problem, Severity};
pub use custom_language::{
    CustomHighlighter, CustomId, LANGUAGE_TEMPLATE, LanguageDefinition, LineState,
    custom_language_id, install_custom_languages,
};
pub use date_time::{DateFormat, LocalTime};
pub use diff::{
    BlockEdit, Cancelled, DiffOptions, Direction, Hunk, InlineDiff, LineBoundary, LineDiff,
    Whitespace, diff_inline, diff_lines, take_block,
};
pub use document::{Document, Line, Loaded};
pub use encoding::{
    BINARY_SNIFF_LEN, Detection, EncodingInfo, EncodingOrigin, GUESS_SNIFF_LEN, TextEncoding,
    detect,
};
pub use folder::{FileList, FolderEntry, folder_entries, list_files};
pub use folder_search::{FileMatch, FolderSearchSummary, search_folder};
pub use fuzzy::{FuzzyMatch, fuzzy_match, rank_matches};
pub use git::{BatchAnswer, FileState, GitStatus};
pub use hex_text::{HexError, format_hex, parse_hex, printable_ascii};
pub use indent::Indentation;
pub use invisibles::{InvisibleKind, InvisibleMarker, box_label, describe_char, invisible_markers};
pub use io::{
    SaveError, SaveSnapshot, UnmappableChar, write_file_atomically, write_file_atomically_with,
};
pub use language::{CommentTokens, Context, Language, Scope};
pub use line_changes::{LineChange, LineChangeKind, line_changes, split_lines};
pub use line_ending::{LineEnding, LineEndingStats};
pub use lines::{Case, parse_go_to};
pub use macros::{Macro, MacroRecorder};
pub use named_session::{NamedSession, SessionNameError, session_file_name, session_name};
pub use number_sequence::{NumberBase, NumberPadding, NumberSequence};
pub use recovery::TextSnapshot;
pub use reload::TailDecoder;
pub use search::{Matcher, SearchError, SearchQuery};
pub use selection::{Selection, Selections};
pub use session::{RECENT_LIMIT, Session, TabState, WindowState};
pub use settings::{
    DefaultEol, EffectiveSettings, InterfaceLanguageChoice, Invisibles, KeyEntry, LanguageSettings,
    RemoteMode, RendererChoice, SETTINGS_TEMPLATE, Settings, TabPosition, set_setting,
};
pub use ssh_path::{SshPath, SshPathError, sftp_argument, sftp_failure};
pub use syntax::{
    Definition, DefinitionKind, GrammarError, Grammars, Highlight, HighlightSpan, NativeGrammar,
    Syntax, SyntaxError, SyntaxParser, SyntaxTree, TextChange,
};
pub use text_changes::TextChanges;
pub use theme::{
    Color, ColorKey, ContrastGoal, ContrastIssue, ContrastRule, CursorShape, CursorStyle,
    DiffColors, EditorColors, LoadedTheme, PortedTheme, Shadow, SyntaxStyle, Theme, ThemeEditError,
    ThemeFile, ThemeFonts, ThemeProblem, UiColors, new_theme_file, set_theme_color, set_theme_name,
    theme_file_stem,
};
pub use transform::{Transform, TransformError, TransformFailure, apply_transform};

/// Re-exported so callers can name legacy encodings such as Windows-1252.
pub use encoding_rs;
