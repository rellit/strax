//! Character encodings: detection, decoding and encoding.

use std::borrow::Cow;
use std::io::{self, Write};

use chardetng::{EncodingDetector, Iso2022JpDetection, Utf8Detection};
use encoding_rs::{EncoderResult, Encoding};

/// The encoding a document is read and written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextEncoding {
    Utf8,
    Utf16Le,
    Utf16Be,
    /// Any other encoding known to encoding_rs (WHATWG Encoding Standard).
    Legacy(&'static Encoding),
}

/// The legacy encodings of encoding_rs, for the encoding list. Left out:
/// the Unicode ones (listed separately), "replacement" and "x-user-defined",
/// which are not text encodings a user would pick.
const LEGACY_ENCODINGS: [&Encoding; 35] = [
    encoding_rs::BIG5,
    encoding_rs::EUC_JP,
    encoding_rs::EUC_KR,
    encoding_rs::GB18030,
    encoding_rs::GBK,
    encoding_rs::IBM866,
    encoding_rs::ISO_2022_JP,
    encoding_rs::ISO_8859_2,
    encoding_rs::ISO_8859_3,
    encoding_rs::ISO_8859_4,
    encoding_rs::ISO_8859_5,
    encoding_rs::ISO_8859_6,
    encoding_rs::ISO_8859_7,
    encoding_rs::ISO_8859_8,
    encoding_rs::ISO_8859_8_I,
    encoding_rs::ISO_8859_10,
    encoding_rs::ISO_8859_13,
    encoding_rs::ISO_8859_14,
    encoding_rs::ISO_8859_15,
    encoding_rs::ISO_8859_16,
    encoding_rs::KOI8_R,
    encoding_rs::KOI8_U,
    encoding_rs::MACINTOSH,
    encoding_rs::SHIFT_JIS,
    encoding_rs::WINDOWS_874,
    encoding_rs::WINDOWS_1250,
    encoding_rs::WINDOWS_1251,
    encoding_rs::WINDOWS_1252,
    encoding_rs::WINDOWS_1253,
    encoding_rs::WINDOWS_1254,
    encoding_rs::WINDOWS_1255,
    encoding_rs::WINDOWS_1256,
    encoding_rs::WINDOWS_1257,
    encoding_rs::WINDOWS_1258,
    encoding_rs::X_MAC_CYRILLIC,
];

impl TextEncoding {
    /// A stable name: `UTF-8`, `UTF-16 LE`, `UTF-16 BE`, or the WHATWG name
    /// of a legacy encoding (`windows-1252`, `Shift_JIS`).
    pub fn name(self) -> &'static str {
        match self {
            Self::Utf8 => "UTF-8",
            Self::Utf16Le => "UTF-16 LE",
            Self::Utf16Be => "UTF-16 BE",
            Self::Legacy(encoding) => encoding.name(),
        }
    }

    /// The encoding for an encoding_rs encoding; the Unicode ones get their
    /// own variants.
    pub fn from_encoding(encoding: &'static Encoding) -> Self {
        if encoding == encoding_rs::UTF_8 {
            Self::Utf8
        } else if encoding == encoding_rs::UTF_16LE {
            Self::Utf16Le
        } else if encoding == encoding_rs::UTF_16BE {
            Self::Utf16Be
        } else {
            Self::Legacy(encoding)
        }
    }

    /// The encoding for a name from [`TextEncoding::name`] or any WHATWG
    /// label (`latin1`, `utf-16`), as stored in the session.
    pub fn from_name(name: &str) -> Option<Self> {
        let unicode = [Self::Utf8, Self::Utf16Le, Self::Utf16Be];
        if let Some(encoding) = unicode.into_iter().find(|encoding| encoding.name() == name) {
            return Some(encoding);
        }
        let encoding = Encoding::for_label(name.as_bytes())?;
        let pickable =
            encoding != encoding_rs::REPLACEMENT && encoding != encoding_rs::X_USER_DEFINED;
        pickable.then(|| Self::from_encoding(encoding))
    }

    /// Every encoding Strax reads and writes: UTF-8, UTF-16 LE and BE first,
    /// then the legacy encodings sorted by name.
    pub fn all() -> Vec<Self> {
        let mut legacy: Vec<Self> = LEGACY_ENCODINGS.iter().map(|e| Self::Legacy(e)).collect();
        legacy.sort_by_key(|encoding| encoding.name().to_ascii_lowercase());
        let mut all = vec![Self::Utf8, Self::Utf16Le, Self::Utf16Be];
        all.extend(legacy);
        all
    }

    /// Whether files in this encoding can start with a byte order mark.
    pub fn has_bom(self) -> bool {
        !self.bom().is_empty()
    }

    pub(crate) fn bom(self) -> &'static [u8] {
        match self {
            Self::Utf8 => &[0xEF, 0xBB, 0xBF],
            Self::Utf16Le => &[0xFF, 0xFE],
            Self::Utf16Be => &[0xFE, 0xFF],
            Self::Legacy(_) => &[],
        }
    }
}

/// Where the encoding of a document comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodingOrigin {
    /// A new document; nothing was detected.
    Default,
    /// Byte order mark: certain.
    Bom,
    /// The whole file is valid UTF-8 (pure ASCII included): certain.
    ValidUtf8,
    /// UTF-16 without BOM, recognised by NUL bytes on every second position:
    /// a guess.
    Utf16Pattern,
    /// Neither BOM nor valid UTF-8; chardetng guessed from the content.
    Guessed,
    /// The user chose the encoding (reopen with, save with).
    Chosen,
}

impl EncodingOrigin {
    /// The encoding was guessed from the content and may be wrong.
    pub fn is_guess(self) -> bool {
        matches!(self, Self::Utf16Pattern | Self::Guessed)
    }
}

/// Encoding, byte order mark and the origin of the decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncodingInfo {
    pub encoding: TextEncoding,
    pub bom: bool,
    pub origin: EncodingOrigin,
}

impl EncodingInfo {
    /// UTF-8 without BOM for new documents.
    pub const NEW: Self = Self {
        encoding: TextEncoding::Utf8,
        bom: false,
        origin: EncodingOrigin::Default,
    };
}

/// How many leading bytes are checked for NUL bytes (binary detection).
pub const BINARY_SNIFF_LEN: usize = 8 * 1024;

/// How many leading bytes the encoding heuristic looks at.
pub const GUESS_SNIFF_LEN: usize = 1024 * 1024;

/// Result of looking at the bytes of a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Detection {
    Text(EncodingInfo),
    Binary,
}

/// Detects the encoding: BOM, then UTF-16 by NUL pattern, then binary (NUL
/// bytes), then valid UTF-8, otherwise a guess by chardetng over the first
/// megabyte.
pub fn detect(bytes: &[u8]) -> Detection {
    if let Some(info) = detect_bom(bytes) {
        return Detection::Text(info);
    }
    let sniff = &bytes[..bytes.len().min(BINARY_SNIFF_LEN)];
    if sniff.contains(&0) {
        return match utf16_by_pattern(bytes, sniff) {
            Some(encoding) => Detection::Text(EncodingInfo {
                encoding,
                bom: false,
                origin: EncodingOrigin::Utf16Pattern,
            }),
            None => Detection::Binary,
        };
    }
    Detection::Text(if std::str::from_utf8(bytes).is_ok() {
        EncodingInfo {
            encoding: TextEncoding::Utf8,
            bom: false,
            origin: EncodingOrigin::ValidUtf8,
        }
    } else {
        EncodingInfo {
            encoding: guess(bytes),
            bom: false,
            origin: EncodingOrigin::Guessed,
        }
    })
}

/// The legacy encoding chardetng (Firefox's detector) considers most likely.
fn guess(bytes: &[u8]) -> TextEncoding {
    let sample = &bytes[..bytes.len().min(GUESS_SNIFF_LEN)];
    // ISO-2022-JP is 7-bit and would have been valid UTF-8 already.
    let mut detector = EncodingDetector::new(Iso2022JpDetection::Deny);
    detector.feed(sample, sample.len() == bytes.len());
    TextEncoding::from_encoding(detector.guess(None, Utf8Detection::Deny))
}

fn detect_bom(bytes: &[u8]) -> Option<EncodingInfo> {
    [
        TextEncoding::Utf8,
        TextEncoding::Utf16Le,
        TextEncoding::Utf16Be,
    ]
    .into_iter()
    .find(|encoding| bytes.starts_with(encoding.bom()))
    .map(|encoding| EncodingInfo {
        encoding,
        bom: true,
        origin: EncodingOrigin::Bom,
    })
}

/// UTF-16 text mostly made of Latin characters has a NUL in the high byte of
/// many code units and never in the low byte. Binary data has NUL bytes on both
/// positions. The sample must also be valid UTF-16.
fn utf16_by_pattern(bytes: &[u8], sniff: &[u8]) -> Option<TextEncoding> {
    if !bytes.len().is_multiple_of(2) {
        return None;
    }
    let sniff = &sniff[..sniff.len() & !1];
    let zeros_at = |parity: usize| {
        sniff
            .iter()
            .skip(parity)
            .step_by(2)
            .filter(|&&byte| byte == 0)
            .count()
    };
    let (even, odd) = (zeros_at(0), zeros_at(1));
    let (encoding, unit): (TextEncoding, fn([u8; 2]) -> u16) = match (even, odd) {
        (0, odd) if odd > 0 => (TextEncoding::Utf16Le, u16::from_le_bytes),
        (even, 0) if even > 0 => (TextEncoding::Utf16Be, u16::from_be_bytes),
        _ => return None,
    };
    let units = sniff.as_chunks::<2>().0.iter().map(|pair| unit(*pair));
    let mut invalid = char::decode_utf16(units).filter(Result::is_err).count();
    // The sample may end in the middle of a surrogate pair.
    if sniff.len() < bytes.len() && invalid > 0 {
        invalid -= 1;
    }
    (invalid == 0).then_some(encoding)
}

/// Decoded text and whether bytes had to be replaced with U+FFFD.
#[derive(Debug)]
pub(crate) struct Decoded<'a> {
    pub text: Cow<'a, str>,
    pub had_errors: bool,
}

pub(crate) fn decode(bytes: &[u8], info: EncodingInfo) -> Decoded<'_> {
    let body = if info.bom {
        &bytes[info.encoding.bom().len()..]
    } else {
        bytes
    };
    match info.encoding {
        TextEncoding::Utf8 => match std::str::from_utf8(body) {
            Ok(text) => Decoded {
                text: Cow::Borrowed(text),
                had_errors: false,
            },
            Err(_) => Decoded {
                text: String::from_utf8_lossy(body),
                had_errors: true,
            },
        },
        TextEncoding::Utf16Le => decode_utf16(body, u16::from_le_bytes),
        TextEncoding::Utf16Be => decode_utf16(body, u16::from_be_bytes),
        TextEncoding::Legacy(encoding) => {
            let (text, had_errors) = encoding.decode_without_bom_handling(body);
            Decoded { text, had_errors }
        }
    }
}

fn decode_utf16(body: &[u8], unit: fn([u8; 2]) -> u16) -> Decoded<'static> {
    let mut text = String::with_capacity(body.len() / 2);
    let mut had_errors = !body.len().is_multiple_of(2);
    let units = body.as_chunks::<2>().0.iter().map(|pair| unit(*pair));
    for result in char::decode_utf16(units) {
        text.push(result.unwrap_or_else(|_| {
            had_errors = true;
            char::REPLACEMENT_CHARACTER
        }));
    }
    if !body.len().is_multiple_of(2) {
        text.push(char::REPLACEMENT_CHARACTER);
    }
    Decoded {
        text: Cow::Owned(text),
        had_errors,
    }
}

/// Error while writing a text in its encoding.
#[derive(Debug)]
pub(crate) enum EncodeError {
    Io(io::Error),
    /// The character at this char index has no representation in the encoding.
    Unmappable {
        char_index: usize,
        ch: char,
    },
}

impl From<io::Error> for EncodeError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Writes text given as chunks in the document's encoding, BOM included.
/// Fails instead of replacing characters the encoding cannot represent.
pub(crate) fn write_encoded<'a>(
    out: &mut impl Write,
    chunks: impl Iterator<Item = &'a str>,
    info: EncodingInfo,
) -> Result<(), EncodeError> {
    if info.bom {
        out.write_all(info.encoding.bom())?;
    }
    match info.encoding {
        TextEncoding::Utf8 => {
            for chunk in chunks {
                out.write_all(chunk.as_bytes())?;
            }
        }
        // encoding_rs does not encode to UTF-16 (it falls back to UTF-8), so
        // UTF-16 is written here.
        TextEncoding::Utf16Le => write_utf16(out, chunks, u16::to_le_bytes)?,
        TextEncoding::Utf16Be => write_utf16(out, chunks, u16::to_be_bytes)?,
        TextEncoding::Legacy(encoding) => write_legacy(out, chunks, encoding)?,
    }
    Ok(())
}

fn write_utf16<'a>(
    out: &mut impl Write,
    chunks: impl Iterator<Item = &'a str>,
    bytes: fn(u16) -> [u8; 2],
) -> io::Result<()> {
    let mut buffer = Vec::new();
    for chunk in chunks {
        buffer.clear();
        buffer.extend(chunk.encode_utf16().flat_map(bytes));
        out.write_all(&buffer)?;
    }
    Ok(())
}

fn write_legacy<'a>(
    out: &mut impl Write,
    chunks: impl Iterator<Item = &'a str>,
    encoding: &'static Encoding,
) -> Result<(), EncodeError> {
    let mut encoder = encoding.new_encoder();
    let mut buffer = vec![0u8; 64 * 1024];
    let mut chars_done = 0;
    // The empty last chunk lets the encoder flush its state.
    for (chunk, last) in chunks.map(|chunk| (chunk, false)).chain([("", true)]) {
        let mut source = chunk;
        loop {
            let (result, read, written) =
                encoder.encode_from_utf8_without_replacement(source, &mut buffer, last);
            out.write_all(&buffer[..written])?;
            match result {
                EncoderResult::InputEmpty => break,
                EncoderResult::OutputFull => {}
                EncoderResult::Unmappable(ch) => {
                    // `read` includes the unmappable character.
                    let char_index = chars_done + source[..read].chars().count() - 1;
                    return Err(EncodeError::Unmappable { char_index, ch });
                }
            }
            chars_done += source[..read].chars().count();
            source = &source[read..];
        }
        chars_done += source.chars().count();
    }
    Ok(())
}

/// The first character (char index and char) the encoding cannot represent.
pub(crate) fn first_unmappable<'a>(
    chunks: impl Iterator<Item = &'a str>,
    encoding: TextEncoding,
) -> Option<(usize, char)> {
    // UTF-8 and UTF-16 represent every char.
    let TextEncoding::Legacy(encoding) = encoding else {
        return None;
    };
    match write_legacy(&mut io::sink(), chunks, encoding) {
        Err(EncodeError::Unmappable { char_index, ch }) => Some((char_index, ch)),
        Ok(()) | Err(EncodeError::Io(_)) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf16_without_bom_needs_an_even_length_and_one_sided_nul_bytes() {
        let text: Vec<u8> = "hello".encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert!(matches!(
            detect(&text),
            Detection::Text(EncodingInfo {
                encoding: TextEncoding::Utf16Le,
                ..
            })
        ));
        let mut odd = text.clone();
        odd.push(b'x');
        assert_eq!(detect(&odd), Detection::Binary);
        assert_eq!(detect(b"a\0\0b"), Detection::Binary);
    }

    #[test]
    fn legacy_encoding_reports_the_unmappable_character() {
        let mut out = Vec::new();
        let chunks = ["abc", "dé✓f"].into_iter();
        let info = EncodingInfo {
            encoding: TextEncoding::Legacy(encoding_rs::WINDOWS_1252),
            bom: false,
            origin: EncodingOrigin::Guessed,
        };
        match write_encoded(&mut out, chunks, info) {
            Err(EncodeError::Unmappable { char_index, ch }) => {
                assert_eq!((char_index, ch), (5, '✓'));
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn utf16_round_trip_with_surrogate_pairs() {
        let info = EncodingInfo {
            encoding: TextEncoding::Utf16Be,
            bom: true,
            origin: EncodingOrigin::Bom,
        };
        let mut out = Vec::new();
        write_encoded(&mut out, ["a😀", "b"].into_iter(), info).unwrap();
        let decoded = decode(&out, info);
        assert_eq!(decoded.text, "a😀b");
        assert!(!decoded.had_errors);
    }
}
