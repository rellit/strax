//! Search and replace: plain text or regular expressions, optionally case
//! sensitive and for whole words only.

use std::fmt;
use std::ops::Range;

use regex::{Regex, RegexBuilder};

use crate::document::Document;
use crate::history::EditKind;
use crate::selection::{Selection, Selections};
use crate::transaction::Change;
use crate::word::{CharClass, class};

/// Compiled patterns may use at most this much memory; larger ones are
/// refused instead of slowing everything down.
const PATTERN_SIZE_LIMIT: usize = 16 * 1024 * 1024;

/// What to search for.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct SearchQuery {
    pub pattern: String,
    /// The pattern is a regular expression (Rust `regex` syntax); otherwise
    /// it is literal text.
    pub regex: bool,
    pub match_case: bool,
    /// Only matches with no word character directly before or after.
    pub whole_word: bool,
}

/// Why a query cannot be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchError {
    EmptyPattern,
    /// The regular expression does not compile; the message says why.
    InvalidPattern(String),
}

impl fmt::Display for SearchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyPattern => write!(f, "the search text is empty"),
            Self::InvalidPattern(message) => write!(f, "invalid regular expression: {message}"),
        }
    }
}

impl std::error::Error for SearchError {}

/// A compiled query, ready to search text.
#[derive(Debug, Clone)]
pub struct Matcher {
    regex: Regex,
    whole_word: bool,
    /// Replacements are taken literally (plain text search).
    literal: bool,
}

impl SearchQuery {
    /// Compiles the query. `^` and `$` match at every line, also before CRLF.
    pub fn compile(&self) -> Result<Matcher, SearchError> {
        if self.pattern.is_empty() {
            return Err(SearchError::EmptyPattern);
        }
        let pattern = if self.regex {
            self.pattern.clone()
        } else {
            regex::escape(&self.pattern)
        };
        let regex = RegexBuilder::new(&pattern)
            .case_insensitive(!self.match_case)
            .multi_line(true)
            .crlf(true)
            .size_limit(PATTERN_SIZE_LIMIT)
            .build()
            .map_err(|error| SearchError::InvalidPattern(error.to_string()))?;
        Ok(Matcher {
            regex,
            whole_word: self.whole_word,
            literal: !self.regex,
        })
    }
}

impl Matcher {
    /// Byte ranges of all matches in `text`, in order.
    pub fn find_in<'t>(&'t self, text: &'t str) -> impl Iterator<Item = Range<usize>> + 't {
        self.regex
            .find_iter(text)
            .map(|found| found.range())
            .filter(move |range| !self.whole_word || is_whole_word(text, range))
    }

    /// The text that replaces the match at `range` in `text`. In regex mode
    /// `$1`, `${name}` and `$$` are expanded; plain text replaces literally.
    pub fn replacement(&self, text: &str, range: Range<usize>, replacement: &str) -> String {
        if self.literal {
            return replacement.to_string();
        }
        // Searching from the match start finds the same match again, now
        // with its groups (look-arounds still see the text before it).
        match self.regex.captures_at(text, range.start) {
            Some(captures) => {
                let mut expanded = String::new();
                captures.expand(replacement, &mut expanded);
                expanded
            }
            None => replacement.to_string(),
        }
    }
}

fn is_whole_word(text: &str, range: &Range<usize>) -> bool {
    let is_word = |ch: Option<char>| ch.is_some_and(|ch| class(ch) == CharClass::Word);
    !is_word(text[..range.start].chars().next_back()) && !is_word(text[range.end..].chars().next())
}

impl Document {
    /// Char ranges of all matches.
    pub fn find_all(&self, query: &SearchQuery) -> Result<Vec<Range<usize>>, SearchError> {
        let matcher = query.compile()?;
        let snapshot = self.snapshot();
        Ok(matcher
            .find_in(&snapshot)
            .map(|range| self.text.byte_to_char(range.start)..self.text.byte_to_char(range.end))
            .collect())
    }

    /// How many matches the document has.
    pub fn count_matches(&self, query: &SearchQuery) -> Result<usize, SearchError> {
        let matcher = query.compile()?;
        let snapshot = self.snapshot();
        Ok(matcher.find_in(&snapshot).count())
    }

    /// Selects the first match after the primary selection, wrapping around
    /// to the first match of the document.
    pub(crate) fn find_next(&mut self, query: &SearchQuery) -> bool {
        let Ok(matches) = self.find_all(query) else {
            return false;
        };
        let current = self.selections.primary().range();
        let next = matches
            .iter()
            .find(|found| found.start >= current.end && **found != current)
            .or_else(|| matches.first());
        self.select_match(next.cloned())
    }

    /// Selects the last match before the primary selection, wrapping around
    /// to the last match of the document.
    pub(crate) fn find_previous(&mut self, query: &SearchQuery) -> bool {
        let Ok(matches) = self.find_all(query) else {
            return false;
        };
        let current = self.selections.primary().range();
        let previous = matches
            .iter()
            .rev()
            .find(|found| found.end <= current.start && **found != current)
            .or_else(|| matches.last());
        self.select_match(previous.cloned())
    }

    fn select_match(&mut self, found: Option<Range<usize>>) -> bool {
        let Some(found) = found else {
            return false;
        };
        let selections = Selections::single(Selection {
            anchor: found.start,
            head: found.end,
            goal_column: None,
        });
        if selections == self.selections {
            return false;
        }
        self.selections = selections;
        self.history.seal();
        true
    }

    /// Replaces the match the primary selection covers exactly, then selects
    /// the next match. Without a selected match it only selects the next one.
    pub(crate) fn replace_next(&mut self, query: &SearchQuery, replacement: &str) -> bool {
        let Ok(matcher) = query.compile() else {
            return false;
        };
        let current = self.selections.primary().range();
        let snapshot = self.snapshot();
        let bytes = self.text.char_to_byte(current.start)..self.text.char_to_byte(current.end);
        let selected = matcher.find_in(&snapshot).any(|found| found == bytes);
        if !selected {
            return self.find_next(query);
        }
        let text = matcher.replacement(&snapshot, bytes, replacement);
        let change = Change {
            start: current.start,
            end: current.end,
            text,
        };
        self.transact(EditKind::Other, false, vec![change], |applied, _| {
            Selections::single(Selection::cursor(applied.end_of(0)))
        });
        self.find_next(query);
        true
    }

    /// Replaces every match as one undo step and returns how many there
    /// were. Selections keep their place relative to the text around them.
    pub fn replace_all(
        &mut self,
        query: &SearchQuery,
        replacement: &str,
    ) -> Result<usize, SearchError> {
        let matcher = query.compile()?;
        let snapshot = self.snapshot();
        let changes: Vec<Change> = matcher
            .find_in(&snapshot)
            .map(|found| Change {
                start: self.text.byte_to_char(found.start),
                end: self.text.byte_to_char(found.end),
                text: matcher.replacement(&snapshot, found, replacement),
            })
            .collect();
        let count = changes.len();
        if count > 0 {
            self.transact(EditKind::Other, false, changes, |applied, before| {
                let mapped = before
                    .iter()
                    .map(|selection| applied.map_selection(selection))
                    .collect();
                Selections::with_primary(mapped, before.primary_index())
            });
            self.revision += 1;
        }
        Ok(count)
    }
}
