//! Deterministic test fixtures for Strax.
//!
//! Used by the core tests (round trips) and by `cargo xtask gen-testdata`, so
//! that tests and manual checks work on the same bytes. Content is generated,
//! never random: the same call always produces the same bytes.

use std::fs;
use std::io::{self, BufWriter, Write};
use std::path::Path;

/// A small fixture held in memory.
#[derive(Debug, Clone)]
pub struct Fixture {
    /// File name used by `gen-testdata`.
    pub file_name: &'static str,
    /// What the fixture is meant to exercise.
    pub description: &'static str,
    pub bytes: Vec<u8>,
}

/// Size of the "100 KB" fixtures.
pub const SMALL_SIZE: usize = 100 * 1024;

/// All small fixtures. Each must survive load → save byte for byte, except
/// `binary.bin`, which must be detected as binary.
pub fn small_fixtures() -> Vec<Fixture> {
    vec![
        Fixture {
            file_name: "utf8-100k.txt",
            description: "100 KB UTF-8 without BOM, LF, umlauts and emoji",
            bytes: utf8_text(SMALL_SIZE, "\n").into_bytes(),
        },
        Fixture {
            file_name: "utf8-bom.txt",
            description: "UTF-8 with BOM, CRLF",
            bytes: [
                &[0xEF, 0xBB, 0xBF][..],
                utf8_text(8 * 1024, "\r\n").as_bytes(),
            ]
            .concat(),
        },
        Fixture {
            file_name: "utf16le-bom.txt",
            description: "UTF-16 LE with BOM, CRLF",
            bytes: utf16(&utf8_text(8 * 1024, "\r\n"), false, true),
        },
        Fixture {
            file_name: "utf16be-bom.txt",
            description: "UTF-16 BE with BOM, LF",
            bytes: utf16(&utf8_text(8 * 1024, "\n"), true, true),
        },
        Fixture {
            file_name: "utf16le-nobom.txt",
            description: "UTF-16 LE without BOM (must not count as binary)",
            bytes: utf16(&ascii_text(8 * 1024, "\r\n"), false, false),
        },
        Fixture {
            file_name: "windows-1252.txt",
            description: "German text in Windows-1252, CRLF",
            bytes: windows_1252_text(8 * 1024),
        },
        Fixture {
            file_name: "windows-1251.txt",
            description: "Russian text in Windows-1251, CRLF",
            bytes: legacy_text(
                encoding_rs::WINDOWS_1251,
                "Изменить размер окна – открыть файл, сохранить «как есть». Привет, мир!\r\n",
                8 * 1024,
            ),
        },
        Fixture {
            file_name: "shift-jis.txt",
            description: "Japanese text in Shift_JIS, CRLF",
            bytes: legacy_text(
                encoding_rs::SHIFT_JIS,
                "日本語のテキストです。ファイルを開いて、編集して、保存します。文字コードはシフトJISです。\r\n",
                8 * 1024,
            ),
        },
        Fixture {
            file_name: "mixed-eol.txt",
            description: "Mixed line endings: LF, CRLF and CR",
            bytes: mixed_eol_text().into_bytes(),
        },
        Fixture {
            file_name: "cr-only.txt",
            description: "Classic Mac line endings (CR only)",
            bytes: ascii_text(4 * 1024, "\r").into_bytes(),
        },
        Fixture {
            file_name: "unicode-separators.txt",
            description: "U+2028, U+0085 and form feed inside lines (no line breaks)",
            bytes: "eins\u{2028}zwei\nalpha\u{85}beta\nseite\u{c}zwei\n"
                .as_bytes()
                .to_vec(),
        },
        Fixture {
            file_name: "empty.txt",
            description: "Empty file",
            bytes: Vec::new(),
        },
        Fixture {
            file_name: "binary.bin",
            description: "Binary data with NUL bytes",
            bytes: binary_bytes(16 * 1024),
        },
    ]
}

/// Writes a log file of about `size` bytes (LF line endings, ASCII).
pub fn write_log(path: &Path, size: u64) -> io::Result<()> {
    let mut out = BufWriter::with_capacity(1 << 20, fs::File::create(path)?);
    let mut written = 0u64;
    let mut rng = Lcg::new(42);
    let levels = ["INFO ", "DEBUG", "WARN ", "ERROR", "TRACE"];
    let modules = [
        "http",
        "db::pool",
        "cache",
        "auth",
        "scheduler",
        "fs::watch",
    ];
    let mut line = String::with_capacity(256);
    let mut n = 0u64;
    while written < size {
        line.clear();
        let level = levels[rng.below(levels.len())];
        let module = modules[rng.below(modules.len())];
        let ms = n * 7 % 1000;
        let s = n / 143 % 60;
        let m = n / 8580 % 60;
        let h = n / 514_800 % 24;
        use std::fmt::Write as _;
        let _ = write!(
            line,
            "2026-12-03T{h:02}:{m:02}:{s:02}.{ms:03}Z {level} [{module}] request id={} took {} ms status={}",
            rng.next() % 1_000_000,
            rng.below(5000),
            [200, 201, 204, 301, 404, 500][rng.below(6)]
        );
        for _ in 0..rng.below(4) {
            line.push_str(" detail=");
            line.push_str(WORDS[rng.below(WORDS.len())]);
        }
        line.push('\n');
        out.write_all(line.as_bytes())?;
        written += line.len() as u64;
        n += 1;
    }
    out.flush()
}

/// Writes a file with a single line of `size` bytes (plus a final LF).
pub fn write_long_line(path: &Path, size: usize) -> io::Result<()> {
    let mut out = BufWriter::new(fs::File::create(path)?);
    let mut rng = Lcg::new(7);
    let mut written = 0;
    while written < size {
        let word = WORDS[rng.below(WORDS.len())];
        out.write_all(word.as_bytes())?;
        out.write_all(b" ")?;
        written += word.len() + 1;
    }
    out.write_all(b"\n")?;
    out.flush()
}

const WORDS: &[&str] = &[
    "alpha", "beta", "gamma", "delta", "editor", "rope", "frame", "glyph", "cursor", "buffer",
    "window", "render", "layout", "shader", "atlas", "scroll", "select", "insert", "delete",
    "encode", "decode", "linefeed", "tab", "space", "vector", "pixel",
];

/// Prose-like UTF-8 text with umlauts and emoji, about `size` bytes, whole lines only.
fn utf8_text(size: usize, eol: &str) -> String {
    let samples = [
        "Größe ändern: Fenster schließt nicht, wenn Übergröße erreicht ist.",
        "fn render_line(index: usize) -> Option<Glyph> { /* sichtbar? */ }",
        "Emoji-Test: 👍 🎉 🚀 und zusammengesetzt 👩‍💻 sowie Hautton 👋🏽.",
        "Ελληνικά, Русский, 日本語のテキスト, 한국어 — gemischte Schriften.",
        "\tEingerückt mit Tab; danach    vier Leerzeichen.",
        "Preis: 12,50 € – „Anführungszeichen“ und ‚einfache‘ … Ende.",
        "",
    ];
    let mut text = String::with_capacity(size + 128);
    let mut n = 0usize;
    while text.len() < size {
        let sample = samples[n % samples.len()];
        text.push_str(&format!("{:05} {sample}", n + 1));
        text.push_str(eol);
        n += 1;
    }
    text
}

fn ascii_text(size: usize, eol: &str) -> String {
    let mut text = String::with_capacity(size + 64);
    let mut rng = Lcg::new(3);
    let mut n = 0usize;
    while text.len() < size {
        text.push_str(&format!("line {:04}:", n + 1));
        for _ in 0..1 + rng.below(8) {
            text.push(' ');
            text.push_str(WORDS[rng.below(WORDS.len())]);
        }
        text.push_str(eol);
        n += 1;
    }
    text
}

fn windows_1252_text(size: usize) -> Vec<u8> {
    legacy_text(
        encoding_rs::WINDOWS_1252,
        "Größenänderung für Übersicht – Preis 5 € „Zitat“ • Maß Straße\r\n",
        size,
    )
}

/// `sample` repeated to about `size` bytes, encoded in a legacy encoding.
fn legacy_text(encoding: &'static encoding_rs::Encoding, sample: &str, size: usize) -> Vec<u8> {
    let mut text = String::new();
    while text.len() < size {
        text.push_str(sample);
    }
    let (bytes, _, unmappable) = encoding.encode(&text);
    assert!(
        !unmappable,
        "fixture text must be representable in {}",
        encoding.name()
    );
    bytes.into_owned()
}

fn mixed_eol_text() -> String {
    let mut text = String::new();
    for n in 0..300 {
        let eol = match n % 7 {
            0..=3 => "\n",
            4 | 5 => "\r\n",
            _ => "\r",
        };
        text.push_str(&format!("Zeile {n} mit gemischtem Ende"));
        text.push_str(eol);
    }
    text.push_str("letzte Zeile ohne Zeilenende");
    text
}

fn utf16(text: &str, big_endian: bool, bom: bool) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(text.len() * 2 + 2);
    let units = bom
        .then_some(0xFEFF_u16)
        .into_iter()
        .chain(text.encode_utf16());
    for unit in units {
        if big_endian {
            bytes.extend_from_slice(&unit.to_be_bytes());
        } else {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
    }
    bytes
}

fn binary_bytes(size: usize) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    let mut rng = Lcg::new(99);
    while bytes.len() < size {
        bytes.push(if rng.below(4) == 0 {
            0
        } else {
            (rng.next() & 0xFF) as u8
        });
    }
    bytes
}

/// Small linear congruential generator: deterministic, no dependency.
struct Lcg(u64);

impl Lcg {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixtures_are_deterministic() {
        let a = small_fixtures();
        let b = small_fixtures();
        for (x, y) in a.iter().zip(&b) {
            assert_eq!(x.bytes, y.bytes, "{}", x.file_name);
        }
    }

    #[test]
    fn utf8_fixture_has_expected_size() {
        let fixture = &small_fixtures()[0];
        assert!(fixture.bytes.len() >= SMALL_SIZE);
        assert!(fixture.bytes.len() < SMALL_SIZE + 200);
        assert!(std::str::from_utf8(&fixture.bytes).is_ok());
    }
}
