//! Find in files: the matches of a search over the folder
//! ([`strax_core::search_folder`]), grouped by file into the rows of a
//! list. A file row names the file and its number of matches; each match
//! row shows its line with the match marked. The selection moves over the
//! matches only.

use std::path::{Path, PathBuf};

use strax_core::FileMatch;

use crate::locale::{tr, trf};
use crate::row_window::{RowWindow, step_selection};

/// A search stops after this many matches: more cannot be read through,
/// and every match costs memory.
pub const MATCH_LIMIT: usize = 10_000;

/// The matches in one file.
#[derive(Debug, Clone)]
struct FileResults {
    path: PathBuf,
    /// The path below the root, with `/` between folders.
    relative: String,
    matches: Vec<FileMatch>,
}

/// One row of the result list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultRow<'a> {
    /// A file with its path below the root and its number of matches.
    File {
        relative: &'a str,
        matches: usize,
    },
    Match(&'a FileMatch),
}

/// The results of one search, in the order they were found.
#[derive(Debug, Clone)]
pub struct Results {
    root: PathBuf,
    files: Vec<FileResults>,
    /// File and, for a match row, the match in it.
    rows: Vec<(usize, Option<usize>)>,
    selected: Option<usize>,
    matches: usize,
    /// The search stopped at [`MATCH_LIMIT`].
    capped: bool,
    /// The rows shown.
    pub scroll: RowWindow,
}

impl Results {
    /// No results yet for a search below `root`.
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            files: Vec::new(),
            rows: Vec::new(),
            selected: None,
            matches: 0,
            capped: false,
            scroll: RowWindow::default(),
        }
    }

    /// Adds a match. Matches arrive file by file, so a match in another
    /// file than the last starts a new file row.
    pub fn push(&mut self, found: FileMatch) {
        let same_file = self
            .files
            .last()
            .is_some_and(|file| file.path == found.path);
        if !same_file {
            let relative = relative_path(&self.root, &found.path);
            self.rows.push((self.files.len(), None));
            self.files.push(FileResults {
                path: found.path.clone(),
                relative,
                matches: Vec::new(),
            });
        }
        let file = self.files.len() - 1;
        let matches = &mut self.files[file].matches;
        matches.push(found);
        self.rows.push((file, Some(matches.len() - 1)));
        self.matches += 1;
    }

    /// The search ended; `capped` when it stopped at the limit.
    pub fn finish(&mut self, capped: bool) {
        self.capped = capped;
    }

    /// The number of rows.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn row(&self, index: usize) -> Option<ResultRow<'_>> {
        let (file, found) = *self.rows.get(index)?;
        let file = &self.files[file];
        Some(match found {
            None => ResultRow::File {
                relative: &file.relative,
                matches: file.matches.len(),
            },
            Some(found) => ResultRow::Match(&file.matches[found]),
        })
    }

    pub fn matches(&self) -> usize {
        self.matches
    }

    /// The selected row, always a match row.
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// The file and the match of the selected row.
    pub fn selected_match(&self) -> Option<(&Path, &FileMatch)> {
        let (file, found) = *self.rows.get(self.selected?)?;
        let file = &self.files[file];
        Some((&file.path, &file.matches[found?]))
    }

    /// Selects a row; a file row selects its first match.
    pub fn select(&mut self, row: usize) {
        if row >= self.rows.len() {
            return;
        }
        self.selected = Some(if self.is_file_row(row) { row + 1 } else { row });
    }

    /// Moves the selection by `step` rows over the matches; `visible` rows
    /// are shown and follow it.
    pub fn step(&mut self, step: isize, visible: usize) {
        let total = self.rows.len();
        let Some(target) = step_selection(self.selected, step, total) else {
            return;
        };
        let target = if self.is_file_row(target) {
            if step < 0 && target > 0 {
                target - 1
            } else {
                target + 1
            }
        } else {
            target
        };
        self.selected = Some(target);
        // The file of a first match comes into view with it.
        if let Some(file_row) = target.checked_sub(1).filter(|row| self.is_file_row(*row)) {
            self.scroll.reveal(file_row, visible, total);
        }
        self.scroll.reveal(target, visible, total);
    }

    /// What the search found, for the line under the search field.
    pub fn summary(&self, searching: bool) -> String {
        let files = self.files.len();
        let matches = if self.matches == 1 {
            tr("1 match").to_string()
        } else {
            trf("{} matches", &[&self.matches])
        };
        let files = if files == 1 {
            tr("1 file").to_string()
        } else {
            trf("{} files", &[&files])
        };
        let counted = trf("{} in {}", &[&matches, &files]);
        match (searching, self.matches) {
            (true, 0) => tr("Searching …").into(),
            (true, _) => trf("{} so far …", &[&counted]),
            (false, 0) => tr("No matches").into(),
            (false, _) if self.capped => trf(
                "Stopped after {}; narrow the search to see more",
                &[&counted],
            ),
            (false, _) => counted,
        }
    }

    fn is_file_row(&self, row: usize) -> bool {
        self.rows.get(row).is_some_and(|(_, found)| found.is_none())
    }
}

/// `path` below `root` with `/` between folders, or the whole path.
fn relative_path(root: &Path, path: &Path) -> String {
    match path.strip_prefix(root) {
        Ok(relative) => relative
            .components()
            .map(|part| part.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/"),
        Err(_) => path.display().to_string(),
    }
}

/// A line of a match as a row shows it: the text before the match, the
/// match and the text after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Excerpt {
    pub before: String,
    pub matched: String,
    pub after: String,
}

/// Characters shown after the match at most; the row is narrower anyway.
const AFTER_LIMIT: usize = 160;

/// The line of `found` for its row: without its indentation, with at most
/// `context` characters before the match (more are cut, marked with `…`),
/// and tabs as spaces. A match that goes on over the next lines is marked
/// to the end of its first line.
pub fn excerpt(found: &FileMatch, context: usize) -> Excerpt {
    let chars: Vec<char> = found.line_text.chars().collect();
    let start = found
        .column
        .saturating_sub(found.line_text_start)
        .min(chars.len());
    let end = start.saturating_add(found.len).min(chars.len());
    let indentation = chars[..start]
        .iter()
        .take_while(|ch| ch.is_whitespace())
        .count();
    let mut cut_before = found.line_text_start > 0;
    let mut before_start = indentation;
    if start - before_start > context {
        before_start = start - context;
        cut_before = true;
    }
    let after_end = chars.len().min(end + AFTER_LIMIT);
    let cut_after = found.line_text_continues || after_end < chars.len();
    let shown = |part: &[char]| -> String {
        part.iter()
            .map(|ch| if ch.is_control() { ' ' } else { *ch })
            .collect()
    };
    let mut before = shown(&chars[before_start..start]);
    if cut_before {
        before.insert(0, '…');
    }
    let mut after = shown(&chars[end..after_end]);
    if cut_after {
        after.push('…');
    }
    Excerpt {
        before,
        matched: shown(&chars[start..end]),
        after,
    }
}
