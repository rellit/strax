//! `extension.toml` and finding extension folders.
//!
//! ```toml
//! id = "hex"
//! name = "Hex"
//! version = "1.0.0"
//! api = 1
//!
//! [[view]]
//! id = "hex"
//! name = "Hex"
//! ```

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::{API_VERSION, ExtensionError};
use crate::config::{Reader, Table};

/// The file that makes a folder an extension folder.
pub const MANIFEST_FILE: &str = "extension.toml";
/// The module in an extension folder.
pub const MODULE_FILE: &str = "extension.wasm";
/// The most views one extension may offer.
const MAX_VIEWS: usize = 16;
/// The longest id of an extension or a view.
const MAX_ID_LEN: usize = 64;
/// The most bytes a line of an editable view may show.
pub const MAX_BYTES_PER_LINE: u16 = 1024;

/// What `extension.toml` says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    /// Lowercase letters, digits and hyphens; unique among extensions.
    pub id: String,
    /// The name people see.
    pub name: String,
    pub version: String,
    /// The views the extension offers, in the order of the manifest; a
    /// view is called with its position in this list.
    pub views: Vec<ViewInfo>,
}

/// A view an extension offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewInfo {
    /// Lowercase letters, digits and hyphens, such as `hex`.
    pub id: String,
    /// The name people see.
    pub name: String,
    /// For a view of bytes that can be edited: how many bytes each line
    /// shows; line `n` shows the bytes from `n` × this on. `None` for a
    /// view that only shows.
    pub bytes_per_line: Option<u16>,
}

/// An extension found on disk, with its manifest read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Extension {
    pub manifest: Manifest,
    /// The extension folder.
    pub dir: PathBuf,
}

/// The extensions found in a list of folders.
#[derive(Debug, Default)]
pub struct Found {
    pub extensions: Vec<Extension>,
    /// Folders that looked like extensions but could not be read.
    pub problems: Vec<ExtensionError>,
}

impl Found {
    /// The first extension offering a view with `id`, and the view's
    /// position in its manifest.
    pub fn view(&self, id: &str) -> Option<(&Extension, usize)> {
        self.extensions.iter().find_map(|extension| {
            let index = extension
                .manifest
                .views
                .iter()
                .position(|view| view.id == id)?;
            Some((extension, index))
        })
    }
}

/// Reads the extension folders in `roots`, in this order: an extension
/// whose id an earlier folder already had is skipped, so the configuration
/// folder can replace an extension that comes with Strax. Missing roots
/// are skipped; folders without `extension.toml` are not extensions.
pub fn find_extensions(roots: &[PathBuf]) -> Found {
    let mut found = Found::default();
    for root in roots {
        let Ok(entries) = fs::read_dir(root) else {
            continue;
        };
        let mut dirs: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.join(MANIFEST_FILE).is_file())
            .collect();
        dirs.sort();
        for dir in dirs {
            match Extension::read(&dir) {
                Ok(extension) => {
                    let id = &extension.manifest.id;
                    if !found
                        .extensions
                        .iter()
                        .any(|known| &known.manifest.id == id)
                    {
                        found.extensions.push(extension);
                    }
                }
                Err(problem) => found.problems.push(problem),
            }
        }
    }
    found
}

impl Extension {
    /// Reads the manifest of the extension folder `dir`.
    pub fn read(dir: &Path) -> Result<Self, ExtensionError> {
        let path = dir.join(MANIFEST_FILE);
        let text = fs::read_to_string(&path).map_err(|error| ExtensionError::Manifest {
            path: path.clone(),
            line: None,
            message: io_message(&error),
        })?;
        Ok(Self {
            manifest: Manifest::parse(&text, &path)?,
            dir: dir.to_path_buf(),
        })
    }

    /// The path of the module.
    pub fn module_path(&self) -> PathBuf {
        self.dir.join(MODULE_FILE)
    }
}

impl Manifest {
    /// Reads the text of an `extension.toml`; `path` is for messages.
    /// Every problem comes with its line.
    pub fn parse(text: &str, path: &Path) -> Result<Self, ExtensionError> {
        let failed = |line, message| ExtensionError::Manifest {
            path: path.to_path_buf(),
            line,
            message,
        };
        let (mut reader, document) =
            Reader::parse(text).map_err(|problem| failed(Some(problem.line), problem.message))?;
        let mut table = reader.table(&document);
        let id = required_id(&mut table, "id");
        let name = required(&mut table, "name");
        let version = required(&mut table, "version");
        check_api(&mut table);
        let mut views = Vec::new();
        let mut entries = 0;
        table.for_each_table("view", |view| {
            entries += 1;
            let id = required_id(view, "id");
            let name = required(view, "name");
            let bytes_per_line = view
                .integer("bytes_per_line", 1..=i64::from(MAX_BYTES_PER_LINE))
                .and_then(|value| u16::try_from(value).ok());
            if let (Some(id), Some(name)) = (id, name) {
                views.push(ViewInfo {
                    id,
                    name,
                    bytes_per_line,
                });
            }
        });
        if entries == 0 || entries > MAX_VIEWS {
            table.warn(format!(
                "an extension offers between 1 and {MAX_VIEWS} views ([[view]])"
            ));
        }
        if let Some(problem) = reader.problems.first() {
            return Err(failed(Some(problem.line), problem.message.clone()));
        }
        match (id, name, version) {
            (Some(id), Some(name), Some(version)) => Ok(Self {
                id,
                name,
                version,
                views,
            }),
            // Each missing value left a problem above.
            _ => Err(failed(None, "the manifest is incomplete".into())),
        }
    }
}

/// A string that is present and not blank.
fn required(table: &mut Table<'_, '_>, key: &str) -> Option<String> {
    match table.string(key) {
        Some(value) if !value.trim().is_empty() => Some(value),
        Some(_) => {
            let name = table.name_of(key);
            table.warn_value(key, format!("'{name}' must not be empty"));
            None
        }
        None => {
            missing(table, key);
            None
        }
    }
}

/// An id: lowercase ASCII letters, digits and hyphens, starting with a
/// letter or digit.
fn required_id(table: &mut Table<'_, '_>, key: &str) -> Option<String> {
    let value = required(table, key)?;
    let valid = value.len() <= MAX_ID_LEN
        && !value.starts_with('-')
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
    if valid {
        return Some(value);
    }
    let name = table.name_of(key);
    table.warn_value(
        key,
        format!("'{name}' may only have lowercase letters, digits and hyphens, found \"{value}\""),
    );
    None
}

fn check_api(table: &mut Table<'_, '_>) {
    match table.integer("api", i64::MIN..=i64::MAX) {
        Some(API_VERSION) => {}
        Some(other) => table.warn_value(
            "api",
            format!("the extension needs extension API {other}; this Strax offers {API_VERSION}"),
        ),
        None => missing(table, "api"),
    }
}

/// Warns about `key` if it is missing; a value of the wrong type already
/// has its warning.
fn missing(table: &mut Table<'_, '_>, key: &str) {
    if !table.has(key) {
        let name = table.name_of(key);
        table.warn(format!("'{name}' is missing"));
    }
}

fn io_message(error: &io::Error) -> String {
    if error.kind() == io::ErrorKind::NotFound {
        "not found".into()
    } else {
        error.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEX: &str = r#"
id = "hex"
name = "Hex"
version = "1.0.0"
api = 1

[[view]]
id = "hex"
name = "Hex"
"#;

    fn parse(text: &str) -> Result<Manifest, ExtensionError> {
        Manifest::parse(text, Path::new("hex/extension.toml"))
    }

    fn problem(text: &str) -> (Option<usize>, String) {
        match parse(text) {
            Err(ExtensionError::Manifest { line, message, .. }) => (line, message),
            other => panic!("expected a manifest problem, got {other:?}"),
        }
    }

    #[test]
    fn a_manifest_names_the_extension_and_its_views() {
        let manifest = parse(HEX).expect("valid manifest");
        assert_eq!(manifest.id, "hex");
        assert_eq!(manifest.name, "Hex");
        assert_eq!(manifest.version, "1.0.0");
        assert_eq!(
            manifest.views,
            vec![ViewInfo {
                id: "hex".into(),
                name: "Hex".into(),
                bytes_per_line: None,
            }]
        );
    }

    #[test]
    fn an_editable_view_names_its_bytes_per_line() {
        let manifest = parse(&format!("{HEX}bytes_per_line = 16\n")).expect("valid manifest");
        assert_eq!(manifest.views[0].bytes_per_line, Some(16));
    }

    #[test]
    fn bytes_per_line_out_of_range_are_refused_at_their_line() {
        let (line, message) = problem(&format!("{HEX}bytes_per_line = 0\n"));
        assert_eq!(line, Some(10));
        assert!(message.contains("bytes_per_line"), "{message}");
    }

    #[test]
    fn another_api_version_is_refused_at_its_line() {
        let (line, message) = problem(&HEX.replace("api = 1", "api = 2"));
        assert_eq!(line, Some(5));
        assert!(message.contains("needs extension API 2"), "{message}");
    }

    #[test]
    fn a_missing_value_is_named() {
        let (_, message) = problem(&HEX.replace("version = \"1.0.0\"\n", ""));
        assert_eq!(message, "'version' is missing");
    }

    #[test]
    fn a_wrong_type_is_reported_at_its_line() {
        let (line, message) = problem(&HEX.replace("name = \"Hex\"\nversion", "name = 3\nversion"));
        assert_eq!(line, Some(3));
        assert!(message.contains("'name' must be"), "{message}");
    }

    #[test]
    fn ids_are_lowercase_letters_digits_and_hyphens() {
        let (line, message) = problem(&HEX.replacen("id = \"hex\"", "id = \"Hex View\"", 1));
        assert_eq!(line, Some(2));
        assert!(message.contains("\"Hex View\""), "{message}");
    }

    #[test]
    fn an_extension_without_views_is_refused() {
        let text = HEX.split("[[view]]").next().expect("head");
        let (_, message) = problem(text);
        assert!(message.contains("between 1 and 16 views"), "{message}");
    }

    #[test]
    fn a_view_without_a_name_is_reported_with_its_table() {
        let text = HEX.replace(
            "[[view]]\nid = \"hex\"\nname = \"Hex\"",
            "[[view]]\nid = \"hex\"",
        );
        let (line, message) = problem(&text);
        assert_eq!(line, Some(7), "the line of [[view]]");
        assert_eq!(message, "'view.name' is missing");
    }

    #[test]
    fn a_syntax_error_has_its_line() {
        let (line, _) = problem("id = \"hex\"\nname = \n");
        assert_eq!(line, Some(2));
    }

    fn write_extension(root: &Path, folder: &str, id: &str, view: &str) {
        let dir = root.join(folder);
        fs::create_dir_all(&dir).expect("folder");
        let text = HEX
            .replacen("id = \"hex\"", &format!("id = \"{id}\""), 1)
            .replace(
                "[[view]]\nid = \"hex\"",
                &format!("[[view]]\nid = \"{view}\""),
            );
        fs::write(dir.join(MANIFEST_FILE), text).expect("manifest");
    }

    #[test]
    fn the_first_folder_wins_for_an_id() {
        let config = tempfile::tempdir().expect("temp dir");
        let shipped = tempfile::tempdir().expect("temp dir");
        write_extension(config.path(), "my-hex", "hex", "bytes");
        write_extension(shipped.path(), "hex", "hex", "hex");
        write_extension(shipped.path(), "other", "other", "other");
        let missing = shipped.path().join("missing");
        let found = find_extensions(&[
            missing,
            config.path().to_path_buf(),
            shipped.path().to_path_buf(),
        ]);
        let ids: Vec<&str> = found
            .extensions
            .iter()
            .map(|extension| extension.manifest.id.as_str())
            .collect();
        assert_eq!(ids, ["hex", "other"]);
        assert_eq!(found.extensions[0].dir, config.path().join("my-hex"));
        assert!(found.view("hex").is_none(), "the replaced extension's view");
        assert_eq!(found.view("bytes").map(|(_, index)| index), Some(0));
        assert!(found.problems.is_empty());
    }

    #[test]
    fn a_broken_manifest_is_a_problem_not_an_extension() {
        let root = tempfile::tempdir().expect("temp dir");
        write_extension(root.path(), "hex", "hex", "hex");
        let broken = root.path().join("broken");
        fs::create_dir_all(&broken).expect("folder");
        fs::write(broken.join(MANIFEST_FILE), "id = ").expect("manifest");
        fs::create_dir_all(root.path().join("not-an-extension")).expect("folder");
        let found = find_extensions(&[root.path().to_path_buf()]);
        assert_eq!(found.extensions.len(), 1);
        assert_eq!(found.problems.len(), 1);
        assert!(
            found.problems[0]
                .to_string()
                .contains("extension.toml, line 1"),
            "{}",
            found.problems[0]
        );
    }
}
