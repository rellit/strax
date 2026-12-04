//! `cargo xtask bench-startup`: starts the release binary several times with
//! `--bench-startup`, collects its JSON lines and writes median and p95 of
//! every measure to `docs/measurements/results-<os>-<renderer>[-<file>].md`
//! (the spike's results stay in `docs/spike/`).
//! Method: docs/spike/MESSMETHODE.md.
//!
//! Strax runs with configuration and data folders of its own under
//! `target/bench-startup`, so the settings and session of the user change
//! nothing: the settings are the unchanged template, which Strax reads like
//! any settings.toml; `--session-tabs N` measures a restored session with
//! N tabs, `--session-folder DIR` one whose window has the folder DIR open
//! with the file tree shown. `--diff LEFT RIGHT` measures `strax --diff`:
//! the run ends when the first frame with the differences has been
//! presented.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::{testdata_dir, workspace_root};

/// The file measured unless `--file` says otherwise (docs/spike/GOAL-SPIKE.md: the 100 KB file).
const DEFAULT_FILE: &str = "utf8-100k.txt";
/// How long one start may take before it counts as hung.
const TIMEOUT: Duration = Duration::from_secs(60);
/// Pause between runs, so the desktop has settled after the last window.
const PAUSE: Duration = Duration::from_millis(300);
/// Environment variables that change what is measured; noted in the results.
const ENVIRONMENT: &[&str] = &["WGPU_BACKEND", "WGPU_POWER_PREF", "FONTCONFIG_FILE"];
/// The measures in the order of the start-up phases.
const MEASURES: &[(&str, &str)] = &[
    ("t_main_ms", "Prozessstart → `main`"),
    ("settings_ms", "Dauer settings.toml lesen"),
    ("session_ms", "Dauer Sitzung lesen"),
    ("t_document_ms", "Datei geladen (eigener Thread)"),
    ("t_fonts_ms", "Start-Schriften geladen (eigener Thread)"),
    ("t_first_redraw_ms", "erstes Neuzeichnen des Fensters"),
    ("t_window_ms", "Fenster offen (Ereignis `Opened`)"),
    ("t_loaded_ms", "Dokument in der Oberfläche"),
    ("t_first_draw_ms", "erster Frame mit Text gezeichnet"),
    ("t_first_frame_ms", "erster Frame mit Text präsentiert"),
    ("t_editable_ms", "editierbar"),
    (
        "fonts_ms",
        "Dauer Start-Schriften (mitgeliefert + Oberfläche)",
    ),
    ("open_ms", "Dauer Datei laden und dekodieren"),
    ("rss_mb", "Arbeitsspeicher (RSS) in MiB"),
    ("tabs", "Tabs im Fenster"),
];
/// The measures of a comparison (`--diff`).
const DIFF_MEASURES: &[(&str, &str)] = &[
    (
        "t_compare_requested_ms",
        "Vergleich an den Diff-Thread gegeben",
    ),
    ("t_compared_ms", "Ergebnis in der Oberfläche"),
    ("compare_ms", "Dauer Vergleich im Diff-Thread"),
    (
        "t_differences_frame_ms",
        "erster Frame mit Unterschieden präsentiert",
    ),
    (
        "differences_after_first_frame_ms",
        "Unterschiede nach dem ersten Frame",
    ),
    ("differences", "gefundene Unterschiede"),
];
/// Differences are visible at most this long after the first frame
/// (docs/KONZEPT-LANG.md, "Zwei Dateien vergleichen").
const DIFF_AFTER_FIRST_FRAME_MS: f64 = 50.0;

struct Options {
    renderer: String,
    runs: usize,
    file: PathBuf,
    build: bool,
    /// Appended to the result file name, for variants such as another
    /// `WGPU_BACKEND` (the child process inherits the environment).
    label: Option<String>,
    /// A shell command run before every start, outside the measurement, e.g.
    /// to drop files from the cache for a cold start.
    before: Option<String>,
    /// Tabs of a restored session (the measured file is the last one).
    session_tabs: Option<usize>,
    /// The folder of the restored window, with the file tree shown.
    session_folder: Option<PathBuf>,
    /// The right side of `--diff`; `file` is the left one.
    diff: Option<PathBuf>,
    /// Measure this binary instead of the release build (no build).
    binary: Option<PathBuf>,
}

fn parse(args: &[String]) -> Result<Options, String> {
    let mut options = Options {
        renderer: "auto".into(),
        runs: 20,
        file: testdata_dir().join(DEFAULT_FILE),
        build: true,
        label: None,
        before: None,
        session_tabs: None,
        session_folder: None,
        diff: None,
        binary: None,
    };
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .cloned()
                .ok_or_else(|| format!("{arg} needs a value"))
        };
        match arg.as_str() {
            "--renderer" => {
                options.renderer = value()?;
                if !["auto", "gpu", "software"].contains(&options.renderer.as_str()) {
                    return Err("--renderer needs auto, gpu or software".into());
                }
            }
            "--runs" => {
                options.runs = value()?
                    .parse()
                    .ok()
                    .filter(|&runs| runs > 0)
                    .ok_or("--runs needs a positive number")?;
            }
            "--file" => options.file = PathBuf::from(value()?),
            "--no-build" => options.build = false,
            "--label" => options.label = Some(value()?),
            "--before" => options.before = Some(value()?),
            "--session-tabs" => {
                options.session_tabs = Some(
                    value()?
                        .parse()
                        .ok()
                        .filter(|&tabs| tabs > 0)
                        .ok_or("--session-tabs needs a positive number")?,
                );
            }
            "--session-folder" => {
                let folder = PathBuf::from(value()?);
                let folder = fs::canonicalize(&folder)
                    .ok()
                    .filter(|folder| folder.is_dir())
                    .ok_or_else(|| format!("{} is not a folder", folder.display()))?;
                options.session_folder = Some(folder);
            }
            "--diff" => {
                options.file = PathBuf::from(value()?);
                options.diff = Some(PathBuf::from(value()?));
            }
            "--binary" => options.binary = Some(PathBuf::from(value()?)),
            other => return Err(format!("unknown option {other}")),
        }
    }
    Ok(options)
}

pub fn bench_startup(args: &[String]) -> Result<(), String> {
    let options = parse(args)?;
    for file in std::iter::once(&options.file).chain(&options.diff) {
        if !file.exists() {
            return Err(format!(
                "{} is missing: run `cargo xtask gen-testdata` first",
                file.display()
            ));
        }
    }
    if options.build && options.binary.is_none() {
        let status = Command::new(env!("CARGO"))
            .args(["build", "--release", "--package", "strax-app"])
            .current_dir(workspace_root())
            .status()
            .map_err(|error| format!("cannot run cargo build: {error}"))?;
        if !status.success() {
            return Err("cargo build --release failed".into());
        }
    }
    let binary = match &options.binary {
        Some(binary) => binary.clone(),
        None => binary_path()?,
    };
    let folders = Folders::prepare(if options.diff.is_some() {
        "bench-startup-diff"
    } else {
        "bench-startup"
    })?;
    if options.session_tabs.is_some() || options.session_folder.is_some() {
        folders.write_session(
            options.session_tabs.unwrap_or(1),
            options.session_folder.as_deref(),
        )?;
    }

    let mut runs = Vec::new();
    for run in 1..=options.runs {
        if let Some(command) = &options.before {
            run_shell(command, &binary, &options.file)?;
        }
        std::thread::sleep(PAUSE);
        let line = run_once(&binary, &options, &folders)?;
        eprintln!("run {run}/{}: {line}", options.runs);
        runs.push((line.clone(), parse_flat_json(&line)?));
    }

    let report = report(&options, &binary, &runs);
    let path = results_path(&options);
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory)
            .map_err(|error| format!("{}: {error}", directory.display()))?;
    }
    fs::write(&path, report).map_err(|error| format!("{}: {error}", path.display()))?;
    println!("{}", path.display());
    Ok(())
}

/// Configuration and data folders of Strax for a benchmark, under
/// `target/<name>`, emptied before each benchmark. The configuration
/// folder holds the settings template, as after Menu › Settings: every
/// value is read, none changed.
pub struct Folders {
    pub root: PathBuf,
    pub config: PathBuf,
    pub data: PathBuf,
}

impl Folders {
    pub fn prepare(name: &str) -> Result<Self, String> {
        let root = target_dir().join(name);
        if root.exists() {
            fs::remove_dir_all(&root).map_err(|error| format!("{}: {error}", root.display()))?;
        }
        let folders = Self {
            config: root.join("config"),
            data: root.join("data"),
            root,
        };
        for folder in [&folders.config, &folders.data] {
            fs::create_dir_all(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
        }
        let settings = folders.config.join("settings.toml");
        fs::write(&settings, strax_core::SETTINGS_TEMPLATE)
            .map_err(|error| format!("{}: {error}", settings.display()))?;
        Ok(folders)
    }

    /// Lets a Strax process use these folders.
    pub fn apply(&self, command: &mut Command) {
        command
            .env("STRAX_CONFIG_DIR", &self.config)
            .env("STRAX_DATA_DIR", &self.data);
    }

    /// A session with one window of `tabs` tabs: small files of their own,
    /// and the measured file, which the command line adds as the last tab.
    /// With `folder` the window has that folder open and shows its tree.
    fn write_session(&self, tabs: usize, folder: Option<&Path>) -> Result<(), String> {
        let files = self.root.join("tabs");
        fs::create_dir_all(&files).map_err(|error| format!("{}: {error}", files.display()))?;
        let mut session = String::from(
            "version = 1\nzoom_percent = 100\nribbon_collapsed = false\n\n[[window]]\nactive = 0\n",
        );
        if let Some(folder) = folder {
            let _ = writeln!(
                session,
                "folder = {}\nfile_tree_open = true",
                toml_string(&folder.to_string_lossy())
            );
        }
        for number in 1..tabs {
            let file = files.join(format!("tab-{number:03}.txt"));
            fs::write(&file, format!("Tab {number}\n"))
                .map_err(|error| format!("{}: {error}", file.display()))?;
            let _ = writeln!(
                session,
                "\n[[window.tab]]\npath = {}\nline = 0\ncolumn = 0",
                toml_string(&file.to_string_lossy())
            );
        }
        let path = self.data.join("session.toml");
        fs::write(&path, session).map_err(|error| format!("{}: {error}", path.display()))
    }
}

/// A TOML basic string.
fn toml_string(text: &str) -> String {
    let mut quoted = String::from('"');
    for ch in text.chars() {
        match ch {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            ch if ch.is_control() => {
                let _ = write!(quoted, "\\u{:04X}", u32::from(ch));
            }
            ch => quoted.push(ch),
        }
    }
    quoted.push('"');
    quoted
}

/// The program name from `[[bin]] name` in crates/strax-app/Cargo.toml, the
/// one place it is defined.
pub fn binary_path() -> Result<PathBuf, String> {
    let manifest_path = workspace_root().join("crates/strax-app/Cargo.toml");
    let manifest = fs::read_to_string(&manifest_path)
        .map_err(|error| format!("{}: {error}", manifest_path.display()))?;
    let after_bin = manifest
        .split("[[bin]]")
        .nth(1)
        .ok_or("no [[bin]] section in crates/strax-app/Cargo.toml")?;
    let name = after_bin
        .lines()
        .map(str::trim)
        .find_map(|line| line.strip_prefix("name"))
        .and_then(|rest| rest.split('"').nth(1))
        .ok_or("no name in the [[bin]] section")?;
    Ok(target_dir()
        .join("release")
        .join(format!("{name}{}", std::env::consts::EXE_SUFFIX)))
}

/// Where cargo builds: `CARGO_TARGET_DIR`, else `target/` in the workspace.
fn target_dir() -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR")
        .filter(|folder| !folder.is_empty())
        .map_or_else(|| workspace_root().join("target"), PathBuf::from)
}

/// Runs `command` through the shell. The binary and the measured file are
/// passed as `$1` and `$2` on Unix and appended to the command on Windows.
fn run_shell(command: &str, binary: &Path, file: &Path) -> Result<(), String> {
    let mut shell = if cfg!(windows) {
        let mut shell = Command::new("cmd");
        shell.arg("/C").arg(command);
        shell
    } else {
        let mut shell = Command::new("sh");
        shell.args(["-c", command, "sh"]);
        shell
    };
    let status = shell
        .arg(binary)
        .arg(file)
        .current_dir(workspace_root())
        .status()
        .map_err(|error| format!("cannot run {command}: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{command} failed: {status}"))
    }
}

fn run_once(binary: &Path, options: &Options, folders: &Folders) -> Result<String, String> {
    let t0 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_nanos();
    let mut command = Command::new(binary);
    folders.apply(&mut command);
    command.args(["--renderer", &options.renderer, "--bench-startup"]);
    if let Some(right) = &options.diff {
        command.arg("--diff").arg(&options.file).arg(right);
    } else {
        command.arg(&options.file);
    }
    let mut child = command
        .env("STRAX_BENCH_T0_NS", t0.to_string())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot start {}: {error}", binary.display()))?;
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|error| error.to_string())? {
            break status;
        }
        if started.elapsed() > TIMEOUT {
            let _ = child.kill();
            return Err(format!("no result after {TIMEOUT:?}"));
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let mut stdout = String::new();
    let mut stderr = String::new();
    if let Some(mut out) = child.stdout.take() {
        let _ = out.read_to_string(&mut stdout);
    }
    if let Some(mut err) = child.stderr.take() {
        let _ = err.read_to_string(&mut stderr);
    }
    let line = stdout.lines().find(|line| line.starts_with('{'));
    match line {
        Some(line) if status.success() => Ok(line.to_string()),
        _ => Err(format!("run failed ({status}): {}", stderr.trim())),
    }
}

/// Values of one flat JSON object: numbers, strings or null.
#[derive(Debug, Clone, PartialEq)]
enum Value {
    Number(f64),
    Text(String),
    Flag(bool),
    Null,
}

fn parse_flat_json(line: &str) -> Result<BTreeMap<String, Value>, String> {
    let error = || format!("not a flat JSON object: {line}");
    let body = line
        .trim()
        .strip_prefix('{')
        .and_then(|rest| rest.strip_suffix('}'))
        .ok_or_else(error)?;
    let mut values = BTreeMap::new();
    let mut chars = body.chars().peekable();
    let read_string = |chars: &mut std::iter::Peekable<std::str::Chars<'_>>| {
        let mut text = String::new();
        while let Some(ch) = chars.next() {
            match ch {
                '"' => return Some(text),
                '\\' => match chars.next()? {
                    'u' => {
                        let hex: String = chars.by_ref().take(4).collect();
                        text.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                    }
                    other => text.push(other),
                },
                ch => text.push(ch),
            }
        }
        None
    };
    loop {
        match chars.next() {
            None => break,
            Some('"') => {}
            Some(_) => return Err(error()),
        }
        let key = read_string(&mut chars).ok_or_else(error)?;
        if chars.next() != Some(':') {
            return Err(error());
        }
        let value = if chars.peek() == Some(&'"') {
            chars.next();
            Value::Text(read_string(&mut chars).ok_or_else(error)?)
        } else {
            let raw: String = std::iter::from_fn(|| chars.next_if(|&ch| ch != ',')).collect();
            match raw.as_str() {
                "null" => Value::Null,
                "true" => Value::Flag(true),
                "false" => Value::Flag(false),
                number => Value::Number(number.parse().map_err(|_| error())?),
            }
        };
        values.insert(key, value);
        match chars.next() {
            None => break,
            Some(',') => {}
            Some(_) => return Err(error()),
        }
    }
    Ok(values)
}

fn results_path(options: &Options) -> PathBuf {
    let stem = options
        .file
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    let suffix = if options
        .file
        .file_name()
        .is_some_and(|name| name == DEFAULT_FILE)
    {
        String::new()
    } else {
        format!("-{stem}")
    };
    let label = options
        .label
        .as_ref()
        .map(|label| format!("-{label}"))
        .unwrap_or_default();
    let tabs = options
        .session_tabs
        .map(|tabs| format!("-tabs{tabs}"))
        .unwrap_or_default();
    let suffix = if options.diff.is_some() {
        format!("-diff-{stem}")
    } else {
        suffix
    };
    let folder = if options.session_folder.is_some() {
        "-folder"
    } else {
        ""
    };
    workspace_root().join("docs/measurements").join(format!(
        "results-{}-{}{suffix}{tabs}{folder}{label}.md",
        std::env::consts::OS,
        options.renderer
    ))
}

/// Median and 95th percentile (nearest rank).
pub fn statistics(mut values: Vec<f64>) -> Option<(f64, f64, f64, f64)> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(f64::total_cmp);
    let rank =
        |p: f64| values[((p * values.len() as f64).ceil() as usize).clamp(1, values.len()) - 1];
    let median = if values.len() % 2 == 1 {
        values[values.len() / 2]
    } else {
        (values[values.len() / 2 - 1] + values[values.len() / 2]) / 2.0
    };
    Some((median, rank(0.95), values[0], values[values.len() - 1]))
}

fn report(options: &Options, binary: &Path, runs: &[(String, BTreeMap<String, Value>)]) -> String {
    let first = &runs[0].1;
    let text = |key: &str| match first.get(key) {
        Some(Value::Text(text)) if !text.is_empty() => text.clone(),
        _ => "–".into(),
    };
    let number = |values: &BTreeMap<String, Value>, key: &str| match values.get(key) {
        Some(Value::Number(number)) => Some(*number),
        _ => None,
    };
    let size = fs::metadata(binary).map(|meta| meta.len()).unwrap_or(0);
    let file_size = fs::metadata(&options.file)
        .map(|meta| meta.len())
        .unwrap_or(0);

    let mut out = String::new();
    let _ = writeln!(
        out,
        "# Startzeit: {} / {}\n",
        std::env::consts::OS,
        options.renderer
    );
    let _ = writeln!(
        out,
        "Erzeugt mit `cargo xtask bench-startup --renderer {} --runs {}{}`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).\n",
        options.renderer,
        options.runs,
        file_option(options)
    );
    let _ = writeln!(out, "| Angabe | Wert |\n| --- | --- |");
    let rows = [
        ("Datum (UTC)", today()),
        ("System", system_description()),
        ("Prozessor", cpu_description()),
        ("Anzeige", display_description()),
        (
            "Renderer",
            format!("{} (angefordert: {})", text("renderer"), options.renderer),
        ),
        (
            "wgpu-Backend",
            match std::env::var("WGPU_BACKEND") {
                Ok(allowed) => format!("{} (erlaubt: `WGPU_BACKEND={allowed}`)", text("backend")),
                Err(_) => text("backend"),
            },
        ),
        (
            "Adapter",
            format!("{} (Quelle: {})", text("adapter"), text("adapter_source")),
        ),
        ("Schrift", text("font")),
        ("Oberflächenschrift", text("interface_font")),
        ("t0-Quelle", text("t0")),
        (
            if options.diff.is_some() {
                "Datei (links)"
            } else {
                "Datei"
            },
            format!(
                "`{}` ({} Bytes, {} Zeilen)",
                relative(&options.file).display(),
                file_size,
                number(first, "lines").map_or("–".into(), |lines| format!("{lines:.0}"))
            ),
        ),
        (
            "Vergleich",
            match &options.diff {
                Some(right) => format!(
                    "`--diff`, rechts `{}` ({} Bytes, {} Zeilen); {} Unterschiede{}",
                    relative(right).display(),
                    fs::metadata(right).map(|meta| meta.len()).unwrap_or(0),
                    number(first, "lines_right")
                        .map_or("–".into(), |lines| format!("{lines:.0}")),
                    number(first, "differences")
                        .map_or("–".into(), |count| format!("{count:.0}")),
                    match first.get("exact") {
                        Some(Value::Flag(false)) => ", grob (Zeitlimit)",
                        _ => "",
                    }
                ),
                None => "keiner".into(),
            },
        ),
        ("Sitzung", session_description(options)),
        (
            "Einstellungen",
            "settings.toml aus der Vorlage, unverändert (eigener Ordner unter `target/`)".into(),
        ),
        ("Läufe", runs.len().to_string()),
        ("Programm", program_description(options, size)),
    ];
    for (name, value) in rows {
        let _ = writeln!(out, "| {name} | {value} |");
    }

    let _ = writeln!(
        out,
        "\n| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |\n| --- | --- | ---: | ---: | ---: | ---: | ---: |"
    );
    let diff_measures = if options.diff.is_some() {
        DIFF_MEASURES
    } else {
        &[]
    };
    for (key, meaning) in MEASURES.iter().chain(diff_measures) {
        let values: Vec<f64> = runs
            .iter()
            .filter_map(|(_, run)| number(run, key))
            .collect();
        let first_run = number(first, key).map_or("–".into(), |value| format!("{value:.1}"));
        match statistics(values) {
            Some((median, p95, min, max)) => {
                let _ = writeln!(
                    out,
                    "| `{key}` | {meaning} | {median:.1} | {p95:.1} | {min:.1} | {max:.1} | {first_run} |"
                );
            }
            None => {
                let _ = writeln!(out, "| `{key}` | {meaning} | – | – | – | – | – |");
            }
        }
    }

    let editable: Vec<f64> = runs
        .iter()
        .filter_map(|(_, run)| number(run, "t_editable_ms"))
        .collect();
    if let Some((median, p95, _, _)) = statistics(editable) {
        let verdict = |value: f64| {
            if value < 150.0 {
                "erreicht"
            } else {
                "verfehlt"
            }
        };
        let _ = writeln!(
            out,
            "\nZiel „Kaltstart bis editierbar < 150 ms“: Median {median:.1} ms – {}; p95 {p95:.1} ms – {}. {}",
            verdict(median),
            verdict(p95),
            match &options.before {
                Some(command) =>
                    format!("Vor jedem Lauf lief `{command}` (außerhalb der Messung)."),
                None => "Die Läufe sind Warmstarts (Programm und Datei im Dateicache).".into(),
            }
        );
    }

    let after_first_frame: Vec<f64> = runs
        .iter()
        .filter_map(|(_, run)| number(run, "differences_after_first_frame_ms"))
        .collect();
    if options.diff.is_some()
        && let Some((median, p95, _, _)) = statistics(after_first_frame)
    {
        let verdict = |value: f64| {
            if value <= DIFF_AFTER_FIRST_FRAME_MS {
                "erreicht"
            } else {
                "verfehlt"
            }
        };
        let _ = writeln!(
            out,
            "\nZiel „Unterschiede spätestens {DIFF_AFTER_FIRST_FRAME_MS:.0} ms nach dem ersten Frame“: Median {median:.1} ms – {}; p95 {p95:.1} ms – {}.",
            verdict(median),
            verdict(p95),
        );
    }

    let _ = writeln!(
        out,
        "\n<details><summary>Rohdaten (JSON je Lauf)</summary>\n\n```json"
    );
    for (line, _) in runs {
        let _ = writeln!(out, "{line}");
    }
    let _ = writeln!(out, "```\n\n</details>");
    out
}

/// The restored session, for the results.
fn session_description(options: &Options) -> String {
    let tabs = match options.session_tabs {
        Some(tabs) => format!(
            "ein Fenster mit {tabs} Tabs, die Datei als letzter und aktiver (`--session-tabs {tabs}`); geladen wird nur der aktive"
        ),
        None if options.session_folder.is_some() => {
            "ein Fenster, die Datei als einziger Tab".into()
        }
        None => return "keine (eigener leerer Datenordner)".into(),
    };
    match &options.session_folder {
        Some(folder) => format!(
            "{tabs}; im Fenster ist der Ordner `{}` geöffnet und der Dateibaum eingeblendet (`--session-folder`)",
            shown_path(folder)
        ),
        None => tabs,
    }
}

/// `path` relative to the workspace, if it lies in it.
fn shown_path(path: &Path) -> String {
    match path.strip_prefix(workspace_root()) {
        Ok(relative) if relative.as_os_str().is_empty() => ".".into(),
        Ok(relative) => relative.display().to_string(),
        Err(_) => path.display().to_string(),
    }
}

/// The optional parts of the command line, so the run can be repeated.
fn file_option(options: &Options) -> String {
    let mut text = String::new();
    if let Some(right) = &options.diff {
        text.push_str(&format!(
            " --diff {} {}",
            relative(&options.file).display(),
            relative(right).display()
        ));
    } else if options
        .file
        .file_name()
        .is_none_or(|name| name != DEFAULT_FILE)
    {
        text.push_str(&format!(" --file {}", relative(&options.file).display()));
    }
    if let Some(label) = &options.label {
        text.push_str(&format!(" --label {label}"));
    }
    if let Some(command) = &options.before {
        text.push_str(&format!(" --before '{command}'"));
    }
    if let Some(tabs) = options.session_tabs {
        text.push_str(&format!(" --session-tabs {tabs}"));
    }
    if let Some(folder) = &options.session_folder {
        text.push_str(&format!(" --session-folder {}", shown_path(folder)));
    }
    let settings: Vec<String> = ENVIRONMENT
        .iter()
        .filter_map(|name| {
            let value = std::env::var(name).ok()?;
            let value = Path::new(&value)
                .strip_prefix(workspace_root())
                .map_or(value.clone(), |relative| relative.display().to_string());
            Some(format!("{name}={value}"))
        })
        .collect();
    if !settings.is_empty() {
        text = format!("{text}` mit `{}", settings.join(" "));
    }
    text
}

/// `path` relative to the workspace when it lies inside it.
fn relative(path: &Path) -> PathBuf {
    path.strip_prefix(workspace_root())
        .map_or_else(|_| path.to_path_buf(), Path::to_path_buf)
}

pub fn today() -> String {
    let days = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|since| since.as_secs() / 86_400)
        .unwrap_or(0) as i64;
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

fn command_output(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (output.status.success() && !text.is_empty()).then_some(text)
}

pub fn system_description() -> String {
    let description = if cfg!(target_os = "linux") {
        let name = fs::read_to_string("/etc/os-release")
            .ok()
            .and_then(|release| {
                release
                    .lines()
                    .find_map(|line| line.strip_prefix("PRETTY_NAME="))
                    .map(|name| name.trim_matches('"').to_string())
            });
        let kernel = command_output("uname", &["-r"]);
        match (name, kernel) {
            (Some(name), Some(kernel)) => Some(format!("{name}, Kernel {kernel}")),
            (name, kernel) => name.or(kernel),
        }
    } else if cfg!(target_os = "macos") {
        command_output("sw_vers", &["-productVersion"]).map(|version| format!("macOS {version}"))
    } else if cfg!(windows) {
        command_output("cmd", &["/C", "ver"])
    } else {
        None
    };
    description.unwrap_or_else(|| std::env::consts::OS.into())
}

pub fn cpu_description() -> String {
    let description = if cfg!(target_os = "linux") {
        fs::read_to_string("/proc/cpuinfo").ok().and_then(|info| {
            info.lines()
                .find(|line| line.starts_with("model name"))
                .and_then(|line| line.split(':').nth(1))
                .map(|name| name.trim().to_string())
        })
    } else if cfg!(target_os = "macos") {
        command_output("sysctl", &["-n", "machdep.cpu.brand_string"])
    } else {
        std::env::var("PROCESSOR_IDENTIFIER").ok()
    };
    let threads = std::thread::available_parallelism().map_or(0, usize::from);
    format!(
        "{}, {threads} Threads",
        description.unwrap_or_else(|| "unbekannt".into())
    )
}

pub fn display_description() -> String {
    if cfg!(target_os = "linux") {
        let session = std::env::var("XDG_SESSION_TYPE").unwrap_or_default();
        let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
        let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
        // Named because it may differ from the session, e.g. a virtual X
        // server such as Xvfb on a Wayland desktop.
        let x11 = std::env::var("DISPLAY")
            .map_or("X11".into(), |display| format!("X11 (`DISPLAY={display}`)"));
        format!(
            "{} ({}), Fenster über {}",
            if session.is_empty() { "?" } else { &session },
            if desktop.is_empty() { "?" } else { &desktop },
            if wayland { "Wayland" } else { &x11 }
        )
    } else {
        "Desktop des Systems".into()
    }
}

/// Size and origin of the measured program. A binary given with
/// `--binary` may come from any commit, so the checkout's is not claimed.
fn program_description(options: &Options, size: u64) -> String {
    match &options.binary {
        Some(binary) => format!("{size} Bytes, `{}` (`--binary`)", binary.display()),
        None => format!("{size} Bytes, Commit {}", git_commit()),
    }
}

pub fn git_commit() -> String {
    let commit = command_output("git", &["rev-parse", "--short", "HEAD"]).unwrap_or("?".into());
    // Changes under docs/ (such as earlier result files) do not change the
    // program, so they do not count.
    let dirty = command_output(
        "git",
        &[
            "status",
            "--porcelain",
            "--untracked-files=no",
            "--",
            ".",
            ":(exclude)docs",
        ],
    )
    .is_some_and(|status| !status.is_empty());
    if dirty {
        format!("{commit} (mit lokalen Änderungen)")
    } else {
        commit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_json_lines_are_parsed() {
        let values =
            parse_flat_json(r#"{"renderer":"wgpu","adapter":"A \"B\" ä","t_ms":12.5,"x":null}"#)
                .unwrap();
        assert_eq!(values["renderer"], Value::Text("wgpu".into()));
        assert_eq!(values["adapter"], Value::Text("A \"B\" ä".into()));
        assert_eq!(values["t_ms"], Value::Number(12.5));
        assert_eq!(values["x"], Value::Null);
        let flags = parse_flat_json(r#"{"exact":true,"stale":false}"#).expect("valid");
        assert_eq!(flags["exact"], Value::Flag(true));
        assert_eq!(flags["stale"], Value::Flag(false));
        assert!(parse_flat_json("not json").is_err());
    }

    #[test]
    fn median_and_p95_use_nearest_rank() {
        let values: Vec<f64> = (1..=20).map(f64::from).collect();
        let (median, p95, min, max) = statistics(values).unwrap();
        assert_eq!((median, p95, min, max), (10.5, 19.0, 1.0, 20.0));
        assert_eq!(statistics(vec![7.0]).unwrap(), (7.0, 7.0, 7.0, 7.0));
    }

    #[test]
    fn dates_are_civil() {
        assert_eq!(today().len(), 10);
    }
}
