//! Extensions, API version 1 (docs/EXTENSIONS.md): WebAssembly modules
//! that offer another view of a file, such as hexadecimal.
//!
//! An extension is a folder with `extension.toml` (what it is and which
//! views it offers) and `extension.wasm`. Nothing here runs on its own:
//! [`find_extensions`] reads the manifests when someone opens a view, a
//! [`Runtime`] compiles a module when its view is first opened, and a
//! [`View`] answers calls on the thread that owns it.
//!
//! The limits are enforced, not asked for: the only function a module gets
//! is `strax.read`, which reads the one file its view shows; every call has
//! a computing budget and the module a memory limit; a module that breaks
//! one, crashes or answers outside the format gets an [`ExtensionError`],
//! never the editor.

mod answer;
mod host;
mod manifest;
mod source;

use std::fmt;
use std::path::PathBuf;

pub use answer::{MAX_LINE_CHARS, Part, Place, Role, ViewLine};
pub use host::{Limits, MAX_LINES_PER_CALL, Module, Runtime, View};
pub use manifest::{
    Extension, Found, MAX_BYTES_PER_LINE, MODULE_FILE, Manifest, ViewInfo, find_extensions,
};
pub use source::Source;

/// The version of the extension API this Strax offers.
pub const API_VERSION: i64 = 1;

/// Why an extension could not be loaded, or stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtensionError {
    /// `extension.toml` is missing, unreadable or wrong.
    Manifest {
        path: PathBuf,
        /// The line of the problem, counted from 1, if there is one.
        line: Option<usize>,
        message: String,
    },
    /// `extension.wasm` could not be read.
    ModuleFile { path: PathBuf, message: String },
    /// The module is no valid WebAssembly, or lacks what the API asks for.
    Module { message: String },
    /// The module asks for a function Strax does not give extensions.
    Import { name: String },
    /// The WebAssembly runtime could not be set up.
    Runtime { message: String },
    /// A call used up its computing budget.
    OutOfFuel { fuel: u64 },
    /// The extension wanted more memory than it may have.
    OutOfMemory { limit: usize },
    /// The extension crashed: a trap, such as `unreachable` or a panic.
    Crashed { message: String },
    /// A call answered outside the format of the API.
    BrokenAnswer { reason: String },
    /// Strax could not read the file for the extension.
    Source { message: String },
}

impl fmt::Display for ExtensionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Manifest {
                path,
                line: Some(line),
                message,
            } => write!(f, "{}, line {line}: {message}", path.display()),
            Self::Manifest {
                path,
                line: None,
                message,
            } => write!(f, "{}: {message}", path.display()),
            Self::ModuleFile { path, message } => write!(f, "{}: {message}", path.display()),
            Self::Module { message } => write!(f, "the module cannot be used: {message}"),
            Self::Import { name } => write!(
                f,
                "the module asks for '{name}', which Strax does not give extensions"
            ),
            Self::Runtime { message } => {
                write!(f, "the WebAssembly runtime could not start: {message}")
            }
            Self::OutOfFuel { fuel } => write!(
                f,
                "a call used up its computing budget ({fuel} units) and was stopped"
            ),
            Self::OutOfMemory { limit } => write!(
                f,
                "it wanted more than its {} MiB of memory",
                limit / (1024 * 1024)
            ),
            Self::Crashed { message } => write!(f, "it crashed: {message}"),
            Self::BrokenAnswer { reason } => write!(f, "it answered with {reason}"),
            Self::Source { message } => write!(f, "the file could not be read: {message}"),
        }
    }
}

impl std::error::Error for ExtensionError {}
