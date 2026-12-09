//! Times the hex extension in the extension host (GOAL.md, M18): setting
//! up the runtime, compiling the module, opening the view on a file, and
//! rendering screens of 60 lines, jumping through the file and scrolling
//! three lines at a time; and how long an endless loop runs until the
//! default budget of a call stops it.
//!
//! ```text
//! cargo xtask build-extensions
//! cargo xtask gen-testdata
//! STRAX_EXTENSIONS=$PWD/target/extensions cargo run --release -p strax-core \
//!     --example extension_bench -- testdata/generated/log-100mb.log
//! ```

use std::path::PathBuf;
use std::time::{Duration, Instant};

use strax_core::extension::{Limits, Runtime, Source, find_extensions};

/// Lines of one screen.
const SCREEN: u32 = 60;
/// Screens rendered for each of the two ways of moving.
const STEPS: usize = 500;

fn main() {
    let file = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .expect("usage: extension_bench FILE");
    let roots = vec![
        std::env::var_os("STRAX_EXTENSIONS")
            .map(PathBuf::from)
            .expect("STRAX_EXTENSIONS names the folder of the built extensions"),
    ];

    let start = Instant::now();
    let found = find_extensions(&roots);
    let (extension, index) = found.view("hex").expect("an extension offers the hex view");
    let find = start.elapsed();

    let start = Instant::now();
    let runtime = Runtime::new().expect("runtime");
    let setup = start.elapsed();

    let start = Instant::now();
    let module = runtime.load(extension).expect("module");
    let compile = start.elapsed();

    let start = Instant::now();
    let source = Source::open(&file).expect("file");
    let size = source.len();
    let mut view = runtime
        .open(&module, index, source, Limits::default())
        .expect("view");
    let lines = view.line_count().expect("count");
    let open = start.elapsed();

    let start = Instant::now();
    view.lines(0, SCREEN).expect("first screen");
    let first_screen = start.elapsed();

    // Jumps to spread-out places, as dragging the scroll bar does; a fixed
    // linear congruential sequence, so runs are comparable.
    let mut state: u64 = 0x2545_f491_4f6c_dd1d;
    let jumps = time(|| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let first = (state >> 11) % lines.max(1);
        view.lines(first, SCREEN).expect("screen");
    });
    let mut top = lines / 2;
    let scrolls = time(|| {
        top += 3;
        view.lines(top, SCREEN).expect("screen");
    });

    let endless = endless_loop(&runtime);

    println!("file: {} ({size} bytes, {lines} lines)", file.display());
    println!("| Schritt | Zeit |");
    println!("| --- | ---: |");
    println!("| Extensions suchen (`find_extensions`) | {} |", ms(find));
    println!("| Laufzeit anlegen (`Runtime::new`) | {} |", ms(setup));
    println!("| Modul übersetzen (Winch) | {} |", ms(compile));
    println!("| Ansicht öffnen und Zeilen zählen | {} |", ms(open));
    println!(
        "| erster Bildschirm ({SCREEN} Zeilen) | {} |",
        ms(first_screen)
    );
    println!();
    println!("| {STEPS} Bildschirme à {SCREEN} Zeilen | Median | p95 | Max |");
    println!("| --- | ---: | ---: | ---: |");
    println!("| springen (zufällige Stelle) | {} |", summary(jumps));
    println!("| scrollen (3 Zeilen weiter) | {} |", summary(scrolls));
    println!();
    println!(
        "Endlosschleife bis zum Ende des Budgets ({} Einheiten): {}",
        Limits::default().fuel,
        ms(endless)
    );
}

/// The time a call that never returns runs until its budget is used up.
fn endless_loop(runtime: &Runtime) -> Duration {
    let text = r#"(module
        (memory (export "memory") 1)
        (func (export "strax_view_lines") (param i32 i64) (result i64)
            (loop $forever (br $forever)) (i64.const 0))
        (func (export "strax_view_render") (param i32 i64 i64 i32) (result i64)
            (i64.const 0)))"#;
    let bytes = wat::parse_str(text).expect("valid module");
    let module = runtime.compile(&bytes).expect("module");
    let mut view = runtime
        .open(
            &module,
            0,
            Source::from_bytes(Vec::new()),
            Limits::default(),
        )
        .expect("view");
    let start = Instant::now();
    view.line_count().expect_err("stopped by the budget");
    start.elapsed()
}

fn time(mut step: impl FnMut()) -> Vec<Duration> {
    (0..STEPS)
        .map(|_| {
            let start = Instant::now();
            step();
            start.elapsed()
        })
        .collect()
}

fn summary(mut times: Vec<Duration>) -> String {
    times.sort();
    let at = |fraction: f64| times[((times.len() - 1) as f64 * fraction).round() as usize];
    format!(
        "{} | {} | {}",
        ms(at(0.5)),
        ms(at(0.95)),
        ms(times[times.len() - 1])
    )
}

fn ms(duration: Duration) -> String {
    format!("{:.3} ms", duration.as_secs_f64() * 1000.0)
}
