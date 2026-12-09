//! Paths of open files: one identity per file, so opening a file that is
//! already open switches to its tab instead of opening it twice.

use std::fs;
use std::path::{Component, Path, PathBuf};

/// The identity of a file: its absolute path with `.`, `..` and symbolic
/// links resolved. A file that does not exist yet keeps its name below its
/// resolved folder, so it has the same identity once it is created.
pub fn identity(path: &Path) -> PathBuf {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    if let Ok(resolved) = fs::canonicalize(&absolute) {
        return simplified(resolved);
    }
    let normalized = normalize(&absolute);
    match (normalized.parent(), normalized.file_name()) {
        (Some(parent), Some(name)) => match fs::canonicalize(parent) {
            Ok(parent) => simplified(parent).join(name),
            Err(_) => normalized,
        },
        _ => normalized,
    }
}

/// The name a tab shows: the file name.
pub fn label(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

/// Folders the syntax grammars are loaded from, in this order: the
/// `grammars` folder in the user's configuration folder `config` (to add or
/// replace grammars), then the folders shipped with the program, found from
/// the path of the `executable` with symbolic links resolved: beside it
/// (Windows, portable), in `../share/<name>/grammars` (Linux packages),
/// `../Resources/grammars` (macOS app bundle) and `../grammars` (a
/// development build in `target/<profile>/`; `cargo xtask build-grammars`
/// writes `target/grammars`). Missing folders cost nothing: the registry
/// looks into them only when a document needs a grammar.
pub fn grammar_roots(config: Option<&Path>, executable: Option<&Path>) -> Vec<PathBuf> {
    resource_roots("grammars", config, executable)
}

/// Folders extensions are loaded from (docs/EXTENSIONS.md): `extensions`
/// in the same places as the grammars (see [`grammar_roots`]); `cargo
/// xtask build-extensions` writes `target/extensions`. Read only when a
/// view of an extension is opened.
pub fn extension_roots(config: Option<&Path>, executable: Option<&Path>) -> Vec<PathBuf> {
    resource_roots("extensions", config, executable)
}

/// The folder `kind` in the configuration folder, then in the places the
/// program ships it.
fn resource_roots(kind: &str, config: Option<&Path>, executable: Option<&Path>) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = config.map(|config| config.join(kind)).into_iter().collect();
    // A link such as /usr/local/bin/strax pointing into Strax.app must lead
    // to the bundle, and `current_exe` returns the link itself on macOS.
    // One system call, made when the folders are first needed, after the
    // first frame.
    let executable = executable.map(identity);
    if let Some(executable) = &executable
        && let Some(folder) = executable.parent()
    {
        let name = executable.file_stem().unwrap_or_default();
        roots.push(folder.join(kind));
        roots.push(folder.join("..").join("share").join(name).join(kind));
        roots.push(folder.join("..").join("Resources").join(kind));
        roots.push(folder.join("..").join(kind));
    }
    roots
}

/// Removes `.` and resolves `..` without asking the file system.
fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// Windows resolves to `\\?\C:\…`; the plain form is what people know and
/// what file dialogs return. Elsewhere nothing changes.
fn simplified(path: PathBuf) -> PathBuf {
    if cfg!(windows)
        && let Some(text) = path.to_str()
        && let Some(rest) = text.strip_prefix(r"\\?\")
        && rest.as_bytes().get(1) == Some(&b':')
    {
        return PathBuf::from(rest);
    }
    path
}
