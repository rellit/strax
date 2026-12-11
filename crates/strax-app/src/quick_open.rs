//! Quick open (Ctrl+P): a file of the folder by a few letters of its path,
//! ranked with [`strax_core::rank_matches`], or a recent file when the
//! window has no folder. Ranking runs on a thread of its own; the results
//! of a query that was typed over are dropped.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use strax_core::rank_matches;

use crate::row_window::{RowWindow, step_selection};

/// How many files are offered for one query.
pub const CHOICE_LIMIT: usize = 100;

/// How many files of a folder are listed at most; more are left out (the
/// list says so).
pub const FILE_LIMIT: usize = 100_000;

/// A file offered, split into name and folder, with the characters the
/// query matched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    /// The index of the file among the candidates.
    pub index: usize,
    pub name: String,
    /// The folder part without the separator at its end; empty for a file
    /// at the top.
    pub folder: String,
    /// Indices of matched characters (not bytes) in `name`.
    pub name_marks: Vec<usize>,
    /// Indices of matched characters in `folder`.
    pub folder_marks: Vec<usize>,
}

impl Choice {
    /// The candidate at `index` with the matched character `positions`.
    fn new(index: usize, candidate: &str, positions: &[usize]) -> Self {
        let split = candidate.rfind(std::path::is_separator);
        let (folder, name) = match split {
            Some(at) => (&candidate[..at], &candidate[at + 1..]),
            None => ("", candidate),
        };
        // The separator is one character; the name starts after it.
        let folder_chars = folder.chars().count();
        let name_start = if split.is_some() { folder_chars + 1 } else { 0 };
        Self {
            index,
            name: name.to_string(),
            folder: folder.to_string(),
            name_marks: positions
                .iter()
                .filter(|position| **position >= name_start)
                .map(|position| position - name_start)
                .collect(),
            folder_marks: positions
                .iter()
                .copied()
                .filter(|position| *position < folder_chars)
                .collect(),
        }
    }
}

impl Choice {
    /// A candidate that is a name as a whole, such as a definition.
    fn whole(index: usize, candidate: &str, positions: &[usize]) -> Self {
        Self {
            index,
            name: candidate.to_string(),
            folder: String::new(),
            name_marks: positions.to_vec(),
            folder_marks: Vec::new(),
        }
    }
}

/// The definitions to offer in the function list (GOAL.md, M30) for
/// `query`, at most `limit`: while nothing is typed all of them in the
/// order of the file, else the best matches of their names first. A name
/// is not split at slashes as a path is.
pub fn definition_choices(names: &[String], query: &str, limit: usize) -> Vec<Choice> {
    if query.trim().is_empty() {
        let first = names.iter().take(limit).enumerate();
        return first
            .map(|(index, name)| Choice::whole(index, name, &[]))
            .collect();
    }
    rank_matches(query, names.iter().map(String::as_str), limit)
        .into_iter()
        .map(|(index, found)| Choice::whole(index, &names[index], &found.positions))
        .collect()
}

/// The files to offer for `query`, best first, at most `limit`. Without a
/// query (only spaces) the `preferred` candidates come first, such as the
/// recent files, then the others in their order.
pub fn choices(
    candidates: &[String],
    query: &str,
    preferred: &[usize],
    limit: usize,
) -> Vec<Choice> {
    if query.trim().is_empty() {
        let mut taken = vec![false; candidates.len()];
        let mut found = Vec::new();
        let order = preferred
            .iter()
            .copied()
            .chain(0..candidates.len())
            .filter(|index| *index < candidates.len());
        for index in order {
            if found.len() == limit {
                break;
            }
            if !std::mem::replace(&mut taken[index], true) {
                found.push(Choice::new(index, &candidates[index], &[]));
            }
        }
        return found;
    }
    rank_matches(query, candidates.iter().map(String::as_str), limit)
        .into_iter()
        .map(|(index, found)| Choice::new(index, &candidates[index], &found.positions))
        .collect()
}

/// The indices of `wanted` among `candidates`, in the order of `wanted`;
/// paths that are not candidates are left out.
pub fn indices_of(candidates: &[String], wanted: &[String]) -> Vec<usize> {
    if wanted.is_empty() {
        return Vec::new();
    }
    let index: HashMap<&str, usize> = candidates
        .iter()
        .enumerate()
        .map(|(position, path)| (path.as_str(), position))
        .collect();
    wanted
        .iter()
        .filter_map(|path| index.get(path.as_str()).copied())
        .collect()
}

/// The `paths` below `root`, written as the file list of the folder
/// writes them (relative, `/` between folders); others are left out.
pub fn paths_below(root: &Path, paths: &[PathBuf]) -> Vec<String> {
    paths
        .iter()
        .filter_map(|path| path.strip_prefix(root).ok())
        .map(|relative| {
            relative
                .components()
                .map(|part| part.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/")
        })
        .collect()
}

/// `text` in runs of marked and unmarked characters; `marks` are
/// ascending character indices.
pub fn marked_runs<'a>(text: &'a str, marks: &[usize]) -> Vec<(&'a str, bool)> {
    let mut runs: Vec<(&'a str, bool)> = Vec::new();
    let mut marks = marks.iter().peekable();
    let mut start = 0;
    let mut current = None;
    for (index, (byte, _)) in text.char_indices().enumerate() {
        while marks.next_if(|mark| **mark < index).is_some() {}
        let marked = marks.next_if(|mark| **mark == index).is_some();
        match current {
            Some(state) if state != marked => {
                runs.push((&text[start..byte], state));
                start = byte;
                current = Some(marked);
            }
            None => current = Some(marked),
            _ => {}
        }
    }
    if let Some(state) = current {
        runs.push((&text[start..], state));
    }
    runs
}

/// The state of an open quick open: what was typed, the files offered for
/// it and the selected one.
#[derive(Debug, Clone, Default)]
pub struct QuickOpen {
    query: String,
    /// Counts the queries; results carry the number of theirs.
    generation: u64,
    choices: Vec<Choice>,
    selected: Option<usize>,
    /// The rows shown.
    pub scroll: RowWindow,
}

impl QuickOpen {
    pub fn query(&self) -> &str {
        &self.query
    }

    /// A new query; returns its number for [`QuickOpen::accept`].
    pub fn set_query(&mut self, query: String) -> u64 {
        self.query = query;
        self.generation += 1;
        self.generation
    }

    /// The number of the current query.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Takes the files ranked for query number `generation`, unless another
    /// query was typed since. The best one is selected.
    pub fn accept(&mut self, generation: u64, choices: Vec<Choice>) -> bool {
        if generation != self.generation {
            return false;
        }
        self.choices = choices;
        self.selected = (!self.choices.is_empty()).then_some(0);
        self.scroll.reset();
        true
    }

    pub fn choices(&self) -> &[Choice] {
        &self.choices
    }

    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    pub fn selected_choice(&self) -> Option<&Choice> {
        self.choices.get(self.selected?)
    }

    /// Moves the selection by `step` rows; `visible` rows are shown.
    pub fn step(&mut self, step: isize, visible: usize) {
        let total = self.choices.len();
        self.selected = step_selection(self.selected, step, total);
        if let Some(row) = self.selected {
            self.scroll.reveal(row, visible, total);
        }
    }

    /// Selects `row` and scrolls it into view; `visible` rows are shown.
    pub fn select_shown(&mut self, row: usize, visible: usize) {
        let total = self.choices.len();
        if row < total {
            self.selected = Some(row);
            self.scroll.reveal(row, visible, total);
        }
    }

    /// Selects a row (the mouse is over it).
    pub fn select(&mut self, row: usize) {
        if row < self.choices.len() {
            self.selected = Some(row);
        }
    }
}
