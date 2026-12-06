//! The extension thread with test extensions in WebAssembly text: views
//! open, render, stop and are not found without blocking anyone.

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use strax_app::extension_thread::{Bytes, ExtensionThread, Report, Request};
use strax_core::ByteEdits;
use strax_core::extension::Limits;

/// A view that has one line per byte; line `n` is the decimal digit
/// `n % 10`, so a line tells where it came from. `render` records how
/// often it was called at address 0.
const COUNTING: &str = r#"(module
    (import "strax" "read" (func $read (param i64 i32 i32) (result i32)))
    (memory (export "memory") 1)
    (func (export "strax_view_lines") (param $view i32) (param $size i64) (result i64)
        (local.get $size))
    (func (export "strax_view_render") (param $view i32) (param $size i64)
        (param $first i64) (param $count i32) (result i64)
        (local $i i32) (local $at i32) (local $end i64)
        (i32.store (i32.const 0) (i32.add (i32.load (i32.const 0)) (i32.const 1)))
        (local.set $end (i64.add (local.get $first) (i64.extend_i32_u (local.get $count))))
        (if (i64.gt_u (local.get $end) (local.get $size)) (then (local.set $end (local.get $size))))
        (local.set $at (i32.const 1024))
        (block $done
            (loop $line
                (br_if $done (i64.ge_u (local.get $first) (local.get $end)))
                ;; length 1, the digit, role 2 (number)
                (i32.store (local.get $at) (i32.const 1))
                (i32.store8 (i32.add (local.get $at) (i32.const 4))
                    (i32.add (i32.const 48) (i32.wrap_i64 (i64.rem_u (local.get $first) (i64.const 10)))))
                (i32.store8 (i32.add (local.get $at) (i32.const 5)) (i32.const 2))
                (local.set $at (i32.add (local.get $at) (i32.const 6)))
                (local.set $first (i64.add (local.get $first) (i64.const 1)))
                (br $line)))
        (i64.or (i64.shl (i64.const 1024) (i64.const 32))
                (i64.extend_i32_u (i32.sub (local.get $at) (i32.const 1024))))))"#;

/// A view whose rendering never ends.
const LOOPING: &str = r#"(module
    (memory (export "memory") 1)
    (func (export "strax_view_lines") (param i32 i64) (result i64) (i64.const 100))
    (func (export "strax_view_render") (param i32 i64 i64 i32) (result i64)
        (loop $forever (br $forever)) (i64.const 0)))"#;

fn write_extension(root: &Path, id: &str, view: &str, module: &str) {
    write_extension_with(root, id, view, module, "");
}

/// An extension whose view has `extra` lines in its manifest table.
fn write_extension_with(root: &Path, id: &str, view: &str, module: &str, extra: &str) {
    let folder = root.join(id);
    fs::create_dir_all(&folder).expect("folder");
    let manifest = format!(
        "id = \"{id}\"\nname = \"{id}\"\nversion = \"1\"\napi = 1\n\n[[view]]\nid = \"{view}\"\nname = \"Test {view}\"\n{extra}"
    );
    fs::write(folder.join("extension.toml"), manifest).expect("manifest");
    let bytes = wat::parse_str(module).expect("valid module");
    fs::write(folder.join("extension.wasm"), bytes).expect("module");
}

struct Running {
    thread: ExtensionThread,
    reports: mpsc::Receiver<Report>,
    _root: tempfile::TempDir,
}

fn start() -> Running {
    let root = tempfile::tempdir().expect("temp dir");
    write_extension(root.path(), "counting", "count", COUNTING);
    write_extension(root.path(), "looping", "loop", LOOPING);
    write_extension_with(
        root.path(),
        "editable",
        "edit",
        COUNTING,
        "bytes_per_line = 4\n",
    );
    let (sender, reports) = mpsc::channel();
    let limits = Limits {
        fuel: 1_000_000,
        ..Limits::default()
    };
    let thread = ExtensionThread::start(vec![root.path().to_path_buf()], limits, move |report| {
        sender.send(report).is_ok()
    })
    .expect("thread starts");
    Running {
        thread,
        reports,
        _root: root,
    }
}

impl Running {
    fn next(&self) -> Report {
        self.reports
            .recv_timeout(Duration::from_secs(10))
            .expect("a report")
    }

    fn open(&self, key: u64, view: &str, bytes: &[u8]) {
        let bytes = Bytes::Memory(Arc::from(bytes));
        assert!(self.thread.send(Request::Open {
            key,
            view: view.into(),
            bytes,
        }));
    }
}

fn texts(report: &Report) -> (u64, Vec<String>) {
    match report {
        Report::Lines { first, lines, .. } => {
            (*first, lines.iter().map(|line| line.text.clone()).collect())
        }
        other => panic!("expected lines, got {other:?}"),
    }
}

#[test]
fn an_opened_view_reports_its_name_and_size() {
    let running = start();
    running.open(1, "count", &[0; 25]);
    match running.next() {
        Report::Opened {
            key,
            name,
            lines,
            len,
            ..
        } => {
            assert_eq!((key, name.as_str(), lines, len), (1, "Test count", 25, 25));
        }
        other => panic!("expected the view to open, got {other:?}"),
    }
}

#[test]
fn lines_come_from_where_they_were_asked() {
    let running = start();
    running.open(1, "count", &[0; 25]);
    running.next();
    running.thread.send(Request::Lines {
        key: 1,
        first: 21,
        count: 10,
    });
    assert_eq!(
        texts(&running.next()),
        (21, vec!["1".into(), "2".into(), "3".into(), "4".into()])
    );
}

#[test]
fn the_newest_request_for_lines_is_answered_last() {
    let running = start();
    running.open(1, "count", &[0; 1000]);
    for first in [10, 20, 30] {
        running.thread.send(Request::Lines {
            key: 1,
            first,
            count: 2,
        });
    }
    // Requests that arrive together come as one answer, others one by
    // one; either way the newest is answered last.
    let mut last = None;
    while let Ok(report) = running.reports.recv_timeout(Duration::from_millis(300)) {
        if matches!(report, Report::Lines { .. }) {
            last = Some(report);
        }
    }
    assert_eq!(
        texts(&last.expect("lines")),
        (30, vec!["0".into(), "1".into()])
    );
}

#[test]
fn a_view_that_never_ends_stops_and_is_closed() {
    let running = start();
    running.open(7, "loop", b"");
    assert!(matches!(running.next(), Report::Opened { key: 7, .. }));
    running.thread.send(Request::Lines {
        key: 7,
        first: 0,
        count: 10,
    });
    match running.next() {
        Report::Failed { key, message } => {
            assert_eq!(key, 7);
            assert!(message.contains("Test loop view stopped"), "{message}");
            assert!(message.contains("computing budget"), "{message}");
        }
        other => panic!("expected the view to stop, got {other:?}"),
    }
    // Closed: asking again gives nothing, and others still work.
    running.thread.send(Request::Lines {
        key: 7,
        first: 0,
        count: 10,
    });
    running.open(8, "count", &[0; 3]);
    assert!(matches!(running.next(), Report::Opened { key: 8, .. }));
}

#[test]
fn a_missing_view_names_the_folders_looked_in() {
    let running = start();
    running.open(1, "hex", b"");
    match running.next() {
        Report::Failed { message, .. } => {
            assert!(
                message.starts_with("No extension offers a hex view"),
                "{message}"
            );
            assert!(
                message.contains(&*running._root.path().to_string_lossy()),
                "{message}"
            );
        }
        other => panic!("expected no view, got {other:?}"),
    }
}

#[test]
fn a_view_of_a_file_reads_it_from_disk() {
    let running = start();
    let file = running._root.path().join("data.bin");
    fs::write(&file, [0u8; 12]).expect("write");
    running.thread.send(Request::Open {
        key: 3,
        view: "count".into(),
        bytes: Bytes::File(file.clone()),
    });
    assert!(matches!(running.next(), Report::Opened { lines: 12, .. }));
    fs::remove_file(&file).expect("remove");
    running.thread.send(Request::Open {
        key: 4,
        view: "count".into(),
        bytes: Bytes::File(file),
    });
    match running.next() {
        Report::Failed { message, .. } => assert!(message.contains("data.bin"), "{message}"),
        other => panic!("expected a missing file, got {other:?}"),
    }
}

#[test]
fn a_dropped_view_handle_closes_its_view() {
    let running = start();
    let handle = running
        .thread
        .open(5, "count", Bytes::Memory(Arc::from(&[0u8; 50][..])));
    assert_eq!(handle.key(), 5);
    assert!(matches!(running.next(), Report::Opened { key: 5, .. }));
    assert!(handle.lines(0, 10));
    assert!(matches!(running.next(), Report::Lines { key: 5, .. }));
    drop(handle);
    running.thread.send(Request::Lines {
        key: 5,
        first: 0,
        count: 10,
    });
    running.open(6, "count", &[0; 3]);
    assert!(matches!(running.next(), Report::Opened { key: 6, .. }));
    assert!(
        running
            .reports
            .recv_timeout(Duration::from_millis(300))
            .is_err(),
        "no lines of a closed view"
    );
}

#[test]
fn a_view_of_unsaved_text_shows_what_saving_would_write() {
    let running = start();
    let mut document = strax_core::Document::from_bytes_with_encoding(
        b"caf\xe9",
        strax_core::TextEncoding::Legacy(strax_core::encoding_rs::WINDOWS_1252),
    );
    document.apply(strax_core::Command::InsertText("!".into()));
    running.thread.send(Request::Open {
        key: 9,
        view: "count".into(),
        bytes: Bytes::Text(document.save_snapshot()),
    });
    // "!café" in windows-1252: five bytes, where UTF-8 would have six.
    assert!(matches!(
        running.next(),
        Report::Opened {
            lines: 5,
            len: 5,
            ..
        }
    ));
}

#[test]
fn an_editable_view_says_how_many_bytes_a_line_shows_and_shares_its_bytes() {
    let running = start();
    let bytes: Arc<[u8]> = Arc::from(&b"0123456789"[..]);
    running.thread.send(Request::Open {
        key: 3,
        view: "edit".into(),
        bytes: Bytes::Memory(Arc::clone(&bytes)),
    });
    match running.next() {
        Report::Opened {
            bytes_per_line,
            memory,
            ..
        } => {
            assert_eq!(bytes_per_line, Some(4));
            let memory = memory.expect("the bytes in memory");
            assert!(Arc::ptr_eq(&memory, &bytes), "shared, not copied");
        }
        other => panic!("expected the view to open, got {other:?}"),
    }
}

#[test]
fn a_view_that_only_shows_has_no_bytes_per_line() {
    let running = start();
    running.open(4, "count", b"abc");
    assert!(matches!(
        running.next(),
        Report::Opened {
            bytes_per_line: None,
            ..
        }
    ));
}

#[test]
fn edits_change_the_size_of_a_view_and_the_lines_it_shows() {
    let running = start();
    running.open(5, "count", b"abc");
    assert!(matches!(running.next(), Report::Opened { lines: 3, .. }));
    let mut edits = ByteEdits::new(3);
    edits.insert(3, b"defg");
    assert!(running.thread.send(Request::Edits { key: 5, edits }));
    assert!(matches!(
        running.next(),
        Report::Changed {
            key: 5,
            lines: 7,
            len: 7
        }
    ));
    assert!(running.thread.send(Request::Lines {
        key: 5,
        first: 5,
        count: 10
    }));
    let (first, lines) = texts(&running.next());
    assert_eq!((first, lines), (5, vec!["5".to_owned(), "6".to_owned()]));
}
