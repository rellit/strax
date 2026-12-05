//! `cargo xtask build-extensions`: compiles each extension in `extensions/`
//! to WebAssembly and writes the folder Strax loads it from (GOAL.md, M18).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use strax_core::extension::{MODULE_FILE, Manifest};

use crate::wasm::imports;
use crate::{target_dir, workspace_root};

/// The cargo profile of extensions (workspace Cargo.toml).
const PROFILE: &str = "wasm-extension";
const TARGET: &str = "wasm32-unknown-unknown";
/// Extension crates are named after their folder with this prefix.
const PACKAGE_PREFIX: &str = "strax-extension-";
const MANIFEST_FILE: &str = "extension.toml";
/// The one function Strax gives extensions (docs/EXTENSIONS.md).
const ALLOWED_IMPORT: (&str, &str) = ("strax", "read");

const HINT: &str = "build-extensions needs the WebAssembly target of Rust: \
rustup target add wasm32-unknown-unknown";

/// An extension crate in `extensions/`.
struct Source {
    folder: PathBuf,
    package: String,
    manifest: Manifest,
}

pub fn build_extensions(args: &[String]) -> Result<(), String> {
    let out = parse(args)?;
    let start = Instant::now();
    let sources = sources()?;
    let mut command = Command::new(env!("CARGO"));
    command
        .args(["build", "--profile", PROFILE, "--target", TARGET])
        .current_dir(workspace_root());
    for source in &sources {
        command.args(["--package", &source.package]);
    }
    let status = command
        .status()
        .map_err(|error| format!("cannot run cargo build: {error}"))?;
    if !status.success() {
        return Err(format!("cargo build of the extensions failed. {HINT}"));
    }
    for source in &sources {
        let size = write_folder(source, &out)?;
        println!("{}: {size} bytes", source.manifest.id);
    }
    println!(
        "{} extensions in {} ({:.1} s)",
        sources.len(),
        out.display(),
        start.elapsed().as_secs_f64()
    );
    Ok(())
}

fn parse(args: &[String]) -> Result<PathBuf, String> {
    let mut out = target_dir().join("extensions");
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => {
                out = PathBuf::from(args.next().ok_or("--out needs a folder")?);
            }
            other => return Err(format!("unknown option {other}")),
        }
    }
    Ok(out)
}

/// The folders in `extensions/` with a crate and a manifest, by name.
fn sources() -> Result<Vec<Source>, String> {
    let root = workspace_root().join("extensions");
    let entries = fs::read_dir(&root).map_err(|error| io(&root, &error))?;
    let mut folders: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.join("Cargo.toml").is_file() && path.join(MANIFEST_FILE).is_file())
        .collect();
    folders.sort();
    folders
        .into_iter()
        .map(|folder| {
            let manifest_path = folder.join(MANIFEST_FILE);
            let text =
                fs::read_to_string(&manifest_path).map_err(|error| io(&manifest_path, &error))?;
            let manifest =
                Manifest::parse(&text, &manifest_path).map_err(|error| error.to_string())?;
            let name = folder
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or_else(|| format!("{}: not a UTF-8 name", folder.display()))?;
            Ok(Source {
                package: format!("{PACKAGE_PREFIX}{name}"),
                folder,
                manifest,
            })
        })
        .collect()
}

/// Writes `<out>/<id>/extension.toml` and `extension.wasm`; returns the
/// size of the module.
fn write_folder(source: &Source, out: &Path) -> Result<u64, String> {
    let built = target_dir()
        .join(TARGET)
        .join(PROFILE)
        .join(format!("{}.wasm", source.package.replace('-', "_")));
    let bytes = fs::read(&built).map_err(|error| io(&built, &error))?;
    check_imports(&built, &bytes)?;
    let folder = out.join(&source.manifest.id);
    fs::create_dir_all(&folder).map_err(|error| io(&folder, &error))?;
    let manifest = folder.join(MANIFEST_FILE);
    fs::copy(source.folder.join(MANIFEST_FILE), &manifest)
        .map_err(|error| io(&manifest, &error))?;
    let module = folder.join(MODULE_FILE);
    fs::write(&module, &bytes).map_err(|error| io(&module, &error))?;
    Ok(bytes.len() as u64)
}

/// Fails if the module asks for more than `strax.read`: Strax would refuse
/// to load it.
fn check_imports(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let imports = imports(bytes).map_err(|message| format!("{}: {message}", path.display()))?;
    let unknown: Vec<String> = imports
        .into_iter()
        .filter(|(module, name)| (module.as_str(), name.as_str()) != ALLOWED_IMPORT)
        .map(|(module, name)| format!("{module}.{name}"))
        .collect();
    if unknown.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} asks for {}; an extension gets only strax.read",
            path.display(),
            unknown.join(", ")
        ))
    }
}

fn io(path: &Path, error: &std::io::Error) -> String {
    format!("{}: {error}", path.display())
}
