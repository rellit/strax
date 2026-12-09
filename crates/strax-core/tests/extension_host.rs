//! The extension host with small test modules in WebAssembly text: the
//! limits of API 1 hold whatever a module does (GOAL.md, M18).

use std::fs;
use std::path::Path;

use strax_core::ByteEdits;
use strax_core::extension::{
    Extension, ExtensionError, Limits, MAX_LINES_PER_CALL, Manifest, Part, Place, Role, Runtime,
    Source, View, ViewLine,
};

const MANIFEST: &str = r#"
id = "test"
name = "Test"
version = "0.1.0"
api = 1

[[view]]
id = "test"
name = "Test"
"#;

/// The exports every view module needs, around `body`; `lines` and
/// `render` may be overridden by defining them in `body`.
fn module(body: &str, lines: &str, render: &str) -> Vec<u8> {
    let text = format!(
        r#"(module
            (import "strax" "read" (func $read (param i64 i32 i32) (result i32)))
            (memory (export "memory") 1)
            {body}
            (func (export "strax_view_lines") (param $view i32) (param $size i64) (result i64)
                {lines})
            (func (export "strax_view_render") (param $view i32) (param $size i64)
                (param $first i64) (param $count i32) (result i64)
                {render}))"#
    );
    wat::parse_str(text).expect("valid test module")
}

/// A module whose render returns the `answer` bytes from its data.
fn answering(answer: &[u8]) -> Vec<u8> {
    let data: String = answer.iter().map(|byte| format!("\\{byte:02x}")).collect();
    let body = format!(r#"(data (i32.const 1024) "{data}")"#);
    // Address 1024 in the high half, the length in the low half.
    let render = format!("(i64.const {})", (1024i64 << 32) | answer.len() as i64);
    module(&body, "(i64.const 1)", &render)
}

fn open_with(bytes: &[u8], source: Source, limits: Limits) -> Result<View, ExtensionError> {
    let runtime = Runtime::new().expect("runtime");
    let module = runtime.compile(bytes)?;
    runtime.open(&module, 0, source, limits)
}

fn open(bytes: &[u8], file: &[u8]) -> View {
    open_with(bytes, Source::from_bytes(file.to_vec()), Limits::default()).expect("view opens")
}

fn small_limits() -> Limits {
    Limits {
        fuel: 1_000_000,
        memory: 4 * 1024 * 1024,
    }
}

/// One line: its length, the text, one role byte per character.
fn line(text: &str, roles: &[u8]) -> Vec<u8> {
    let mut bytes = u32::try_from(text.len())
        .expect("short line")
        .to_le_bytes()
        .to_vec();
    bytes.extend_from_slice(text.as_bytes());
    bytes.extend_from_slice(roles);
    bytes
}

#[test]
fn a_view_answers_with_lines_and_roles() {
    let mut answer = line("00 ff", &[2, 2, 0, 5, 5]);
    answer.extend(line("end", &[1, 1, 1]));
    let mut view = open(&answering(&answer), b"");
    assert_eq!(view.line_count().expect("count"), 1);
    let lines = view.lines(0, 2).expect("lines");
    assert_eq!(
        lines,
        vec![
            ViewLine {
                text: "00 ff".into(),
                roles: vec![
                    Role::Number,
                    Role::Number,
                    Role::Text,
                    Role::Special,
                    Role::Special
                ],
                places: Vec::new(),
            },
            ViewLine {
                text: "end".into(),
                roles: vec![Role::Muted; 3],
                places: Vec::new(),
            },
        ]
    );
}

#[test]
fn an_editable_view_answers_with_a_place_per_character() {
    let mut answer = line("7a z", &[0, 0, 0, 0]);
    for code in [(1u16 << 14) | 3, (2 << 14) | 3, 0, (3 << 14) | 3] {
        answer.extend_from_slice(&code.to_le_bytes());
    }
    let mut view = open(&answering(&answer), b"").with_byte_places();
    let lines = view.lines(0, 1).expect("lines");
    let place = |part| Some(Place { index: 3, part });
    assert_eq!(
        lines[0].places,
        [
            place(Part::HighNibble),
            place(Part::LowNibble),
            None,
            place(Part::Character)
        ]
    );
}

#[test]
fn edits_change_the_bytes_a_view_reads() {
    // One line per byte.
    let bytes = module("", "(local.get $size)", "(i64.const 0)");
    let mut view = open(&bytes, &[0; 300]);
    let mut edits = ByteEdits::new(300);
    edits.insert(10, b"abcde");
    edits.delete(0..1);
    view.set_edits(edits);
    assert_eq!(view.len(), 304);
    assert_eq!(view.line_count().expect("count"), 304);
}

#[test]
fn a_view_reads_the_bytes_of_its_file() {
    // The line count is the little-endian i32 at offset 2 of the file.
    let lines = "(drop (call $read (i64.const 2) (i32.const 0) (i32.const 4)))
                 (i64.extend_i32_u (i32.load (i32.const 0)))";
    let bytes = module("", lines, "(i64.const 0)");
    let mut view = open(&bytes, &[9, 9, 7, 1, 0, 0, 9]);
    assert_eq!(view.line_count().expect("count"), 263);
    assert_eq!(view.len(), 7);
}

#[test]
fn the_file_size_comes_with_every_call() {
    let bytes = module("", "(local.get $size)", "(i64.const 0)");
    let mut view = open(&bytes, &[0; 300]);
    assert_eq!(view.line_count().expect("count"), 300);
}

#[test]
fn reading_past_the_end_of_the_file_reads_nothing() {
    let lines = "(i64.extend_i32_u (call $read (i64.const 5) (i32.const 0) (i32.const 64)))";
    let bytes = module("", lines, "(i64.const 0)");
    let mut short = open(&bytes, b"0123456");
    assert_eq!(short.line_count().expect("count"), 2, "two bytes left");
    let mut empty = open(&bytes, b"");
    assert_eq!(empty.line_count().expect("count"), 0);
}

#[test]
fn a_file_on_disk_is_read_where_the_module_asks() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("data.bin");
    fs::write(&path, [0u8, 0, 0, 0, 42, 0, 0, 0]).expect("write");
    let lines = "(drop (call $read (i64.const 4) (i32.const 0) (i32.const 4)))
                 (i64.extend_i32_u (i32.load (i32.const 0)))";
    let bytes = module("", lines, "(i64.const 0)");
    let source = Source::open(&path).expect("open");
    let mut view = open_with(&bytes, source, Limits::default()).expect("view opens");
    assert_eq!(view.line_count().expect("count"), 42);
}

#[test]
fn reading_into_memory_the_module_does_not_have_stops_it() {
    let lines = "(drop (call $read (i64.const 0) (i32.const 65530) (i32.const 64)))
                 (i64.const 0)";
    let bytes = module("", lines, "(i64.const 0)");
    let error = open(&bytes, &[1; 100]).line_count().expect_err("stopped");
    assert!(
        matches!(&error, ExtensionError::Crashed { message } if message.contains("memory it does not have")),
        "{error:?}"
    );
}

#[test]
fn an_endless_loop_runs_out_of_fuel() {
    let lines = "(loop $forever (br $forever)) (i64.const 0)";
    let bytes = module("", lines, "(i64.const 0)");
    let source = Source::from_bytes(Vec::new());
    let mut view = open_with(&bytes, source, small_limits()).expect("view opens");
    let error = view.line_count().expect_err("stopped");
    assert_eq!(error, ExtensionError::OutOfFuel { fuel: 1_000_000 });
}

#[test]
fn every_call_gets_a_fresh_budget() {
    // Each call costs about 600 000 units of 1 000 000.
    let lines = "(local $i i32)
                 (loop $again
                     (local.set $i (i32.add (local.get $i) (i32.const 1)))
                     (br_if $again (i32.lt_u (local.get $i) (i32.const 100000))))
                 (i64.const 1)";
    let bytes = module("", lines, "(i64.const 0)");
    let source = Source::from_bytes(Vec::new());
    let mut view = open_with(&bytes, source, small_limits()).expect("view opens");
    for _ in 0..3 {
        assert_eq!(view.line_count().expect("count"), 1);
    }
}

#[test]
fn reading_costs_fuel_by_the_byte() {
    // Reads 64 KiB twenty times, more than the budget of 1 000 000.
    let lines = "(local $i i32)
                 (loop $again
                     (drop (call $read (i64.const 0) (i32.const 0) (i32.const 65536)))
                     (local.set $i (i32.add (local.get $i) (i32.const 1)))
                     (br_if $again (i32.lt_u (local.get $i) (i32.const 20))))
                 (i64.const 1)";
    let bytes = module("", lines, "(i64.const 0)");
    let source = Source::from_bytes(vec![7; 65536]);
    let mut view = open_with(&bytes, source, small_limits()).expect("view opens");
    let error = view.line_count().expect_err("stopped");
    assert_eq!(error, ExtensionError::OutOfFuel { fuel: 1_000_000 });
}

#[test]
fn growing_memory_past_the_limit_fails_and_a_crash_after_it_says_why() {
    // 4 MiB are 64 pages; asking for 100 more is refused (-1), and the
    // module gives up as a Rust program would.
    let lines = "(if (i32.eq (memory.grow (i32.const 100)) (i32.const -1))
                     (then unreachable))
                 (i64.const 0)";
    let bytes = module("", lines, "(i64.const 0)");
    let source = Source::from_bytes(Vec::new());
    let mut view = open_with(&bytes, source, small_limits()).expect("view opens");
    let error = view.line_count().expect_err("stopped");
    assert_eq!(
        error,
        ExtensionError::OutOfMemory {
            limit: 4 * 1024 * 1024
        }
    );
}

#[test]
fn memory_within_the_limit_can_grow() {
    let lines = "(i64.extend_i32_s (memory.grow (i32.const 10)))";
    let bytes = module("", lines, "(i64.const 0)");
    let source = Source::from_bytes(Vec::new());
    let mut view = open_with(&bytes, source, small_limits()).expect("view opens");
    assert_eq!(
        view.line_count().expect("count"),
        1,
        "the old size in pages"
    );
}

#[test]
fn a_module_that_starts_with_too_much_memory_does_not_open() {
    let text = r#"(module
        (memory (export "memory") 1000)
        (func (export "strax_view_lines") (param i32 i64) (result i64) (i64.const 0))
        (func (export "strax_view_render") (param i32 i64 i64 i32) (result i64) (i64.const 0)))"#;
    let bytes = wat::parse_str(text).expect("valid module");
    let source = Source::from_bytes(Vec::new());
    let error = open_with(&bytes, source, small_limits()).err();
    assert_eq!(
        error,
        Some(ExtensionError::OutOfMemory {
            limit: 4 * 1024 * 1024
        })
    );
}

#[test]
fn a_trap_stops_the_call_with_its_reason() {
    let bytes = module("", "unreachable", "(i64.const 0)");
    let error = open(&bytes, b"").line_count().expect_err("stopped");
    assert!(
        matches!(&error, ExtensionError::Crashed { message } if message.contains("unreachable")),
        "{error:?}"
    );
}

#[test]
fn a_negative_line_count_is_a_broken_answer() {
    let bytes = module("", "(i64.const -1)", "(i64.const 0)");
    let error = open(&bytes, b"").line_count().expect_err("refused");
    assert!(
        matches!(error, ExtensionError::BrokenAnswer { .. }),
        "{error:?}"
    );
}

#[test]
fn an_answer_outside_the_memory_is_broken() {
    // Address 65000, 1000 bytes long: past the one page of memory.
    let render = format!("(i64.const {})", (65_000i64 << 32) | 1000);
    let bytes = module("", "(i64.const 1)", &render);
    let error = open(&bytes, b"").lines(0, 1).expect_err("refused");
    assert_eq!(
        error,
        ExtensionError::BrokenAnswer {
            reason: "an answer outside its memory".into()
        }
    );
}

#[test]
fn an_answer_with_more_lines_than_asked_is_broken() {
    let mut answer = line("a", &[0]);
    answer.extend(line("b", &[0]));
    let error = open(&answering(&answer), b"")
        .lines(0, 1)
        .expect_err("refused");
    assert!(
        matches!(&error, ExtensionError::BrokenAnswer { reason } if reason.contains("more lines")),
        "{error:?}"
    );
}

#[test]
fn a_call_asks_for_at_most_the_line_limit() {
    // Returns no lines, but records the count it was asked for.
    let render = "(i32.store (i32.const 0) (local.get $count)) (i64.const 0)";
    let lines = "(i64.extend_i32_u (i32.load (i32.const 0)))";
    let bytes = module("", lines, render);
    let mut view = open(&bytes, b"");
    assert!(view.lines(0, u32::MAX).expect("lines").is_empty());
    assert_eq!(
        view.line_count().expect("count"),
        u64::from(MAX_LINES_PER_CALL)
    );
}

#[test]
fn a_module_asking_for_other_functions_is_refused() {
    let text = r#"(module
        (import "wasi_snapshot_preview1" "fd_write" (func (param i32 i32 i32 i32) (result i32)))
        (memory (export "memory") 1))"#;
    let bytes = wat::parse_str(text).expect("valid module");
    let runtime = Runtime::new().expect("runtime");
    let error = runtime.compile(&bytes).err();
    assert_eq!(
        error,
        Some(ExtensionError::Import {
            name: "wasi_snapshot_preview1.fd_write".into()
        })
    );
}

#[test]
fn a_module_without_the_view_functions_does_not_open() {
    let bytes = wat::parse_str(r#"(module (memory (export "memory") 1))"#).expect("module");
    let error = open_with(&bytes, Source::from_bytes(Vec::new()), Limits::default()).err();
    assert!(
        matches!(&error, Some(ExtensionError::Module { message }) if message.contains("strax_view_lines")),
        "{error:?}"
    );
}

#[test]
fn bytes_that_are_no_webassembly_are_refused() {
    let runtime = Runtime::new().expect("runtime");
    let error = runtime.compile(b"not wasm").err();
    assert!(
        matches!(error, Some(ExtensionError::Module { .. })),
        "{error:?}"
    );
}

#[test]
fn an_extension_folder_is_loaded_from_disk() {
    let dir = tempfile::tempdir().expect("temp dir");
    let folder = dir.path().join("test");
    fs::create_dir_all(&folder).expect("folder");
    fs::write(folder.join("extension.toml"), MANIFEST).expect("manifest");
    fs::write(folder.join("extension.wasm"), answering(&line("x", &[0]))).expect("module");
    let extension = Extension::read(&folder).expect("manifest");
    assert_eq!(
        extension.manifest,
        Manifest::parse(MANIFEST, Path::new("test")).expect("manifest")
    );
    let runtime = Runtime::new().expect("runtime");
    let module = runtime.load(&extension).expect("module");
    let mut view = runtime
        .open(
            &module,
            0,
            Source::from_bytes(Vec::new()),
            Limits::default(),
        )
        .expect("view opens");
    assert_eq!(view.lines(0, 1).expect("lines")[0].text, "x");
}

#[test]
fn a_missing_module_names_its_path() {
    let dir = tempfile::tempdir().expect("temp dir");
    fs::write(dir.path().join("extension.toml"), MANIFEST).expect("manifest");
    let extension = Extension::read(dir.path()).expect("manifest");
    let runtime = Runtime::new().expect("runtime");
    let error = runtime.load(&extension).err().expect("no module");
    assert!(error.to_string().contains("extension.wasm"), "{error}");
}
