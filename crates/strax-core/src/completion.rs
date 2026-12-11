//! Word completion (GOAL.md, M26): the words of the document that start
//! with the letters before the cursor. No AI and no language server; only
//! the text near the cursor is read, so a large file stays fast.

use std::collections::HashSet;

use crate::document::Document;
use crate::history::EditKind;
use crate::selection::Selection;
use crate::transaction::Change;
use crate::word::{CharClass, class};

/// Words offered for the letters before the primary cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordCompletion {
    /// The letters typed of the word.
    pub prefix: String,
    /// Words that start with them, ignoring case, nearest to the cursor
    /// first.
    pub words: Vec<String>,
}

/// How many words are offered at most.
const MAX_WORDS: usize = 12;
/// How many characters around the cursor are read at most, line by line
/// outwards; enough for the neighbourhood, cheap on every key.
const SCAN_BUDGET: usize = 200_000;

fn is_word(ch: char) -> bool {
    class(ch) == CharClass::Word
}

impl Document {
    /// The words of the text that start with the letters before the
    /// primary cursor, when there are at least `min_prefix` of them and
    /// the cursor is at the end of a word. `None` without any.
    pub fn word_completion(&self, min_prefix: usize) -> Option<WordCompletion> {
        let primary = self.selections.primary();
        if !primary.is_empty() || self.text.get_char(primary.head).is_some_and(is_word) {
            return None;
        }
        let head = primary.head;
        let start = self.typed_word_start(head);
        let prefix_len = head - start;
        if prefix_len == 0 || prefix_len < min_prefix {
            return None;
        }
        let prefix = self.text.slice(start..head).to_string();
        let words = self.words_near(self.text.char_to_line(head), &prefix, prefix_len);
        (!words.is_empty()).then_some(WordCompletion { prefix, words })
    }

    /// Replaces the letters before every cursor with `word` where they
    /// start it (ignoring case), as one undo step. Other cursors stay.
    pub(crate) fn complete_word(&mut self, word: &str) -> bool {
        let folded = word.to_lowercase();
        let fits = |document: &Self, selection: &Selection| {
            let head = selection.head;
            let start = document.typed_word_start(head);
            let typed = document.text.slice(start..head).to_string().to_lowercase();
            (selection.is_empty() && start < head && folded.starts_with(&typed)).then_some(start)
        };
        if !self
            .selections
            .iter()
            .any(|selection| fits(self, selection).is_some())
        {
            return false;
        }
        self.replace_each(EditKind::Other, false, |document, selection| {
            match fits(document, selection) {
                Some(start) => Change {
                    start,
                    end: selection.head,
                    text: word.to_string(),
                },
                None => Change::delete(selection.head, selection.head),
            }
        })
    }

    /// Where the word ends at `head` begins.
    fn typed_word_start(&self, head: usize) -> usize {
        let mut chars = self.text.chars_at(head);
        let mut start = head;
        while chars.prev().is_some_and(is_word) {
            start -= 1;
        }
        start
    }

    /// Up to [`MAX_WORDS`] distinct words longer than the prefix that
    /// start with it, from the cursor line outwards.
    fn words_near(&self, line: usize, prefix: &str, prefix_len: usize) -> Vec<String> {
        let folded = prefix.to_lowercase();
        let mut seen = HashSet::new();
        let mut words = Vec::new();
        let mut budget = SCAN_BUDGET;
        for index in lines_outwards(line, self.len_lines()) {
            let text = self.line(index).text;
            for word in text.split(|ch: char| !is_word(ch)) {
                if word.chars().nth(prefix_len).is_none()
                    || !word.to_lowercase().starts_with(&folded)
                    || !seen.insert(word.to_string())
                {
                    continue;
                }
                words.push(word.to_string());
                if words.len() == MAX_WORDS {
                    return words;
                }
            }
            budget = budget.saturating_sub(text.len());
            if budget == 0 {
                break;
            }
        }
        words
    }
}

/// `line`, then the lines above and below it in turns.
fn lines_outwards(line: usize, len: usize) -> impl Iterator<Item = usize> {
    (0..len.max(line + 1) * 2).filter_map(move |step| {
        let distance = step.div_ceil(2);
        if step % 2 == 1 {
            line.checked_sub(distance)
        } else {
            Some(line + distance).filter(|&index| index < len)
        }
    })
}
