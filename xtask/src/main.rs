//! Development helpers for Strax. Run with `cargo xtask <command>`.

mod bench;
mod grammars;
mod single_instance;
mod wasm;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const USAGE: &str = "\
usage: cargo xtask <command>

commands:
  check-core-deps   fail if strax-core depends on a GUI, window or graphics crate
  gen-testdata      write the test files to testdata/generated/
  build-grammars    compile the syntax grammars to WebAssembly with clang and
                    write one folder per grammar to target/grammars/
                    [--out DIR] [--only ID[,ID...]]
  bench-startup     start the release build repeatedly and write median and p95
                    of the start-up times to docs/measurements/results-<os>-<renderer>.md
                    [--renderer auto|gpu|software] [--runs 20] [--file PATH]
                    [--no-build] [--label NAME] [--before COMMAND]
                    [--session-tabs N] [--session-folder DIR]
  bench-single-instance
                    start Strax, then time second starts that hand a file
                    over, and write docs/measurements/results-<os>-single-instance.md
                    [--renderer auto|gpu|software] [--runs 20] [--no-build]";

/// Size of the large log file (Leistungsziel: 100 MB bis erste Ansicht < 1 s).
const LOG_SIZE: u64 = 100 * 1024 * 1024;
/// Size of the ASCII-only log, the same as the 100 KB UTF-8 fixture.
const SMALL_LOG_SIZE: u64 = strax_testdata::SMALL_SIZE as u64;
/// Size of the file that is one long line.
const LONG_LINE_SIZE: usize = 1024 * 1024;

/// Crates the editor core must never depend on (CLAUDE.md, architecture rules).
const FORBIDDEN_IN_CORE: &[&str] = &[
    "iced",
    "winit",
    "wgpu",
    "tiny-skia",
    "softbuffer",
    "cosmic-text",
];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("check-core-deps") => check_core_deps(),
        Some("gen-testdata") => gen_testdata(),
        Some("build-grammars") => grammars::build_grammars(&args[1..]),
        Some("bench-startup") => bench::bench_startup(&args[1..]),
        Some("bench-single-instance") => single_instance::bench_single_instance(&args[1..]),
        _ => Err(USAGE.to_string()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn check_core_deps() -> Result<(), String> {
    let output = Command::new(env!("CARGO"))
        .args([
            "tree",
            "--package",
            "strax-core",
            "--edges",
            "normal,build",
            "--prefix",
            "none",
            "--format",
            "{p}",
            "--target",
            "all",
        ])
        .output()
        .map_err(|error| format!("cannot run cargo tree: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    let tree = String::from_utf8_lossy(&output.stdout);
    let found: Vec<&str> = tree
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .filter(|name| {
            FORBIDDEN_IN_CORE
                .iter()
                .any(|forbidden| name == forbidden || name.starts_with(&format!("{forbidden}_")))
        })
        .collect();
    if found.is_empty() {
        println!("strax-core: no GUI, window or graphics dependencies");
        Ok(())
    } else {
        Err(format!(
            "strax-core must not depend on: {}",
            found.join(", ")
        ))
    }
}

/// The workspace root (xtask lives one level below it).
fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask is inside the workspace")
        .to_path_buf()
}

fn testdata_dir() -> PathBuf {
    workspace_root().join("testdata").join("generated")
}

/// The lines of utf8-100k.txt, grouped by script, for `scripts-<name>.txt`.
const SCRIPT_SAMPLES: &[(&str, &str)] = &[
    (
        "latin",
        "Größe ändern: Fenster schließt nicht, wenn Übergröße erreicht ist. Preis: 12,50 € – „Anführungszeichen“ und ‚einfache‘ … Ende.",
    ),
    (
        "greek-cyrillic",
        "Ελληνικά και κείμενο, Русский текст и ещё немного — gemischte Schriften.",
    ),
    (
        "emoji",
        "Emoji-Test: 👍 🎉 🚀 und zusammengesetzt 👩‍💻 sowie Hautton 👋🏽.",
    ),
    ("cjk", "日本語のテキスト, 한국어 — gemischte Schriften."),
];

/// `line` with a line number in front, repeated with LF until `size` bytes.
fn repeat_line(line: &str, size: usize) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(size + 256);
    let mut number = 1;
    while bytes.len() < size {
        bytes.extend_from_slice(format!("{number:05} {line}\n").as_bytes());
        number += 1;
    }
    bytes
}

fn gen_testdata() -> Result<(), String> {
    let dir = testdata_dir();
    let io = |what: &Path, error: std::io::Error| format!("{}: {error}", what.display());
    fs::create_dir_all(&dir).map_err(|error| io(&dir, error))?;
    for fixture in strax_testdata::small_fixtures() {
        let path = dir.join(fixture.file_name);
        fs::write(&path, &fixture.bytes).map_err(|error| io(&path, error))?;
        println!("{:>12} bytes  {}", fixture.bytes.len(), path.display());
    }
    // Same size as utf8-100k.txt, but ASCII only: shows what the font
    // fallback for other scripts costs.
    let small_log = dir.join("log-100k.log");
    strax_testdata::write_log(&small_log, SMALL_LOG_SIZE).map_err(|error| io(&small_log, error))?;
    println!("{SMALL_LOG_SIZE:>12} bytes  {}", small_log.display());
    // One kind of text each, about as large as utf8-100k.txt: shows which
    // scripts make the first frame slow (font fallback).
    for (name, line) in SCRIPT_SAMPLES {
        let path = dir.join(format!("scripts-{name}.txt"));
        let bytes = repeat_line(line, strax_testdata::SMALL_SIZE);
        fs::write(&path, &bytes).map_err(|error| io(&path, error))?;
        println!("{:>12} bytes  {}", bytes.len(), path.display());
    }
    let log = dir.join("log-100mb.log");
    strax_testdata::write_log(&log, LOG_SIZE).map_err(|error| io(&log, error))?;
    println!("{LOG_SIZE:>12} bytes  {}", log.display());
    let long = dir.join("long-line-1mb.txt");
    strax_testdata::write_long_line(&long, LONG_LINE_SIZE).map_err(|error| io(&long, error))?;
    println!("{LONG_LINE_SIZE:>12} bytes  {}", long.display());
    Ok(())
}
