//! Development helpers for Suni. Run with `cargo xtask <command>`.

use std::process::{Command, ExitCode};

const USAGE: &str = "\
usage: cargo xtask <command>

commands:
  check-core-deps   fail if suni-core depends on a GUI, window or graphics crate";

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
            "suni-core",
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
        println!("suni-core: no GUI, window or graphics dependencies");
        Ok(())
    } else {
        Err(format!(
            "suni-core must not depend on: {}",
            found.join(", ")
        ))
    }
}
