//! Number sequences for every cursor (GOAL.md, M23), as the column editor
//! of Notepad++ inserts them.

use crate::document::Document;
use crate::history::EditKind;
use crate::transaction::Change;

/// The base numbers are written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NumberBase {
    #[default]
    Decimal,
    /// With the digits `A` to `F` in capitals.
    Hexadecimal,
    Octal,
    Binary,
}

/// How shorter numbers are filled up to the width of the widest one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NumberPadding {
    #[default]
    None,
    /// Zeros after the sign: `08`, `-1`, `09`.
    Zeros,
    /// Spaces in front, so the numbers align on the right.
    Spaces,
}

/// Numbers from `start`, `step` apart, each `repeat` times.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumberSequence {
    pub start: i64,
    pub step: i64,
    /// How many cursors get the same number before the next; at least 1.
    pub repeat: usize,
    pub base: NumberBase,
    pub padding: NumberPadding,
}

impl Default for NumberSequence {
    /// 1, 2, 3 …
    fn default() -> Self {
        Self {
            start: 1,
            step: 1,
            repeat: 1,
            base: NumberBase::Decimal,
            padding: NumberPadding::None,
        }
    }
}

impl NumberSequence {
    /// The first `count` numbers as text. Numbers stop at the limits of
    /// a 64-bit integer instead of wrapping around.
    pub fn numbers(&self, count: usize) -> Vec<String> {
        let repeat = self.repeat.max(1);
        let written: Vec<String> = (0..count)
            .map(|index| {
                let steps = i64::try_from(index / repeat).unwrap_or(i64::MAX);
                let value = self.start.saturating_add(self.step.saturating_mul(steps));
                self.write(value)
            })
            .collect();
        let width = written.iter().map(String::len).max().unwrap_or(0);
        written
            .into_iter()
            .map(|number| self.pad(number, width))
            .collect()
    }

    fn write(&self, value: i64) -> String {
        let sign = if value < 0 { "-" } else { "" };
        let magnitude = value.unsigned_abs();
        let digits = match self.base {
            NumberBase::Decimal => magnitude.to_string(),
            NumberBase::Hexadecimal => format!("{magnitude:X}"),
            NumberBase::Octal => format!("{magnitude:o}"),
            NumberBase::Binary => format!("{magnitude:b}"),
        };
        format!("{sign}{digits}")
    }

    fn pad(&self, number: String, width: usize) -> String {
        let missing = width - number.len();
        match self.padding {
            NumberPadding::None => number,
            NumberPadding::Spaces => format!("{}{number}", " ".repeat(missing)),
            NumberPadding::Zeros => match number.strip_prefix('-') {
                Some(digits) => format!("-{}{digits}", "0".repeat(missing)),
                None => format!("{}{number}", "0".repeat(missing)),
            },
        }
    }
}

impl Document {
    /// Replaces every selection with the next number of `sequence`, in
    /// the order of the text, as one undo step.
    pub(crate) fn insert_numbers(&mut self, sequence: &NumberSequence) -> bool {
        let mut ranges: Vec<(usize, usize)> = self
            .selections
            .iter()
            .map(|selection| (selection.start(), selection.end()))
            .collect();
        ranges.sort_unstable();
        let numbers = sequence.numbers(ranges.len());
        self.replace_each(EditKind::Other, false, |_, selection| {
            let at = ranges
                .binary_search(&(selection.start(), selection.end()))
                .unwrap_or(0);
            Change {
                start: selection.start(),
                end: selection.end(),
                text: numbers[at].clone(),
            }
        })
    }
}
