//! Encodings: reopening with another one, saving with another one, and
//! files with bytes that are invalid in their encoding.

use std::fs;
use std::path::{Path, PathBuf};

use strax_core::encoding_rs::{SHIFT_JIS, WINDOWS_1252};
use strax_core::{Command, Document, EncodingOrigin, Loaded, SaveError, TextEncoding};
use strax_testdata::{Fixture, small_fixtures};

fn fixture(name: &str) -> Fixture {
    small_fixtures()
        .into_iter()
        .find(|fixture| fixture.file_name == name)
        .unwrap_or_else(|| panic!("no fixture {name}"))
}

fn write(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, bytes).unwrap();
    path
}

fn open(path: &Path) -> Document {
    match Document::open(path).unwrap() {
        Loaded::Text(document) => document,
        Loaded::Binary { .. } => panic!("{} detected as binary", path.display()),
    }
}

#[test]
fn reopening_with_utf8_and_back_with_windows_1252_restores_the_text() {
    let dir = tempfile::tempdir().unwrap();
    let original = fixture("windows-1252.txt").bytes;
    let path = write(dir.path(), "de.txt", &original);
    let document = open(&path);
    let text = document.contents();

    let as_utf8 = Document::open_with_encoding(&path, TextEncoding::Utf8).unwrap();
    assert_eq!(as_utf8.encoding().encoding, TextEncoding::Utf8);
    assert_eq!(as_utf8.encoding().origin, EncodingOrigin::Chosen);
    assert!(as_utf8.had_decode_errors());
    assert!(as_utf8.contents().contains('\u{FFFD}'));
    assert_eq!(as_utf8.path(), Some(path.as_path()));

    let back = Document::open_with_encoding(&path, TextEncoding::Legacy(WINDOWS_1252)).unwrap();
    assert!(!back.had_decode_errors());
    assert_eq!(back.contents(), text);
    assert_eq!(
        fs::read(&path).unwrap(),
        original,
        "the file stays unchanged"
    );
}

#[test]
fn reopening_keeps_a_byte_order_mark_out_of_the_text() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(dir.path(), "bom.txt", b"\xEF\xBB\xBFabc");
    let document = Document::open_with_encoding(&path, TextEncoding::Utf8).unwrap();
    assert_eq!(document.contents(), "abc");
    assert!(document.encoding().bom);
}

#[test]
fn saving_with_utf16_le_writes_a_bom_and_the_reference_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(dir.path(), "a.txt", "Größe ✓\n".as_bytes());
    let mut document = open(&path);
    document
        .set_encoding(TextEncoding::Utf16Le, true)
        .expect("UTF-16 represents every character");
    assert!(document.is_dirty());
    document.save().unwrap();

    let reference: &[u8] = &[
        0xFF, 0xFE, // BOM
        b'G', 0, b'r', 0, 0xF6, 0, b'\xDF', 0, b'e', 0, b' ', 0, 0x13, 0x27, b'\n', 0,
    ];
    assert_eq!(fs::read(&path).unwrap(), reference);
}

#[test]
fn saving_with_another_encoding_can_be_undone() {
    let mut document = match Document::from_bytes(&fixture("windows-1252.txt").bytes) {
        Loaded::Text(document) => document,
        Loaded::Binary { .. } => panic!(),
    };
    let before = document.encoding();
    document.set_encoding(TextEncoding::Utf8, false).unwrap();
    assert_eq!(document.encoding().encoding, TextEncoding::Utf8);
    assert_eq!(document.encoding().origin, EncodingOrigin::Chosen);
    assert!(document.is_dirty());

    assert!(document.apply(Command::Undo));
    assert_eq!(document.encoding(), before);
    assert!(!document.is_dirty());
    assert!(document.apply(Command::Redo));
    assert_eq!(document.encoding().encoding, TextEncoding::Utf8);
}

#[test]
fn a_check_mark_cannot_become_windows_1252() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(dir.path(), "a.txt", "erste Zeile\nOK ✓ fertig\n".as_bytes());
    let original = fs::read(&path).unwrap();
    let mut document = open(&path);

    let error = document
        .set_encoding(TextEncoding::Legacy(WINDOWS_1252), false)
        .unwrap_err();
    assert_eq!((error.line, error.column, error.ch), (2, 4, '✓'));
    assert!(error.to_string().contains("line 2, column 4"), "{error}");
    assert_eq!(document.encoding().encoding, TextEncoding::Utf8);
    assert!(!document.is_dirty(), "a refused conversion changes nothing");
    document.save().unwrap();
    assert_eq!(fs::read(&path).unwrap(), original, "nothing is written");
}

#[test]
fn invalid_bytes_require_confirmation_before_saving() {
    let dir = tempfile::tempdir().unwrap();
    // A UTF-8 BOM promises UTF-8, but 0xFF is never valid there.
    let path = write(dir.path(), "broken.txt", b"\xEF\xBB\xBFab\xFFc");
    let original = fs::read(&path).unwrap();
    let mut document = open(&path);
    assert!(document.had_decode_errors());
    assert_eq!(document.contents(), "ab\u{FFFD}c");

    match document.save() {
        Err(SaveError::LossyDecode { encoding }) => assert_eq!(encoding, "UTF-8"),
        other => panic!("expected a refusal, got {other:?}"),
    }
    assert_eq!(fs::read(&path).unwrap(), original, "nothing is written");

    document.allow_lossy_save();
    document.save().unwrap();
    assert_eq!(fs::read(&path).unwrap(), "\u{FEFF}ab\u{FFFD}c".as_bytes());
    assert!(
        !document.had_decode_errors(),
        "the file now matches the text"
    );
}

#[test]
fn the_encoding_list_starts_with_unicode_and_names_round_trip() {
    let all = TextEncoding::all();
    assert_eq!(
        &all[..3],
        &[
            TextEncoding::Utf8,
            TextEncoding::Utf16Le,
            TextEncoding::Utf16Be
        ]
    );
    assert!(all.contains(&TextEncoding::Legacy(SHIFT_JIS)));
    assert!(all.len() > 30, "every encoding encoding_rs knows");
    for encoding in all {
        assert_eq!(TextEncoding::from_name(encoding.name()), Some(encoding));
    }
    assert_eq!(
        TextEncoding::from_name("latin1"),
        Some(TextEncoding::Legacy(WINDOWS_1252))
    );
}

/// What the heuristic costs when opening a legacy file (release build):
/// `cargo test --release -p strax-core --test encodings -- --ignored --nocapture`
#[test]
#[ignore = "measurement; run in release mode"]
fn guessing_the_encoding_of_a_large_legacy_file_is_fast() {
    let sample = fixture("windows-1252.txt").bytes;
    for size in [100 * 1024, 4 * 1024 * 1024] {
        let mut bytes = Vec::new();
        while bytes.len() < size {
            bytes.extend_from_slice(&sample);
        }
        bytes.truncate(size);
        let mut timings = Vec::new();
        for _ in 0..21 {
            let start = std::time::Instant::now();
            let detection = strax_core::detect(&bytes);
            timings.push(start.elapsed());
            assert!(matches!(
                detection,
                strax_core::Detection::Text(info) if info.origin == EncodingOrigin::Guessed
            ));
        }
        timings.sort();
        eprintln!(
            "detect on {size} bytes (heuristic over at most the first MiB): median {:?}, min {:?}, max {:?}",
            timings[timings.len() / 2],
            timings[0],
            timings[timings.len() - 1]
        );
    }
}

#[test]
fn a_save_snapshot_gives_the_bytes_saving_would_write() {
    let mut document =
        Document::from_bytes_with_encoding(b"caf\xe9\r\n", TextEncoding::Legacy(WINDOWS_1252));
    document.apply(Command::InsertText("Le ".into()));
    let snapshot = document.save_snapshot();
    assert_eq!(snapshot.to_bytes().expect("bytes"), b"Le caf\xe9\r\n");
    assert_eq!(
        snapshot.to_bytes().expect("bytes"),
        document.to_bytes().expect("bytes")
    );
}

#[test]
fn a_save_snapshot_keeps_the_text_of_its_moment() {
    let mut document = Document::from_bytes_with_encoding(b"one", TextEncoding::Utf8);
    let snapshot = document.save_snapshot();
    document.apply(Command::InsertText("zero ".into()));
    assert_eq!(snapshot.to_bytes().expect("bytes"), b"one");
}

#[test]
fn a_save_snapshot_names_a_character_its_encoding_cannot_hold() {
    let mut document =
        Document::from_bytes_with_encoding(b"ab\ncd", TextEncoding::Legacy(WINDOWS_1252));
    document.set_selections(vec![strax_core::Selection::cursor(4)]);
    document.apply(Command::InsertText("\u{2713}".into()));
    match document.save_snapshot().to_bytes() {
        Err(SaveError::Unmappable(unmappable)) => {
            assert_eq!((unmappable.line, unmappable.column), (2, 2));
        }
        other => panic!("expected an unmappable character, got {other:?}"),
    }
}

#[test]
fn bytes_edited_as_hex_replace_the_text_as_one_undo_step() {
    let mut document =
        Document::from_bytes_with_encoding(b"caf\xe9", TextEncoding::Legacy(WINDOWS_1252));
    assert!(document.replace_with_bytes(b"Caf\xe9!"));
    assert_eq!(document.contents(), "Café!");
    assert!(document.is_dirty());
    document.apply(Command::Undo);
    assert_eq!(document.contents(), "café");
    assert!(!document.is_dirty());
}

#[test]
fn edited_bytes_invalid_in_the_encoding_leave_the_text_as_it_was() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(dir.path(), "a.txt", b"abc");
    let mut document = open(&path);
    assert!(!document.replace_with_bytes(b"a\xffc"));
    assert_eq!(document.contents(), "abc");
    assert!(!document.is_dirty());
}

#[test]
fn edited_bytes_keep_a_byte_order_mark_only_while_it_is_there() {
    let mut document = Document::from_bytes_with_encoding(b"\xef\xbb\xbfhi", TextEncoding::Utf8);
    assert!(document.encoding().bom);
    document.replace_with_bytes(b"\xef\xbb\xbfho");
    assert_eq!(document.contents(), "ho");
    assert!(document.encoding().bom);
    document.replace_with_bytes(b"ha");
    assert_eq!(document.contents(), "ha");
    assert!(!document.encoding().bom);
    assert_eq!(document.to_bytes().expect("bytes"), b"ha");
}
