//! Matching brackets: the partner of a bracket next to the cursor, which the
//! editor highlights together with it.

use ropey::RopeSlice;

use crate::document::Document;

/// The search for a partner gives up after this many characters, so a lone
/// bracket at the start of a large file costs a fraction of a millisecond.
const SCAN_LIMIT: usize = 1_000_000;

/// Opening and closing characters of the bracket kinds that are matched.
const PAIRS: [(char, char); 3] = [('(', ')'), ('[', ']'), ('{', '}')];

impl Document {
    /// The positions of a bracket next to `position` and of its partner,
    /// first the earlier one. The bracket before `position` wins over the one
    /// after it. Only brackets of the same kind count for nesting; brackets
    /// in strings and comments count like all others.
    pub fn bracket_pair(&self, position: usize) -> Option<(usize, usize)> {
        let text = self.text.slice(..);
        let before = position
            .checked_sub(1)
            .filter(|&at| is_bracket(text.char(at)));
        let after = (position < text.len_chars())
            .then_some(position)
            .filter(|&at| is_bracket(text.char(at)));
        let at = before.or(after)?;
        let partner = partner_of(&text, at)?;
        Some((at.min(partner), at.max(partner)))
    }
}

fn is_bracket(ch: char) -> bool {
    PAIRS.iter().any(|&(open, close)| ch == open || ch == close)
}

/// Scans from the bracket at `at` towards its partner, counting nesting.
fn partner_of(text: &RopeSlice<'_>, at: usize) -> Option<usize> {
    let bracket = text.char(at);
    let &(open, close) = PAIRS
        .iter()
        .find(|&&(open, close)| bracket == open || bracket == close)?;
    let mut depth = 0usize;
    if bracket == open {
        for (offset, ch) in text.chars_at(at + 1).take(SCAN_LIMIT).enumerate() {
            if ch == open {
                depth += 1;
            } else if ch == close {
                if depth == 0 {
                    return Some(at + 1 + offset);
                }
                depth -= 1;
            }
        }
    } else {
        let mut chars = text.chars_at(at);
        for offset in 1..=SCAN_LIMIT.min(at) {
            let ch = chars.prev()?;
            if ch == close {
                depth += 1;
            } else if ch == open {
                if depth == 0 {
                    return Some(at - offset);
                }
                depth -= 1;
            }
        }
    }
    None
}
