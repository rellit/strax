//! The extensions as built by `cargo xtask build-extensions`, run by the
//! extension host: the hex view end to end (GOAL.md, M18). Needs the built
//! folder, named by `STRAX_EXTENSIONS`, so it is ignored by default; the CI
//! builds the extensions and runs it:
//!
//! ```text
//! cargo xtask build-extensions
//! STRAX_EXTENSIONS=$PWD/target/extensions cargo test -p strax-core --test built_extensions -- --ignored
//! ```

use std::path::PathBuf;

use strax_core::extension::{Limits, Part, Place, Role, Runtime, Source, View, find_extensions};

fn extensions() -> PathBuf {
    std::env::var_os("STRAX_EXTENSIONS")
        .map(PathBuf::from)
        .expect("STRAX_EXTENSIONS names the folder of the built extensions")
}

fn hex_view(source: Source) -> View {
    let found = find_extensions(&[extensions()]);
    assert!(found.problems.is_empty(), "{:?}", found.problems);
    let (extension, index) = found.view("hex").expect("an extension offers the hex view");
    assert_eq!(
        extension.manifest.views[index].bytes_per_line,
        Some(16),
        "the hex view can be edited"
    );
    let runtime = Runtime::new().expect("runtime");
    let module = runtime.load(extension).expect("the hex module compiles");
    runtime
        .open(&module, index, source, Limits::default())
        .expect("the hex view opens")
        .with_byte_places()
}

#[test]
#[ignore = "needs extensions built by `cargo xtask build-extensions`, named by STRAX_EXTENSIONS"]
fn the_hex_view_shows_offsets_bytes_and_ascii() {
    let mut bytes = b"Hello, World!\n\0\0".to_vec();
    bytes.extend_from_slice(&[0xff, 0x1b, b'\t', b'z']);
    let mut view = hex_view(Source::from_bytes(bytes));
    assert_eq!(view.line_count().expect("count"), 2);
    let lines = view.lines(0, 10).expect("lines");
    let text: Vec<&str> = lines.iter().map(|line| line.text.trim_end()).collect();
    assert_eq!(
        text,
        [
            "00000000  48 65 6c 6c 6f 2c 20 57  6f 72 6c 64 21 0a 00 00  Hello, World!...",
            "00000010  ff 1b 09 7a                                       ...z",
        ]
    );
    let second = &lines[1].roles;
    assert_eq!(&second[..8], &[Role::Muted; 8], "the offset");
    assert_eq!(&second[10..12], &[Role::Number; 2], "ff");
    assert_eq!(&second[13..15], &[Role::Special; 2], "1b");
    assert_eq!(&second[16..18], &[Role::Keyword; 2], "09");
    assert_eq!(&second[19..21], &[Role::Text; 2], "7a");
}

#[test]
#[ignore = "needs extensions built by `cargo xtask build-extensions`, named by STRAX_EXTENSIONS"]
fn the_hex_view_says_which_byte_each_digit_and_character_shows() {
    let mut view = hex_view(Source::from_bytes(b"AB".to_vec()));
    let lines = view.lines(0, 1).expect("lines");
    let line = &lines[0];
    let column = |place| {
        line.places
            .iter()
            .position(|found| *found == Some(place))
            .expect("the place is in the line")
    };
    let high = column(Place {
        index: 1,
        part: Part::HighNibble,
    });
    assert_eq!(&line.text[high..high + 2], "42");
    let character = column(Place {
        index: 1,
        part: Part::Character,
    });
    assert_eq!(&line.text[character..=character], "B");
    // Where a third byte would go.
    column(Place {
        index: 2,
        part: Part::Character,
    });
}

#[test]
#[ignore = "needs extensions built by `cargo xtask build-extensions`, named by STRAX_EXTENSIONS"]
fn the_hex_view_renders_any_window_of_a_large_file() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("large.bin");
    // 8 MiB where every 16-byte row holds its own number.
    let rows = 8 * 1024 * 1024 / 16;
    let mut bytes = Vec::with_capacity(rows * 16);
    for row in 0..rows as u64 {
        bytes.extend_from_slice(&row.to_be_bytes());
        bytes.extend_from_slice(&[0xab; 8]);
    }
    std::fs::write(&path, &bytes).expect("write");
    let mut view = hex_view(Source::open(&path).expect("open"));
    // Every row, and the empty one where a byte could be appended.
    assert_eq!(view.line_count().expect("count"), rows as u64 + 1);
    let last = rows as u64 - 1;
    let lines = view.lines(last - 1, 60).expect("lines");
    assert_eq!(lines.len(), 3, "only what is there");
    assert_eq!(lines[2].text.trim_end(), "00800000");
    assert!(
        lines[1]
            .text
            .starts_with("007ffff0  00 00 00 00 00 07 ff ff  ab"),
        "{}",
        lines[1].text
    );
    assert!(
        view.lines(rows as u64 + 1, 60)
            .expect("past the end")
            .is_empty()
    );
}

#[test]
#[ignore = "needs extensions built by `cargo xtask build-extensions`, named by STRAX_EXTENSIONS"]
fn an_empty_file_has_one_hex_line_to_write_in() {
    let mut view = hex_view(Source::from_bytes(Vec::new()));
    assert_eq!(view.line_count().expect("count"), 1);
    let lines = view.lines(0, 60).expect("lines");
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].text.trim_end(), "00000000");
}
