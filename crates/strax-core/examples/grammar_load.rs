//! What loading a WebAssembly grammar costs, per grammar and each in a fresh
//! process, written as a Markdown table (German, like the other measurement
//! files):
//!
//! ```text
//! cargo xtask build-grammars
//! cargo run --release -p strax-core --example grammar_load -- target/grammars
//! ```
//!
//! Measured with tree-sitter's API directly: creating the wasmtime engine,
//! creating a store, compiling the grammar's WebAssembly, and the growth of
//! the resident set (Linux only) for engine and first store, for loading the
//! grammar, and for running it in a further store (what a second syntax
//! thread, or a check with `Grammars::load`, would add). Measured through
//! `Grammars::load`: everything the first document of the language pays,
//! i.e. engine, store, WebAssembly and compiling the queries. Medians of 5
//! processes. Results: `docs/measurements/results-linux-syntax.md`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use strax_core::Grammars;
use tree_sitter::wasmtime::{Config, Engine, Strategy};
use tree_sitter::{Parser, WasmStore};

const RUNS: usize = 5;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [mode, folder, id] if mode == "--wasm" => wasm_child(Path::new(folder), id),
        [mode, folder, id] if mode == "--load" => load_child(Path::new(folder), id),
        [folder] => println!("{}", table(Path::new(folder))),
        _ => eprintln!("usage: grammar_load <grammar folder>"),
    }
}

fn table(folder: &Path) -> String {
    let grammars = Grammars::new(vec![folder.to_path_buf()]);
    let mut out = String::from(
        "| Grammatik | grammar.wasm (Bytes) | Wasm übersetzen (ms) | erstes Laden gesamt (ms) \
         | Speicher Laden (MB) | Speicher je Parser-Store (MB) |\n\
         | --- | ---: | ---: | ---: | ---: | ---: |\n",
    );
    let (mut engines, mut stores, mut fixed) = (Vec::new(), Vec::new(), Vec::new());
    for id in grammars.ids() {
        let folder_arg = folder.to_string_lossy();
        let (mut wasm, mut loaded, mut copies) = (Vec::new(), Vec::new(), Vec::new());
        for _ in 0..RUNS {
            let line = child(&["--wasm", &folder_arg, &id]);
            let times: Vec<f64> = line
                .split_whitespace()
                .map(|value| value.parse().expect("child prints milliseconds"))
                .collect();
            engines.push(times[0]);
            stores.push(times[1]);
            wasm.push(times[2]);
            fixed.push(times[3]);
            loaded.push(times[4]);
            copies.push(times[5]);
        }
        let load: Vec<f64> = (0..RUNS)
            .map(|_| {
                child(&["--load", &folder_arg, &id])
                    .parse()
                    .expect("child prints milliseconds")
            })
            .collect();
        let size = fs::metadata(folder.join(&id).join("grammar.wasm")).map_or(0, |m| m.len());
        out += &format!(
            "| {id} | {size} | {:.1} | {:.1} | {:.1} | {:.1} |\n",
            median(wasm),
            median(load),
            median(loaded),
            median(copies)
        );
    }
    out += &format!(
        "\nEngine erzeugen: {:.2} ms, Store erzeugen: {:.2} ms, Speicher für Engine und \
         ersten Store: {:.1} MB (Median über alle {} Prozesse).\n",
        median(engines.clone()),
        median(stores),
        median(fixed),
        engines.len()
    );
    out
}

/// Engine, store and WebAssembly compile time, with tree-sitter's API, and
/// the resident-set growth of engine and store, of loading, and of a
/// further store running the grammar.
fn wasm_child(folder: &Path, id: &str) {
    let dir = folder.join(id);
    let bytes = fs::read(dir.join("grammar.wasm")).expect("grammar.wasm");
    let manifest = fs::read_to_string(dir.join("grammar.toml")).expect("grammar.toml");
    let name = manifest
        .lines()
        .find_map(|line| line.strip_prefix("symbol = \"tree_sitter_"))
        .and_then(|rest| rest.strip_suffix('"'))
        .expect("symbol in grammar.toml");
    let start = resident_megabytes();
    // The same compiler as the engine in strax-core (syntax/folder.rs).
    let (engine, t_engine) = timed(|| {
        let mut config = Config::new();
        config.strategy(Strategy::Winch);
        Engine::new(&config).expect("engine")
    });
    let (mut store, t_store) = timed(|| WasmStore::new(&engine).expect("store"));
    let with_store = resident_megabytes();
    let (language, t_wasm) = timed(|| store.load_language(name, &bytes).expect("loads"));
    drop(store);
    let loaded = resident_megabytes();
    let mut parser = Parser::new();
    parser
        .set_wasm_store(WasmStore::new(&engine).expect("store"))
        .expect("store fits the parser");
    parser
        .set_language(&language)
        .expect("language fits the parser");
    // Parsing instantiates the grammar in the parser's store.
    let tree = parser.parse("x", None);
    let running = resident_megabytes();
    drop(tree);
    println!(
        "{} {} {} {:.1} {:.1} {:.1}",
        ms(t_engine),
        ms(t_store),
        ms(t_wasm),
        with_store - start,
        loaded - with_store,
        running - loaded
    );
}

/// Resident set of this process in MB; 0 where `/proc` is missing.
fn resident_megabytes() -> f64 {
    let status = fs::read_to_string("/proc/self/status").unwrap_or_default();
    let kilobytes = status
        .lines()
        .find_map(|line| line.strip_prefix("VmRSS:"))
        .and_then(|value| {
            value
                .trim()
                .trim_end_matches("kB")
                .trim()
                .parse::<f64>()
                .ok()
        })
        .unwrap_or(0.0);
    kilobytes / 1024.0
}

/// The whole first load through the registry.
fn load_child(folder: &Path, id: &str) {
    let grammars = Grammars::new(vec![PathBuf::from(folder)]);
    let (result, duration) = timed(|| grammars.load(id));
    result.expect("grammar loads");
    println!("{}", ms(duration));
}

fn child(args: &[&str]) -> String {
    let output = Command::new(std::env::current_exe().expect("own path"))
        .args(args)
        .output()
        .expect("child runs");
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

fn timed<T>(work: impl FnOnce() -> T) -> (T, Duration) {
    let start = Instant::now();
    let result = work();
    (result, start.elapsed())
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

fn ms(duration: Duration) -> String {
    format!("{:.3}", duration.as_secs_f64() * 1000.0)
}
