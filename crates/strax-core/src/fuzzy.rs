//! Fuzzy matching for quick open: a query matches a path when its letters
//! appear in it in order. Matches in the file name, at word starts and in a
//! row score higher; gaps cost a little.

/// A query found in a candidate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FuzzyMatch {
    /// Higher is better; scores are comparable only for the same query.
    pub score: i32,
    /// Character (not byte) indices of the matched characters, ascending,
    /// for highlighting.
    pub positions: Vec<usize>,
}

const MATCH: i32 = 16;
/// At the start of the path or right after a folder separator.
const SEGMENT_START: i32 = 12;
/// After `_`, `-`, `.`, a space, or at a capital letter after a small one.
const WORD_START: i32 = 8;
/// Directly after the previous matched character.
const CONSECUTIVE: i32 = 12;
const GAP_START: i32 = 3;
const GAP_EXTENSION: i32 = 1;
const SAME_CASE: i32 = 1;
/// The whole query word lies in the file name.
const IN_FILE_NAME: i32 = 64;
const NONE: i32 = i32::MIN / 2;

/// Matches `query` against `candidate`. Words of the query separated by
/// spaces may match anywhere in any order; each must match. An empty query
/// matches everything with score 0.
pub fn fuzzy_match(query: &str, candidate: &str) -> Option<FuzzyMatch> {
    let mut words = query.split_whitespace().peekable();
    if words.peek().is_none() {
        return Some(FuzzyMatch {
            score: 0,
            positions: Vec::new(),
        });
    }
    // Most candidates do not match at all; rule them out before building
    // the score tables.
    if !query
        .split_whitespace()
        .all(|word| contains_in_order(word, candidate))
    {
        return None;
    }
    let text = Candidate::new(candidate);
    let mut score = 0;
    let mut positions = Vec::new();
    for word in words {
        let found = text.match_word(word)?;
        score += found.score;
        positions.extend(found.positions);
    }
    positions.sort_unstable();
    positions.dedup();
    Some(FuzzyMatch { score, positions })
}

/// The best `limit` candidates for `query` with their index, best first.
/// Equal scores go to the shorter candidate, then to the earlier one.
pub fn rank_matches<'a>(
    query: &str,
    candidates: impl IntoIterator<Item = &'a str>,
    limit: usize,
) -> Vec<(usize, FuzzyMatch)> {
    let mut found: Vec<(usize, usize, FuzzyMatch)> = candidates
        .into_iter()
        .enumerate()
        .filter_map(|(index, candidate)| {
            fuzzy_match(query, candidate).map(|found| (index, candidate.len(), found))
        })
        .collect();
    let order = |a: &(usize, usize, FuzzyMatch), b: &(usize, usize, FuzzyMatch)| {
        b.2.score
            .cmp(&a.2.score)
            .then(a.1.cmp(&b.1))
            .then(a.0.cmp(&b.0))
    };
    if limit < found.len() {
        found.select_nth_unstable_by(limit, order);
        found.truncate(limit);
    }
    found.sort_unstable_by(order);
    found
        .into_iter()
        .map(|(index, _, found)| (index, found))
        .collect()
}

/// A candidate split into characters, with lower case and bonuses.
struct Candidate {
    chars: Vec<char>,
    lower: Vec<char>,
    bonus: Vec<i32>,
    /// Index of the first character of the file name.
    name_start: usize,
}

impl Candidate {
    fn new(text: &str) -> Self {
        let chars: Vec<char> = text.chars().collect();
        let lower = chars.iter().map(|&ch| lower_case(ch)).collect();
        let bonus = (0..chars.len())
            .map(|index| bonus_at(index.checked_sub(1).map(|i| chars[i]), chars[index]))
            .collect();
        let name_start = chars
            .iter()
            .rposition(|&ch| is_separator(ch))
            .map_or(0, |index| index + 1);
        Self {
            chars,
            lower,
            bonus,
            name_start,
        }
    }

    /// One query word: inside the file name if possible, else anywhere.
    fn match_word(&self, word: &str) -> Option<FuzzyMatch> {
        let query: Vec<char> = word.chars().collect();
        if let Some(mut found) = self.best_match(&query, self.name_start) {
            found.score += IN_FILE_NAME;
            return Some(found);
        }
        self.best_match(&query, 0)
    }

    /// The best-scoring placement of `query` in `chars[start..]`.
    fn best_match(&self, query: &[char], start: usize) -> Option<FuzzyMatch> {
        let lower_query: Vec<char> = query.iter().map(|&ch| lower_case(ch)).collect();
        if !is_subsequence(&lower_query, &self.lower[start..]) {
            return None;
        }
        let len = self.chars.len();
        // scores[i * len + j]: best score with query[i] matched at chars[j];
        // from[i * len + j]: where query[i - 1] was matched then.
        let mut scores = vec![NONE; query.len() * len];
        let mut from = vec![0usize; query.len() * len];
        for (i, &wanted) in lower_query.iter().enumerate() {
            let row = i * len;
            // Best predecessor more than one column back, with its gap cost.
            let mut carry: Option<(i32, usize)> = None;
            for j in start..len {
                if i > 0 {
                    if let Some((score, _)) = carry.as_mut() {
                        *score -= GAP_EXTENSION;
                    }
                    if j >= start + 2 {
                        let previous = scores[row - len + j - 2];
                        if previous > NONE && carry.is_none_or(|(c, _)| previous - GAP_START > c) {
                            carry = Some((previous - GAP_START, j - 2));
                        }
                    }
                }
                if self.lower[j] != wanted {
                    continue;
                }
                let own = MATCH
                    + self.bonus[j]
                    + if self.chars[j] == query[i] {
                        SAME_CASE
                    } else {
                        0
                    };
                if i == 0 {
                    scores[row + j] = own;
                    continue;
                }
                let mut best = carry;
                if j > start {
                    let previous = scores[row - len + j - 1];
                    if previous > NONE && best.is_none_or(|(b, _)| previous + CONSECUTIVE >= b) {
                        best = Some((previous + CONSECUTIVE, j - 1));
                    }
                }
                if let Some((score, at)) = best {
                    scores[row + j] = score + own;
                    from[row + j] = at;
                }
            }
        }
        let last = (query.len() - 1) * len;
        let (mut at, score) = (start..len)
            .map(|j| (j, scores[last + j]))
            .filter(|&(_, score)| score > NONE)
            .max_by_key(|&(j, score)| (score, std::cmp::Reverse(j)))?;
        let mut positions = vec![0; query.len()];
        for i in (0..query.len()).rev() {
            positions[i] = at;
            at = from[i * len + at];
        }
        Some(FuzzyMatch { score, positions })
    }
}

fn lower_case(ch: char) -> char {
    if ch.is_ascii() {
        ch.to_ascii_lowercase()
    } else {
        ch.to_lowercase().next().unwrap_or(ch)
    }
}

fn is_separator(ch: char) -> bool {
    ch == '/' || ch == '\\'
}

fn bonus_at(previous: Option<char>, ch: char) -> i32 {
    match previous {
        None => SEGMENT_START,
        Some(previous) if is_separator(previous) => SEGMENT_START,
        Some(previous) if !previous.is_alphanumeric() => WORD_START,
        Some(previous) if previous.is_lowercase() && ch.is_uppercase() => WORD_START,
        Some(previous) if !previous.is_numeric() && ch.is_numeric() => WORD_START,
        Some(_) => 0,
    }
}

/// Whether the letters of `word` appear in `text` in order, ignoring case.
fn contains_in_order(word: &str, text: &str) -> bool {
    let mut rest = text.chars().map(lower_case);
    word.chars()
        .map(lower_case)
        .all(|wanted| rest.any(|ch| ch == wanted))
}

fn is_subsequence(query: &[char], text: &[char]) -> bool {
    let mut rest = text.iter();
    query.iter().all(|wanted| rest.any(|ch| ch == wanted))
}
