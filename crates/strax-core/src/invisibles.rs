//! Invisible characters made visible: which characters of a line are drawn
//! as symbols (spaces, tabs, line endings, depending on `show_invisibles`)
//! or as boxes (control and invisible Unicode characters, always), and
//! their names for tooltips. Only lines on screen are asked for.

use std::ops::Range;

use crate::line_ending::LineEnding;
use crate::settings::Invisibles;

/// How a marked character is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvisibleKind {
    /// `·`
    Space,
    /// `→` over the width of the tab.
    Tab,
    /// `·` in the warning colour: no-break and other special spaces.
    UnusualSpace,
    /// A small box with an abbreviation such as `NUL`, `ESC` or `ZWSP`.
    Box(&'static str),
    /// `LF`, `CRLF` or `CR` after the last character of the line.
    LineEnding(LineEnding),
}

/// A marker at a char column of a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvisibleMarker {
    pub column: usize,
    pub kind: InvisibleKind,
}

/// The markers of one line, in column order. `line` is the text without
/// its line ending; `selected` are the selected char columns of this line,
/// where a range past the end of the text selects the line ending.
pub fn invisible_markers(
    line: &str,
    ending: Option<LineEnding>,
    mode: Invisibles,
    selected: &[Range<usize>],
) -> Vec<InvisibleMarker> {
    let trailing_from = match mode {
        Invisibles::Trailing => line.trim_end().chars().count(),
        _ => usize::MAX,
    };
    let shown = |column: usize| match mode {
        Invisibles::None => false,
        Invisibles::All => true,
        Invisibles::Trailing => column >= trailing_from,
        Invisibles::Selection => selected.iter().any(|range| range.contains(&column)),
    };
    let mut markers = Vec::new();
    let mut len = 0;
    for (column, ch) in line.chars().enumerate() {
        len = column + 1;
        let kind = match ch {
            ' ' => InvisibleKind::Space,
            '\t' => InvisibleKind::Tab,
            _ => {
                if let Some(abbreviation) = special(ch).map(|special| special.abbreviation) {
                    markers.push(InvisibleMarker {
                        column,
                        kind: InvisibleKind::Box(abbreviation),
                    });
                    continue;
                }
                if !is_unusual_space(ch) {
                    continue;
                }
                InvisibleKind::UnusualSpace
            }
        };
        if shown(column) {
            markers.push(InvisibleMarker { column, kind });
        }
    }
    if let Some(ending) = ending {
        let selected_ending = selected.iter().any(|range| range.end > len);
        let show_ending = match mode {
            Invisibles::All => true,
            Invisibles::Selection => selected_ending,
            Invisibles::None | Invisibles::Trailing => false,
        };
        if show_ending {
            markers.push(InvisibleMarker {
                column: len,
                kind: InvisibleKind::LineEnding(ending),
            });
        }
    }
    markers
}

/// Code point and name of a character Strax marks, for its tooltip, such as
/// `U+00A0 NO-BREAK SPACE`; `None` for ordinary characters.
pub fn describe_char(ch: char) -> Option<String> {
    let name = match special(ch) {
        Some(special) => special.name,
        None => unusual_space_name(ch)?,
    };
    Some(format!("U+{:04X} {name}", u32::from(ch)))
}

/// The abbreviation a character is drawn with inside a box, such as `NUL`
/// or `ZWSP`; `None` for characters that are not boxed. Boxes do not depend
/// on `show_invisibles`, so the width of a line on screen follows from its
/// characters alone.
pub fn box_label(ch: char) -> Option<&'static str> {
    special(ch).map(|special| special.abbreviation)
}

struct Special {
    abbreviation: &'static str,
    name: &'static str,
}

/// Control characters (C0 except tab, LF and CR; DEL; C1) and invisible
/// Unicode characters, which are boxes in every mode.
fn special(ch: char) -> Option<Special> {
    let code = u32::from(ch);
    let (abbreviation, name) = match code {
        0x00..=0x1F if !matches!(ch, '\t' | '\n' | '\r') => C0[code as usize],
        0x7F => ("DEL", "DELETE"),
        0x85 => ("NEL", "NEXT LINE"),
        0x80..=0x9F => (C1[(code - 0x80) as usize], "C1 CONTROL CHARACTER"),
        0xAD => ("SHY", "SOFT HYPHEN"),
        0x200B => ("ZWSP", "ZERO WIDTH SPACE"),
        0x200C => ("ZWNJ", "ZERO WIDTH NON-JOINER"),
        0x200D => ("ZWJ", "ZERO WIDTH JOINER"),
        0x200E => ("LRM", "LEFT-TO-RIGHT MARK"),
        0x200F => ("RLM", "RIGHT-TO-LEFT MARK"),
        0x2028 => ("LSEP", "LINE SEPARATOR"),
        0x2029 => ("PSEP", "PARAGRAPH SEPARATOR"),
        0x202A => ("LRE", "LEFT-TO-RIGHT EMBEDDING"),
        0x202B => ("RLE", "RIGHT-TO-LEFT EMBEDDING"),
        0x202C => ("PDF", "POP DIRECTIONAL FORMATTING"),
        0x202D => ("LRO", "LEFT-TO-RIGHT OVERRIDE"),
        0x202E => ("RLO", "RIGHT-TO-LEFT OVERRIDE"),
        0x2060 => ("WJ", "WORD JOINER"),
        0x2066 => ("LRI", "LEFT-TO-RIGHT ISOLATE"),
        0x2067 => ("RLI", "RIGHT-TO-LEFT ISOLATE"),
        0x2068 => ("FSI", "FIRST STRONG ISOLATE"),
        0x2069 => ("PDI", "POP DIRECTIONAL ISOLATE"),
        0xFEFF => ("BOM", "ZERO WIDTH NO-BREAK SPACE (BYTE ORDER MARK)"),
        _ => return None,
    };
    Some(Special { abbreviation, name })
}

/// C0 control characters by code: abbreviation and name. Tab, LF and CR
/// are never asked for.
const C0: [(&str, &str); 32] = [
    ("NUL", "NULL"),
    ("SOH", "START OF HEADING"),
    ("STX", "START OF TEXT"),
    ("ETX", "END OF TEXT"),
    ("EOT", "END OF TRANSMISSION"),
    ("ENQ", "ENQUIRY"),
    ("ACK", "ACKNOWLEDGE"),
    ("BEL", "BELL"),
    ("BS", "BACKSPACE"),
    ("HT", "CHARACTER TABULATION"),
    ("LF", "LINE FEED"),
    ("VT", "LINE TABULATION"),
    ("FF", "FORM FEED"),
    ("CR", "CARRIAGE RETURN"),
    ("SO", "SHIFT OUT"),
    ("SI", "SHIFT IN"),
    ("DLE", "DATA LINK ESCAPE"),
    ("DC1", "DEVICE CONTROL ONE"),
    ("DC2", "DEVICE CONTROL TWO"),
    ("DC3", "DEVICE CONTROL THREE"),
    ("DC4", "DEVICE CONTROL FOUR"),
    ("NAK", "NEGATIVE ACKNOWLEDGE"),
    ("SYN", "SYNCHRONOUS IDLE"),
    ("ETB", "END OF TRANSMISSION BLOCK"),
    ("CAN", "CANCEL"),
    ("EM", "END OF MEDIUM"),
    ("SUB", "SUBSTITUTE"),
    ("ESC", "ESCAPE"),
    ("FS", "INFORMATION SEPARATOR FOUR"),
    ("GS", "INFORMATION SEPARATOR THREE"),
    ("RS", "INFORMATION SEPARATOR TWO"),
    ("US", "INFORMATION SEPARATOR ONE"),
];

/// C1 control characters by code minus 0x80 (0x85 is named separately).
const C1: [&str; 32] = [
    "PAD", "HOP", "BPH", "NBH", "IND", "NEL", "SSA", "ESA", "HTS", "HTJ", "VTS", "PLD", "PLU",
    "RI", "SS2", "SS3", "DCS", "PU1", "PU2", "STS", "CCH", "MW", "SPA", "EPA", "SOS", "SGCI",
    "SCI", "CSI", "ST", "OSC", "PM", "APC",
];

fn is_unusual_space(ch: char) -> bool {
    unusual_space_name(ch).is_some()
}

fn unusual_space_name(ch: char) -> Option<&'static str> {
    Some(match ch {
        '\u{A0}' => "NO-BREAK SPACE",
        '\u{1680}' => "OGHAM SPACE MARK",
        '\u{2000}' => "EN QUAD",
        '\u{2001}' => "EM QUAD",
        '\u{2002}' => "EN SPACE",
        '\u{2003}' => "EM SPACE",
        '\u{2004}' => "THREE-PER-EM SPACE",
        '\u{2005}' => "FOUR-PER-EM SPACE",
        '\u{2006}' => "SIX-PER-EM SPACE",
        '\u{2007}' => "FIGURE SPACE",
        '\u{2008}' => "PUNCTUATION SPACE",
        '\u{2009}' => "THIN SPACE",
        '\u{200A}' => "HAIR SPACE",
        '\u{202F}' => "NARROW NO-BREAK SPACE",
        '\u{205F}' => "MEDIUM MATHEMATICAL SPACE",
        '\u{3000}' => "IDEOGRAPHIC SPACE",
        _ => return None,
    })
}
