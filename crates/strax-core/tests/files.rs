//! Loading, detecting and saving files.

use std::fs;
use std::path::Path;

use strax_core::{
    Command, Document, EncodingOrigin, LineEnding, LineEndingStats, Loaded, TextEncoding,
};
use strax_testdata::{Fixture, small_fixtures};

fn fixture(name: &str) -> Fixture {
    small_fixtures()
        .into_iter()
        .find(|fixture| fixture.file_name == name)
        .unwrap_or_else(|| panic!("no fixture {name}"))
}

fn write(dir: &Path, fixture: &Fixture) -> std::path::PathBuf {
    let path = dir.join(fixture.file_name);
    fs::write(&path, &fixture.bytes).unwrap();
    path
}

fn open(path: &Path) -> Document {
    match Document::open(path).unwrap() {
        Loaded::Text(document) => document,
        Loaded::Binary { .. } => panic!("{} detected as binary", path.display()),
    }
}

#[test]
fn every_text_fixture_round_trips_byte_for_byte() {
    let dir = tempfile::tempdir().unwrap();
    for fixture in small_fixtures()
        .iter()
        .filter(|f| f.file_name != "binary.bin")
    {
        let path = write(dir.path(), fixture);
        let mut document = open(&path);
        assert!(!document.is_dirty(), "{}", fixture.file_name);

        // Save to a new file and in place: both must reproduce the original bytes.
        let copy = dir.path().join(format!("copy-{}", fixture.file_name));
        document.save_as(&copy).unwrap();
        assert_eq!(
            fs::read(&copy).unwrap(),
            fixture.bytes,
            "save_as {}",
            fixture.file_name
        );

        let mut document = open(&path);
        document.save().unwrap();
        assert_eq!(
            fs::read(&path).unwrap(),
            fixture.bytes,
            "save {}",
            fixture.file_name
        );
    }
}

#[test]
fn binary_file_is_reported_not_loaded() {
    let dir = tempfile::tempdir().unwrap();
    let fixture = fixture("binary.bin");
    let path = write(dir.path(), &fixture);
    match Document::open(&path).unwrap() {
        Loaded::Binary { len } => assert_eq!(len, fixture.bytes.len() as u64),
        Loaded::Text(_) => panic!("binary file loaded as text"),
    }
}

#[test]
fn encodings_are_detected_with_their_origin() {
    let expectations = [
        (
            "utf8-100k.txt",
            TextEncoding::Utf8,
            false,
            EncodingOrigin::ValidUtf8,
        ),
        (
            "utf8-bom.txt",
            TextEncoding::Utf8,
            true,
            EncodingOrigin::Bom,
        ),
        (
            "utf16le-bom.txt",
            TextEncoding::Utf16Le,
            true,
            EncodingOrigin::Bom,
        ),
        (
            "utf16be-bom.txt",
            TextEncoding::Utf16Be,
            true,
            EncodingOrigin::Bom,
        ),
        (
            "utf16le-nobom.txt",
            TextEncoding::Utf16Le,
            false,
            EncodingOrigin::Utf16Pattern,
        ),
        (
            "windows-1252.txt",
            TextEncoding::Legacy(strax_core::encoding_rs::WINDOWS_1252),
            false,
            EncodingOrigin::Guessed,
        ),
        (
            "windows-1251.txt",
            TextEncoding::Legacy(strax_core::encoding_rs::WINDOWS_1251),
            false,
            EncodingOrigin::Guessed,
        ),
        (
            "shift-jis.txt",
            TextEncoding::Legacy(strax_core::encoding_rs::SHIFT_JIS),
            false,
            EncodingOrigin::Guessed,
        ),
        (
            "empty.txt",
            TextEncoding::Utf8,
            false,
            EncodingOrigin::ValidUtf8,
        ),
    ];
    for (name, encoding, bom, origin) in expectations {
        let fixture = fixture(name);
        let Loaded::Text(document) = Document::from_bytes(&fixture.bytes) else {
            panic!("{name} detected as binary");
        };
        let info = document.encoding();
        assert_eq!(info.encoding, encoding, "{name}");
        assert_eq!(info.bom, bom, "{name}");
        assert_eq!(info.origin, origin, "{name}");
        assert!(!document.had_decode_errors(), "{name}");
    }
}

#[test]
fn only_files_without_bom_that_are_not_utf8_count_as_guessed() {
    let guessed: Vec<&str> = small_fixtures()
        .iter()
        .filter(|fixture| fixture.file_name != "binary.bin")
        .filter(|fixture| match Document::from_bytes(&fixture.bytes) {
            Loaded::Text(document) => document.encoding().origin.is_guess(),
            Loaded::Binary { .. } => false,
        })
        .map(|fixture| fixture.file_name)
        .collect();
    assert_eq!(
        guessed,
        [
            "utf16le-nobom.txt",
            "windows-1252.txt",
            "windows-1251.txt",
            "shift-jis.txt"
        ]
    );
}

#[test]
fn decoded_text_is_correct_for_bom_and_legacy_encodings() {
    let Loaded::Text(utf16) = Document::from_bytes(&fixture("utf16le-bom.txt").bytes) else {
        panic!()
    };
    assert!(utf16.line(0).text.starts_with("00001 Größe ändern"));
    assert!(
        !utf16.line(0).text.starts_with('\u{feff}'),
        "BOM must not be part of the text"
    );

    let Loaded::Text(legacy) = Document::from_bytes(&fixture("windows-1252.txt").bytes) else {
        panic!()
    };
    assert!(
        legacy
            .line(0)
            .text
            .starts_with("Größenänderung für Übersicht – Preis 5 €")
    );

    let Loaded::Text(russian) = Document::from_bytes(&fixture("windows-1251.txt").bytes) else {
        panic!()
    };
    assert!(russian.line(0).text.starts_with("Изменить размер окна"));

    let Loaded::Text(japanese) = Document::from_bytes(&fixture("shift-jis.txt").bytes) else {
        panic!()
    };
    assert!(japanese.line(0).text.starts_with("日本語のテキストです。"));
}

#[test]
fn line_endings_are_counted_and_the_dominant_one_is_used() {
    let Loaded::Text(mixed) = Document::from_bytes(&fixture("mixed-eol.txt").bytes) else {
        panic!()
    };
    let mut expected = LineEndingStats::default();
    for n in 0..300 {
        match n % 7 {
            0..=3 => expected.lf += 1,
            4 | 5 => expected.crlf += 1,
            _ => expected.cr += 1,
        }
    }
    assert_eq!(mixed.line_ending_stats(), expected);
    assert!(mixed.line_ending_stats().is_mixed());
    assert_eq!(mixed.line_ending(), LineEnding::Lf);
    assert_eq!(mixed.len_lines(), 301);
    assert_eq!(mixed.line(4).ending, Some(LineEnding::CrLf));
    assert_eq!(mixed.line(6).ending, Some(LineEnding::Cr));
    assert_eq!(mixed.line(300).ending, None);

    let Loaded::Text(cr) = Document::from_bytes(&fixture("cr-only.txt").bytes) else {
        panic!()
    };
    assert_eq!(cr.line_ending(), LineEnding::Cr);

    let Loaded::Text(crlf) = Document::from_bytes(&fixture("utf8-bom.txt").bytes) else {
        panic!()
    };
    assert_eq!(crlf.line_ending(), LineEnding::CrLf);
}

#[test]
fn only_lf_cr_and_crlf_break_lines() {
    let Loaded::Text(document) = Document::from_bytes(&fixture("unicode-separators.txt").bytes)
    else {
        panic!()
    };
    // Three lines plus the empty line after the final LF. U+2028, U+0085 and
    // form feed stay inside their lines.
    assert_eq!(document.len_lines(), 4);
    assert_eq!(document.line(0).text, "eins\u{2028}zwei");
    assert_eq!(document.line(1).text, "alpha\u{85}beta");
    assert_eq!(document.line(2).text, "seite\u{c}zwei");
}

#[test]
fn mixed_line_endings_stay_untouched_when_editing_elsewhere() {
    let dir = tempfile::tempdir().unwrap();
    let fixture = fixture("mixed-eol.txt");
    let path = write(dir.path(), &fixture);
    let mut document = open(&path);
    document.apply(Command::InsertText("X".into()));
    assert!(document.is_dirty());
    document.save().unwrap();
    assert!(!document.is_dirty());

    let mut expected = b"X".to_vec();
    expected.extend_from_slice(&fixture.bytes);
    assert_eq!(fs::read(&path).unwrap(), expected);
}

#[test]
fn saving_is_atomic_and_leaves_no_temporary_files() {
    let dir = tempfile::tempdir().unwrap();
    let fixture = fixture("utf8-100k.txt");
    let path = write(dir.path(), &fixture);
    let mut document = open(&path);
    document.apply(Command::InsertText("neu ".into()));
    document.save().unwrap();

    let names: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, vec![fixture.file_name.to_string()]);
    assert!(fs::read_to_string(&path).unwrap().starts_with("neu 00001"));
}

#[cfg(unix)]
#[test]
fn saving_keeps_file_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let path = write(dir.path(), &fixture("mixed-eol.txt"));
    fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
    let mut document = open(&path);
    document.apply(Command::InsertText("X".into()));
    document.save().unwrap();
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o640
    );
}

#[cfg(unix)]
#[test]
fn saving_through_a_symlink_writes_the_target() {
    let dir = tempfile::tempdir().unwrap();
    let target = write(dir.path(), &fixture("mixed-eol.txt"));
    let link = dir.path().join("link.txt");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let mut document = open(&link);
    document.apply(Command::InsertText("X".into()));
    document.save().unwrap();
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(fs::read(&target).unwrap().starts_with(b"XZeile 0"));
}

#[test]
fn characters_missing_in_the_target_encoding_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(dir.path(), &fixture("windows-1252.txt"));
    let original = fs::read(&path).unwrap();
    let mut document = open(&path);
    document.apply(Command::InsertText("✓".into()));
    let error = document.save().unwrap_err();
    assert!(error.to_string().contains("line 1, column 1"), "{error}");
    assert_eq!(fs::read(&path).unwrap(), original, "nothing may be written");
}

#[test]
fn a_new_file_gets_its_path_and_is_created_on_save() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("neu.txt");
    let mut document = Document::new_file(&path);
    assert_eq!(document.path(), Some(path.as_path()));
    assert!(!document.is_dirty());
    assert!(!path.exists(), "nothing is written before saving");
    document.apply(Command::InsertText("hallo".into()));
    document.save().unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"hallo");
}

#[test]
fn visible_lines_are_served_without_line_endings() {
    let Loaded::Text(document) = Document::from_bytes(b"a\r\nbb\nccc\rdddd") else {
        panic!()
    };
    let lines: Vec<_> = document
        .lines(1, 10)
        .map(|line| (line.text.into_owned(), line.ending))
        .collect();
    assert_eq!(
        lines,
        vec![
            ("bb".to_string(), Some(LineEnding::Lf)),
            ("ccc".to_string(), Some(LineEnding::Cr)),
            ("dddd".to_string(), None),
        ]
    );
}

/// 100 MB in under a second (release build):
/// `cargo test --release -p strax-core -- --ignored`
#[test]
#[ignore = "large file; run in release mode"]
fn a_100_mb_file_loads_in_under_a_second() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("big.log");
    strax_testdata::write_log(&path, 100 * 1024 * 1024).unwrap();
    let start = std::time::Instant::now();
    let document = open(&path);
    let elapsed = start.elapsed();
    eprintln!(
        "100 MB loaded in {elapsed:?}, {} lines",
        document.len_lines()
    );
    assert!(elapsed.as_secs_f64() < 1.0, "took {elapsed:?}");
}
