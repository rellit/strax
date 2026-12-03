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
    Query::new(query).find(candidate, &mut Scratch::default(), true)
}

/// The best `limit` candidates for `query` with their index, best first.
/// Equal scores go to the shorter candidate, then to the earlier one.
pub fn rank_matches<'a>(
    query: &str,
    candidates: impl IntoIterator<Item = &'a str>,
    limit: usize,
) -> Vec<(usize, FuzzyMatch)> {
    let query = Query::new(query);
    let candidates: Vec<&str> = candidates.into_iter().collect();
    // One set of buffers for all candidates, and positions only for the
    // ones that are shown: with a short query nearly every candidate
    // matches.
    let mut scratch = Scratch::default();
    let mut found: Vec<(i32, usize, usize)> = candidates
        .iter()
        .enumerate()
        .filter_map(|(index, candidate)| {
            query
                .find(candidate, &mut scratch, false)
                .map(|found| (found.score, candidate.len(), index))
        })
        .collect();
    let order = |a: &(i32, usize, usize), b: &(i32, usize, usize)| {
        b.0.cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2))
    };
    if limit < found.len() {
        found.select_nth_unstable_by(limit, order);
        found.truncate(limit);
    }
    found.sort_unstable_by(order);
    found
        .into_iter()
        .filter_map(|(_, _, index)| {
            let found = query.find(candidates[index], &mut scratch, true)?;
            Some((index, found))
        })
        .collect()
}

/// A query split into words, each as typed and in lower case.
struct Query {
    words: Vec<(Vec<char>, Vec<char>)>,
}

impl Query {
    fn new(query: &str) -> Self {
        let words = query
            .split_whitespace()
            .map(|word| {
                let chars: Vec<char> = word.chars().collect();
                let lower = chars.iter().map(|&ch| lower_case(ch)).collect();
                (chars, lower)
            })
            .collect();
        Self { words }
    }

    /// The match, with `positions` only when asked for.
    fn find(&self, candidate: &str, scratch: &mut Scratch, positions: bool) -> Option<FuzzyMatch> {
        // Most candidates do not match at all; rule them out before building
        // the score tables.
        if !self
            .words
            .iter()
            .all(|(_, lower)| contains_in_order(lower, candidate))
        {
            return None;
        }
        let mut found = FuzzyMatch {
            score: 0,
            positions: Vec::new(),
        };
        if self.words.is_empty() {
            return Some(found);
        }
        scratch.fill(candidate);
        for (word, lower) in &self.words {
            let (score, at) = scratch.match_word(word, lower, positions)?;
            found.score += score;
            found.positions.extend(at);
        }
        found.positions.sort_unstable();
        found.positions.dedup();
        Some(found)
    }
}

/// One candidate split into characters, with lower case and bonuses, plus
/// the score tables; reused from candidate to candidate.
#[derive(Default)]
struct Scratch {
    chars: Vec<char>,
    lower: Vec<char>,
    bonus: Vec<i32>,
    /// Index of the first character of the file name.
    name_start: usize,
    scores: Vec<i32>,
    from: Vec<usize>,
}

impl Scratch {
    fn fill(&mut self, text: &str) {
        self.chars.clear();
        self.chars.extend(text.chars());
        self.lower.clear();
        self.lower
            .extend(self.chars.iter().map(|&ch| lower_case(ch)));
        self.bonus.clear();
        let mut previous = None;
        for &ch in &self.chars {
            self.bonus.push(bonus_at(previous, ch));
            previous = Some(ch);
        }
        self.name_start = self
            .chars
            .iter()
            .rposition(|&ch| is_separator(ch))
            .map_or(0, |index| index + 1);
    }

    /// One query word: inside the file name if possible, else anywhere.
    /// Score and, when asked for, the positions.
    fn match_word(
        &mut self,
        query: &[char],
        lower_query: &[char],
        positions: bool,
    ) -> Option<(i32, Vec<usize>)> {
        if let Some((score, at)) = self.best_match(query, lower_query, self.name_start, positions) {
            return Some((score + IN_FILE_NAME, at));
        }
        self.best_match(query, lower_query, 0, positions)
    }

    /// The best-scoring placement of `query` in `chars[start..]`.
    fn best_match(
        &mut self,
        query: &[char],
        lower_query: &[char],
        start: usize,
        want_positions: bool,
    ) -> Option<(i32, Vec<usize>)> {
        if !is_subsequence(lower_query, &self.lower[start..]) {
            return None;
        }
        let len = self.chars.len();
        // scores[i * len + j]: best score with query[i] matched at chars[j];
        // from[i * len + j]: where query[i - 1] was matched then.
        self.scores.clear();
        self.scores.resize(query.len() * len, NONE);
        self.from.clear();
        self.from.resize(query.len() * len, 0);
        let (scores, from) = (&mut self.scores, &mut self.from);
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
                let same_case = if self.chars[j] == query[i] {
                    SAME_CASE
                } else {
                    0
                };
                let own = MATCH + self.bonus[j] + same_case;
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
        if !want_positions {
            return Some((score, Vec::new()));
        }
        let mut positions = vec![0; query.len()];
        for i in (0..query.len()).rev() {
            positions[i] = at;
            at = from[i * len + at];
        }
        Some((score, positions))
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

/// Whether the lower-case letters of `word` appear in `text` in order,
/// ignoring case.
fn contains_in_order(word: &[char], text: &str) -> bool {
    let mut rest = text.chars().map(lower_case);
    word.iter().all(|&wanted| rest.any(|ch| ch == wanted))
}

fn is_subsequence(query: &[char], text: &[char]) -> bool {
    let mut rest = text.iter();
    query.iter().all(|wanted| rest.any(|ch| ch == wanted))
}
