//! Development helpers for Strax. Run with `cargo xtask <command>`.

mod bench;
mod extensions;
mod grammars;
mod licenses;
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
  build-extensions  compile the extensions in extensions/ to WebAssembly and
                    write one folder per extension to target/extensions/
                    [--out DIR]
  licenses          write the licenses the About dialog shows to
                    crates/strax-app/assets/licenses.txt, with cargo-about
                    [--check]
  bench-startup     start the release build repeatedly and write median and p95
                    of the start-up times to docs/measurements/results-<os>-<renderer>.md
                    [--renderer auto|gpu|software] [--runs 20] [--file PATH]
                    [--no-build] [--label NAME] [--before COMMAND]
                    [--session-tabs N] [--session-folder DIR] [--diff LEFT RIGHT]
                    [--binary PATH]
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
/// Pairs of log files for `bench-startup --diff` (docs/KONZEPT-LANG.md,
/// "Zwei Dateien vergleichen"): name, size and number of differences.
const DIFF_PAIRS: &[(&str, u64, usize)] = &[
    ("diff-100k", SMALL_LOG_SIZE, 50),
    ("diff-10mb", 10 * 1024 * 1024, 1000),
];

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
        Some("build-extensions") => extensions::build_extensions(&args[1..]),
        Some("licenses") => licenses::licenses(&args[1..]),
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
/// Where cargo builds: `CARGO_TARGET_DIR`, else `target/` in the workspace.
fn target_dir() -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR")
        .filter(|folder| !folder.is_empty())
        .map_or_else(|| workspace_root().join("target"), PathBuf::from)
}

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
    for &(name, size, changes) in DIFF_PAIRS {
        let left = dir.join(format!("{name}-left.log"));
        strax_testdata::write_log(&left, size).map_err(|error| io(&left, error))?;
        let text = fs::read_to_string(&left).map_err(|error| io(&left, error))?;
        let right = dir.join(format!("{name}-right.log"));
        fs::write(&right, changed_copy(&text, changes)).map_err(|error| io(&right, error))?;
        println!(
            "{size:>12} bytes  {} and -right ({changes} differences)",
            left.display()
        );
    }
    Ok(())
}

/// A copy of `text` with `changes` differences spread evenly over it: in
/// turn a line with a word more, an added line and a removed line. Many
/// equal lines lie between them, so a comparison finds exactly `changes`
/// differences.
fn changed_copy(text: &str, changes: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let step = lines.len() / (changes + 1);
    let mut out = String::with_capacity(text.len() + changes * 32);
    let mut next = 1;
    for (index, line) in lines.iter().enumerate() {
        let change = (step > 2 && next <= changes && index == next * step).then_some(next % 3);
        if change.is_some() {
            next += 1;
        }
        match change {
            Some(0) => out.push_str(&format!("{line} changed\n")),
            Some(1) => out.push_str(&format!("{line}\nadded line {next}\n")),
            Some(_) => {}
            None => {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;

    use strax_core::{DiffOptions, diff_lines};

    use super::changed_copy;

    #[test]
    fn a_changed_copy_has_exactly_the_requested_differences() {
        let text: String = (0..1000).map(|index| format!("entry {index}\n")).collect();
        let copy = changed_copy(&text, 30);
        let left: Vec<&str> = text.lines().collect();
        let right: Vec<&str> = copy.lines().collect();
        let diff = diff_lines(
            &left,
            &right,
            &DiffOptions::default(),
            &AtomicBool::new(false),
        )
        .expect("not cancelled");
        assert_eq!(diff.hunks.len(), 30);
    }
}
