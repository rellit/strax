//! `cargo xtask bench-single-instance`: how long a second start of Strax
//! takes until the running instance shows its file. The second process
//! hands the path over and waits until the running instance reports the
//! frame with the tab as presented, so its whole run time is the measure:
//! from starting the process to the tab on screen (goal < 50 ms,
//! CLAUDE.md "Datei öffnen bei laufender Instanz").

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::bench::{
    Folders, binary_path, cpu_description, display_description, git_commit, statistics,
    system_description, today,
};
use crate::workspace_root;

/// How long the first instance may take until it listens.
const READY_TIMEOUT: Duration = Duration::from_secs(30);
/// How long one second start may take before it counts as hung.
const RUN_TIMEOUT: Duration = Duration::from_secs(20);
/// Pause between runs, so the running instance is idle again.
const PAUSE: Duration = Duration::from_millis(300);
const GOAL_MS: f64 = 50.0;

struct Options {
    renderer: String,
    runs: usize,
    build: bool,
}

fn parse(args: &[String]) -> Result<Options, String> {
    let mut options = Options {
        renderer: "software".into(),
        runs: 20,
        build: true,
    };
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .cloned()
                .ok_or_else(|| format!("{arg} needs a value"))
        };
        match arg.as_str() {
            "--renderer" => options.renderer = value()?,
            "--runs" => {
                options.runs = value()?
                    .parse()
                    .ok()
                    .filter(|&runs| runs > 0)
                    .ok_or("--runs needs a positive number")?;
            }
            "--no-build" => options.build = false,
            other => return Err(format!("unknown option {other}")),
        }
    }
    Ok(options)
}

pub fn bench_single_instance(args: &[String]) -> Result<(), String> {
    let options = parse(args)?;
    if options.build {
        let status = Command::new(env!("CARGO"))
            .args(["build", "--release", "--package", "strax-app"])
            .current_dir(workspace_root())
            .status()
            .map_err(|error| format!("cannot run cargo build: {error}"))?;
        if !status.success() {
            return Err("cargo build --release failed".into());
        }
    }
    let binary = binary_path()?;
    let folders = Folders::prepare("bench-single-instance")?;
    let files = write_files(&folders.root, options.runs + 1)?;

    let mut first = start_first(&binary, &options, &folders, &files[0])?;
    let measured = measure(&binary, &folders, &files);
    let _ = first.kill();
    let _ = first.wait();
    let (new_files, open_files) = measured?;

    let report = report(&options, &binary, &new_files, &open_files);
    let path = workspace_root().join(format!(
        "docs/measurements/results-{}-single-instance.md",
        std::env::consts::OS
    ));
    fs::write(&path, report).map_err(|error| format!("{}: {error}", path.display()))?;
    println!("{}", path.display());
    Ok(())
}

/// Small files, one per run, so every second start opens a new tab.
fn write_files(root: &Path, count: usize) -> Result<Vec<PathBuf>, String> {
    let folder = root.join("files");
    fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    (1..=count)
        .map(|number| {
            let file = folder.join(format!("file-{number:03}.txt"));
            let text: String = (1..=40)
                .map(|line| format!("File {number}, line {line}\n"))
                .collect();
            fs::write(&file, text).map_err(|error| format!("{}: {error}", file.display()))?;
            Ok(file)
        })
        .collect()
}

/// Starts the running instance and waits until it listens (it writes the
/// instance file after its first frame).
fn start_first(
    binary: &Path,
    options: &Options,
    folders: &Folders,
    file: &Path,
) -> Result<Child, String> {
    let mut command = Command::new(binary);
    folders.apply(&mut command);
    let mut child = command
        .args(["--renderer", &options.renderer])
        .arg(file)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("cannot start {}: {error}", binary.display()))?;
    let instance_file = folders.data.join("instance");
    let started = Instant::now();
    while !instance_file.exists() {
        if started.elapsed() > READY_TIMEOUT || child.try_wait().ok().flatten().is_some() {
            let _ = child.kill();
            return Err("the first instance did not start listening".into());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    std::thread::sleep(Duration::from_millis(500));
    Ok(child)
}

/// Milliseconds per second start: first with a file that is not open yet
/// (a new tab loads and is drawn), then with one that is (its tab is shown).
fn measure(
    binary: &Path,
    folders: &Folders,
    files: &[PathBuf],
) -> Result<(Vec<f64>, Vec<f64>), String> {
    let mut new_files = Vec::new();
    for (run, file) in files[1..].iter().enumerate() {
        let ms = second_start(binary, folders, file)?;
        eprintln!("new tab {}/{}: {ms:.1} ms", run + 1, files.len() - 1);
        new_files.push(ms);
    }
    let mut open_files = Vec::new();
    for (run, file) in files[1..].iter().rev().enumerate() {
        let ms = second_start(binary, folders, file)?;
        eprintln!("open tab {}/{}: {ms:.1} ms", run + 1, files.len() - 1);
        open_files.push(ms);
    }
    Ok((new_files, open_files))
}

fn second_start(binary: &Path, folders: &Folders, file: &Path) -> Result<f64, String> {
    std::thread::sleep(PAUSE);
    let mut command = Command::new(binary);
    folders.apply(&mut command);
    let started = Instant::now();
    let mut child = command
        .arg(file)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("cannot start {}: {error}", binary.display()))?;
    loop {
        if let Some(status) = child.try_wait().map_err(|error| error.to_string())? {
            let ms = started.elapsed().as_secs_f64() * 1000.0;
            return if status.success() {
                Ok(ms)
            } else {
                Err(format!("second start failed: {status}"))
            };
        }
        if started.elapsed() > RUN_TIMEOUT {
            let _ = child.kill();
            return Err("the second start did not hand its file over".into());
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn report(options: &Options, binary: &Path, new_files: &[f64], open_files: &[f64]) -> String {
    let size = fs::metadata(binary).map(|meta| meta.len()).unwrap_or(0);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "# Zweiter Start bei laufender Instanz: {}\n",
        std::env::consts::OS
    );
    let _ = writeln!(
        out,
        "Erzeugt mit `cargo xtask bench-single-instance --renderer {} --runs {}`.\n",
        options.renderer, options.runs
    );
    let _ = writeln!(
        out,
        "Messmethode: Eine Instanz läuft mit eigenen Ordnern für Einstellungen (unveränderte Vorlage) und Daten (anfangs leer) unter `target/bench-single-instance`; sie zeigt anfangs eine Datei mit 40 Zeilen, jeder Lauf übergibt eine weitere. Gemessen wird die Laufzeit des zweiten Prozesses `strax <Datei>` vom Start bis zum Ende, mit 1-ms-Abfrage. Der zweite Prozess übergibt den Pfad über 127.0.0.1 und wartet, bis die laufende Instanz den Frame mit dem Tab als präsentiert meldet (`OPENED`); seine Laufzeit reicht also vom Prozessstart bis zum sichtbaren Tab. Zwischen den Läufen {} ms Pause.\n",
        PAUSE.as_millis()
    );
    let _ = writeln!(out, "| Angabe | Wert |\n| --- | --- |");
    let rows = [
        ("Datum (UTC)", today()),
        ("System", system_description()),
        ("Prozessor", cpu_description()),
        ("Anzeige", display_description()),
        ("Renderer der Instanz", options.renderer.clone()),
        ("Läufe je Reihe", options.runs.to_string()),
        (
            "Programm",
            format!("{} Bytes, Commit {}", size, git_commit()),
        ),
    ];
    for (name, value) in rows {
        let _ = writeln!(out, "| {name} | {value} |");
    }
    let _ = writeln!(
        out,
        "\n| Reihe | Median | p95 | Min | Max |\n| --- | ---: | ---: | ---: | ---: |"
    );
    let series = [
        ("neue Datei (Tab lädt und wird gezeichnet)", new_files),
        ("schon offene Datei (Tab wird gezeigt)", open_files),
    ];
    for (name, values) in series {
        if let Some((median, p95, min, max)) = statistics(values.to_vec()) {
            let _ = writeln!(
                out,
                "| {name} | {median:.1} | {p95:.1} | {min:.1} | {max:.1} |"
            );
        }
    }
    if let Some((median, p95, _, _)) = statistics(new_files.to_vec()) {
        let verdict = |value: f64| {
            if value < GOAL_MS {
                "erreicht"
            } else {
                "verfehlt"
            }
        };
        let _ = writeln!(
            out,
            "\nZiel „Datei öffnen bei laufender Instanz < 50 ms“ (neue Datei): Median {median:.1} ms – {}; p95 {p95:.1} ms – {}.",
            verdict(median),
            verdict(p95)
        );
    }
    let _ = writeln!(out, "\n<details><summary>Rohdaten (ms je Lauf)</summary>\n");
    for (name, values) in series {
        let values: Vec<String> = values.iter().map(|value| format!("{value:.1}")).collect();
        let _ = writeln!(out, "- {name}: {}", values.join(", "));
    }
    let _ = writeln!(out, "\n</details>");
    out
}
