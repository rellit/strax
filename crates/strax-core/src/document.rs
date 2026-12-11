//! The document: text, encoding, line endings, selections and history.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use ropey::{Rope, RopeSlice};

use crate::command::Command;
use crate::encoding::{self, Detection, EncodingInfo};
use crate::grapheme::next_boundary;
use crate::history::{EditKind, History, Meta};
use crate::indent::Indentation;
use crate::language::Language;
use crate::line_ending::{LineEnding, LineEndingStats};
use crate::selection::{Selection, Selections};
use crate::syntax::SyntaxTree;
use crate::text_changes::TextChangeLog;
use crate::transaction::Change;
use crate::word;

/// Result of loading bytes or a file.
/// The identity the next document gets.
static NEXT_IDENTITY: AtomicU64 = AtomicU64::new(1);

// Returned once per opened file and unpacked right away, so the size difference
// between the variants does not matter.
#[allow(clippy::large_enum_variant)]
#[derive(Debug)]
pub enum Loaded {
    Text(Document),
    /// The file looks binary and was not loaded.
    Binary {
        len: u64,
    },
}

/// One line as the user interface needs it: text without the line ending.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line<'a> {
    pub text: Cow<'a, str>,
    /// `None` for the last line.
    pub ending: Option<LineEnding>,
}

/// An open text document.
#[derive(Debug)]
pub struct Document {
    /// Tells this document apart from every other one, see
    /// [`Document::identity`].
    identity: u64,
    pub(crate) text: Rope,
    pub(crate) encoding: EncodingInfo,
    /// Bytes were invalid in the encoding and became U+FFFD.
    pub(crate) had_decode_errors: bool,
    /// The user confirmed saving although the original bytes are lost.
    pub(crate) lossy_save_allowed: bool,
    pub(crate) line_ending: LineEnding,
    /// Kept current with every edit; the status bar shows it.
    pub(crate) line_ending_stats: LineEndingStats,
    pub(crate) selections: Selections,
    pub(crate) history: History,
    pub(crate) indentation: Indentation,
    /// Identifies the text state; equal states mean equal text.
    pub(crate) state: u64,
    pub(crate) saved_state: u64,
    pub(crate) next_state: u64,
    pub(crate) revision: u64,
    pub(crate) text_revision: u64,
    pub(crate) path: Option<PathBuf>,
    pub(crate) language: Language,
    /// Typing rules: brackets and quotes, and tags.
    pub(crate) auto_close: bool,
    pub(crate) auto_close_tags: bool,
    /// Positions of characters typing rules added, sorted; typing the same
    /// character there moves over it.
    pub(crate) auto_closers: Vec<usize>,
    /// Earlier cursor states for Ctrl+U, newest last.
    pub(crate) cursor_history: Vec<Selections>,
    /// Ctrl+D started from a word under the cursor: match whole words only.
    pub(crate) word_search: bool,
    /// Text changes for a copy of the text, when recording.
    pub(crate) text_changes: Option<TextChangeLog>,
    /// The syntax tree of the syntax thread and the text revision it was
    /// parsed from; typing rules use it while the revision is current.
    pub(crate) syntax_tree: Option<(SyntaxTree, u64)>,
    /// The whole text as one string for searching, built on demand.
    snapshot: RefCell<Option<(u64, Arc<str>)>>,
    /// No command changes the text; see [`Document::set_read_only`].
    pub(crate) read_only: bool,
    /// Bookmarked lines; they move with the text (`bookmarks.rs`).
    pub(crate) bookmarks: BTreeSet<usize>,
    /// First lines of folded blocks; they move with the text (`folding.rs`).
    pub(crate) folds: BTreeSet<usize>,
    /// The lines the folds hide, for the text revision, language, tab
    /// width and folds they were worked out for: every command asks.
    pub(crate) hidden: RefCell<Option<crate::folding::HiddenLines>>,
    /// The cursors of a second view of this document (`parked.rs`).
    pub(crate) parked: Option<Selections>,
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

impl Document {
    /// An empty, unsaved document (UTF-8, native line ending).
    pub fn new() -> Self {
        Self::from_text(Rope::new(), EncodingInfo::NEW, false)
    }

    /// An empty document for a file that does not exist yet. Saving creates it.
    pub fn new_file(path: &std::path::Path) -> Self {
        let mut document = Self::new();
        document.path = Some(path.to_path_buf());
        document.language = Language::detect(Some(path), "");
        document
    }

    /// Detects encoding and binary content, then decodes.
    pub fn from_bytes(bytes: &[u8]) -> Loaded {
        match encoding::detect(bytes) {
            Detection::Binary => Loaded::Binary {
                len: bytes.len() as u64,
            },
            Detection::Text(info) => {
                let decoded = encoding::decode(bytes, info);
                let text = Rope::from_str(&decoded.text);
                Loaded::Text(Self::from_text(text, info, decoded.had_errors))
            }
        }
    }

    pub(crate) fn from_text(text: Rope, encoding: EncodingInfo, had_decode_errors: bool) -> Self {
        let line_ending_stats = LineEndingStats::scan(text.chunks());
        Self {
            // Only uniqueness matters, no order with other memory accesses.
            identity: NEXT_IDENTITY.fetch_add(1, Ordering::Relaxed),
            text,
            encoding,
            had_decode_errors,
            lossy_save_allowed: false,
            line_ending: line_ending_stats.dominant().unwrap_or(LineEnding::native()),
            line_ending_stats,
            selections: Selections::single(Selection::cursor(0)),
            history: History::default(),
            indentation: Indentation::default(),
            state: 0,
            saved_state: 0,
            next_state: 1,
            revision: 0,
            text_revision: 0,
            path: None,
            language: Language::PlainText,
            auto_close: true,
            auto_close_tags: true,
            auto_closers: Vec::new(),
            cursor_history: Vec::new(),
            word_search: false,
            text_changes: None,
            syntax_tree: None,
            snapshot: RefCell::new(None),
            read_only: false,
            bookmarks: BTreeSet::new(),
            folds: BTreeSet::new(),
            hidden: RefCell::new(None),
            parked: None,
        }
    }

    pub fn path(&self) -> Option<&std::path::Path> {
        self.path.as_deref()
    }

    pub fn encoding(&self) -> EncodingInfo {
        self.encoding
    }

    /// Bytes were invalid in the detected encoding and replaced with U+FFFD.
    pub fn had_decode_errors(&self) -> bool {
        self.had_decode_errors
    }

    /// The line ending new lines get: the most frequent one in the file.
    pub fn line_ending(&self) -> LineEnding {
        self.line_ending
    }

    /// Encoding, line ending and indentation, which some transactions change
    /// along with the text.
    pub(crate) fn meta(&self) -> Meta {
        Meta {
            encoding: self.encoding,
            line_ending: self.line_ending,
            indentation: self.indentation,
        }
    }

    pub(crate) fn set_meta(&mut self, meta: Meta) {
        self.encoding = meta.encoding;
        self.line_ending = meta.line_ending;
        self.indentation = meta.indentation;
    }

    /// Width of a tab in columns.
    pub fn tab_width(&self) -> usize {
        self.indentation.width()
    }

    /// Whether the text is protected: commands that would change it, undo
    /// and redo included, do nothing, while cursors and selections still
    /// move.
    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    /// Whether `command` would change the text of this read-only document
    /// and is therefore refused: the user interface says why nothing
    /// happened.
    pub fn refuses(&self, command: &Command) -> bool {
        self.read_only && command.changes_text()
    }

    /// Protects the text from changes, or allows them again. Undo and redo
    /// keep their steps for when changes are allowed again.
    pub fn set_read_only(&mut self, read_only: bool) {
        if self.read_only != read_only {
            self.read_only = read_only;
            self.revision += 1;
        }
    }

    /// Unsaved changes: the text differs from the last saved (or loaded) state.
    pub fn is_dirty(&self) -> bool {
        self.state != self.saved_state
    }

    /// Changes whenever text or selections change.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Changes whenever the text changes.
    pub fn text_revision(&self) -> u64 {
        self.text_revision
    }

    /// Never changes, and no two documents of the process share it.
    /// Revisions count per document (every document starts at 0), so
    /// whatever is kept for a revision belongs to a document as well.
    pub fn identity(&self) -> u64 {
        self.identity
    }

    pub fn len_lines(&self) -> usize {
        self.text.len_lines()
    }

    pub fn len_chars(&self) -> usize {
        self.text.len_chars()
    }

    /// The whole text. Meant for tests and small documents.
    pub fn contents(&self) -> String {
        self.text.to_string()
    }

    /// One line without its line ending.
    pub fn line(&self, index: usize) -> Line<'_> {
        line_of(self.text.line(index))
    }

    /// The first `max_chars` characters of line `index`, without its line
    /// ending. Only these are copied, so this stays cheap for a line of
    /// many megabytes.
    pub fn line_start(&self, index: usize, max_chars: usize) -> Cow<'_, str> {
        let line = self.text.line(index);
        let ending = ending_of(&line).map_or(0, |ending| ending.as_str().len());
        let len = (line.len_chars() - ending).min(max_chars);
        line.slice(..len).into()
    }

    /// The lines `start..start + count` (fewer at the end of the document).
    /// Only these lines are touched, whatever the size of the document.
    pub fn lines(&self, start: usize, count: usize) -> impl Iterator<Item = Line<'_>> {
        let start = start.min(self.len_lines());
        self.text.lines_at(start).take(count).map(line_of)
    }

    pub fn selections(&self) -> &Selections {
        &self.selections
    }

    /// Replaces all selections (multi-cursor features, tests).
    pub fn set_selections(&mut self, selections: Vec<Selection>) {
        let len = self.len_chars();
        let clamped = selections
            .into_iter()
            .map(|s| Selection {
                anchor: s.anchor.min(len),
                head: s.head.min(len),
                goal_column: s.goal_column,
            })
            .collect();
        self.selections = Selections::new(clamped);
        self.history.seal();
        self.revision += 1;
    }

    /// The char index where `line` starts; the end of the text for lines
    /// past the end.
    pub fn line_to_char(&self, line: usize) -> usize {
        if line >= self.len_lines() {
            return self.len_chars();
        }
        self.text.line_to_char(line)
    }

    /// The character at a char index; `None` at or past the end of the text.
    pub fn char_at(&self, position: usize) -> Option<char> {
        (position < self.len_chars()).then(|| self.text.char(position))
    }

    /// Line and character column of a char index.
    pub fn char_to_line_col(&self, char_idx: usize) -> (usize, usize) {
        let line = self.text.char_to_line(char_idx);
        (line, char_idx - self.text.line_to_char(line))
    }

    /// Line and character column of the primary cursor.
    pub fn cursor_line_col(&self) -> (usize, usize) {
        self.char_to_line_col(self.selections.primary().head)
    }

    /// The whole text as one string, for searching. Built once per text
    /// state, so repeated searches in a large file copy it only once.
    pub fn snapshot(&self) -> Arc<str> {
        let mut cache = self.snapshot.borrow_mut();
        match &*cache {
            Some((revision, text)) if *revision == self.text_revision => text.clone(),
            _ => {
                let text: Arc<str> = Arc::from(self.text.to_string());
                *cache = Some((self.text_revision, text.clone()));
                text
            }
        }
    }

    /// Runs a command. Returns whether text or selections changed.
    pub fn apply(&mut self, command: Command) -> bool {
        if !matches!(
            command,
            Command::AddNextOccurrence | Command::SkipOccurrence | Command::UndoCursor
        ) {
            self.word_search = false;
        }
        if !matches!(
            command,
            Command::InsertText(_) | Command::Newline | Command::Backspace
        ) {
            self.auto_closers.clear();
        }
        let text_revision = self.text_revision;
        let changed = match command {
            Command::InsertText(text) => self.type_text(text),
            Command::Newline => self.newline(),
            Command::Tab => self.tab(),
            Command::Indent => self.indent(),
            Command::Outdent => self.outdent(),
            Command::Backspace => self.backspace(),
            Command::Delete => self.delete_each(next_boundary),
            Command::DeleteWordBackward => self.delete_each(word::previous_word_start),
            Command::DeleteWordForward => self.delete_each(word::next_word_end),
            Command::Move { motion, extend } => self.move_cursors(motion, extend),
            Command::PlaceCursor {
                line,
                column,
                extend,
            } => self.place_cursor(line, column, extend),
            Command::SelectAll => self.select_all(),
            Command::ToggleCursor { line, column } => self.toggle_cursor(line, column),
            Command::AddCursorAbove => self.add_cursor_vertically(-1),
            Command::AddCursorBelow => self.add_cursor_vertically(1),
            Command::AddNextOccurrence => self.add_next_occurrence(),
            Command::SkipOccurrence => self.skip_occurrence(),
            Command::SelectAllOccurrences => self.select_all_occurrences(),
            Command::CursorsAtLineEnds => self.cursors_at_line_ends(),
            Command::ColumnSelect { anchor, head } => self.column_select(anchor, head),
            Command::UndoCursor => self.undo_cursor(),
            Command::SingleCursor => self.single_cursor(),
            Command::Paste(paste) => self.paste(paste),
            Command::Cut => self.cut(),
            Command::Undo => self.undo(),
            Command::Redo => self.redo(),
            Command::ConvertLineEndings(target) => self.convert_line_endings(target),
            Command::ConvertIndentation(target) => self.convert_indentation(target),
            Command::FindNext(query) => self.find_next(&query),
            Command::FindPrevious(query) => self.find_previous(&query),
            Command::ReplaceNext { query, replacement } => self.replace_next(&query, &replacement),
            Command::ReplaceAll { query, replacement } => self
                .replace_all(&query, &replacement)
                .is_ok_and(|count| count > 0),
            Command::DuplicateLines => self.duplicate_lines(),
            Command::DeleteLines => self.delete_lines(),
            Command::SortLines { descending } => self.sort_lines(descending),
            Command::ChangeCase(case) => self.change_case(case),
            Command::ToggleLineComment => self.toggle_line_comment(),
            Command::ToggleBlockComment => self.toggle_block_comment(),
            Command::RemoveDuplicateLines => self.remove_duplicate_lines(),
            Command::TrimTrailingWhitespace => self.trim_trailing_whitespace(),
            Command::RemoveEmptyLines => self.remove_empty_lines(),
            Command::Transform(transform) => self.transform(transform).unwrap_or(false),
            Command::InsertNumbers(sequence) => self.insert_numbers(&sequence),
            Command::ToggleBookmark => self.toggle_bookmarks(),
            Command::ToggleBookmarkOn(line) => self.toggle_bookmark_on(line),
            Command::NextBookmark => self.go_to_bookmark(true),
            Command::PreviousBookmark => self.go_to_bookmark(false),
            Command::BookmarkMatches(query) => self.bookmark_matches(&query),
            Command::InvertBookmarks => self.invert_bookmarks(),
            Command::ClearBookmarks => self.clear_bookmarks(),
            Command::DeleteBookmarkedLines => self.delete_lines_by_bookmark(true),
            Command::DeleteUnbookmarkedLines => self.delete_lines_by_bookmark(false),
            Command::CompleteWord(word) => self.complete_word(&word),
            Command::SetHeads { heads, extend } => self.set_heads(&heads, extend),
            Command::ToggleFold => self.toggle_folds(),
            Command::ToggleFoldAt(line) => self.toggle_fold_at(line),
            Command::FoldAll => self.fold_all(),
            Command::UnfoldAll => self.unfold_all(),
        };
        let folds_changed =
            !self.folds.is_empty() && self.keep_folds(self.text_revision != text_revision);
        let changed = changed || folds_changed;
        if changed {
            self.revision += 1;
        }
        changed
    }

    /// Deletes every selection, or from each cursor to the position `target`
    /// gives (one grapheme, one word).
    fn delete_each(&mut self, target: impl Fn(&RopeSlice, usize) -> usize) -> bool {
        self.replace_each(EditKind::Deleting, false, |document, selection| {
            if selection.is_empty() {
                let slice = document.text.slice(..);
                let other = target(&slice, selection.head);
                Change::delete(other.min(selection.head), other.max(selection.head))
            } else {
                Change::delete(selection.start(), selection.end())
            }
        })
    }

    /// Leading whitespace of the line containing `char_idx`, up to `char_idx`.
    pub(crate) fn indentation_before(&self, char_idx: usize) -> String {
        let line_start = self.text.line_to_char(self.text.char_to_line(char_idx));
        self.text
            .slice(line_start..char_idx)
            .chars()
            .take_while(|ch| *ch == ' ' || *ch == '\t')
            .collect()
    }

    /// Length of a line in chars without its line ending.
    pub(crate) fn line_content_len(&self, line: usize) -> usize {
        content_len(&self.text.line(line))
    }

    /// Sets new selections as a cursor step that Ctrl+U can take back.
    pub(crate) fn set_cursor_step(&mut self, selections: Selections) -> bool {
        if selections == self.selections {
            return false;
        }
        let previous = std::mem::replace(&mut self.selections, selections);
        self.cursor_history.push(previous);
        if self.cursor_history.len() > CURSOR_HISTORY_LIMIT {
            self.cursor_history.remove(0);
        }
        self.history.seal();
        true
    }
}

/// How many cursor steps Ctrl+U can take back.
const CURSOR_HISTORY_LIMIT: usize = 100;

/// Length of a line in chars without its line ending.
pub(crate) fn content_len(line: &RopeSlice) -> usize {
    line.len_chars() - ending_of(line).map_or(0, |ending| ending.as_str().len())
}

/// The line ending a line (as ropey returns it) ends with.
pub(crate) fn ending_of(line: &RopeSlice) -> Option<LineEnding> {
    let len = line.len_chars();
    match (
        len.checked_sub(2).map(|i| line.char(i)),
        len.checked_sub(1).map(|i| line.char(i)),
    ) {
        (Some('\r'), Some('\n')) => Some(LineEnding::CrLf),
        (_, Some('\n')) => Some(LineEnding::Lf),
        (_, Some('\r')) => Some(LineEnding::Cr),
        _ => None,
    }
}

fn line_of(slice: RopeSlice<'_>) -> Line<'_> {
    let ending = ending_of(&slice);
    let content = slice.slice(..slice.len_chars() - ending.map_or(0, |e| e.as_str().len()));
    Line {
        text: content.into(),
        ending,
    }
}
