//! The file tree of an opened folder (docs/DESIGN.md, "Dateibaum"). A
//! folder is read one level at a time, only when it is expanded; the rows
//! are the entries of the root and of every expanded folder below it, in
//! order.
//!
//! Reading is not done here: expanding a folder answers with the folder to
//! read ([`TreeAction::Read`]), and the caller hands the result of
//! [`strax_core::folder_entries`] back to [`FileTree::apply_listing`],
//! usually from a background thread. Until then the folder shows what it
//! showed before.

use std::io;
use std::path::{Path, PathBuf};

use strax_core::FolderEntry;

use crate::row_window::{RowWindow, step_selection};

/// How far reading a folder has come.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadState {
    Unread,
    /// A reading was asked for; earlier entries stay shown meanwhile.
    Reading,
    Read,
    /// The folder cannot be read; the text says why.
    Failed(String),
}

/// One row of the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub path: PathBuf,
    pub name: String,
    /// 0 for the entries of the root.
    pub depth: usize,
    pub kind: RowKind,
}

/// What a row shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowKind {
    File,
    Folder {
        expanded: bool,
        /// The last reading failed.
        unreadable: bool,
    },
}

/// A key the tree acts on while it has the keyboard focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeKey {
    Up,
    Down,
    PageUp,
    PageDown,
    Home,
    End,
    /// Collapses a folder, or goes to the folder of the row.
    Left,
    /// Expands a folder, or goes to its first entry.
    Right,
    /// Opens a file, or expands or collapses a folder.
    Enter,
}

/// What the caller has to do after the tree changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeAction {
    Nothing,
    /// Read this folder and hand the entries to [`FileTree::apply_listing`].
    Read(PathBuf),
    /// Open this file in a tab.
    Open(PathBuf),
}

/// The entries of a folder as far as they were read.
#[derive(Debug, Clone)]
struct Listing {
    entries: Vec<Entry>,
    state: ReadState,
}

impl Default for Listing {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            state: ReadState::Unread,
        }
    }
}

#[derive(Debug, Clone)]
struct Entry {
    name: String,
    path: PathBuf,
    is_dir: bool,
    expanded: bool,
    /// Empty and unread for files.
    listing: Listing,
}

/// The tree of one folder with its selection and the rows shown.
#[derive(Debug, Clone)]
pub struct FileTree {
    root: PathBuf,
    listing: Listing,
    /// The selected entry; it stays selected while rows come and go.
    selected: Option<PathBuf>,
    rows: Vec<Row>,
    /// The rows shown in the column.
    pub scroll: RowWindow,
}

impl FileTree {
    /// The tree of `root`; nothing is read yet.
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            listing: Listing::default(),
            selected: None,
            rows: Vec::new(),
            scroll: RowWindow::default(),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// How far the root has been read.
    pub fn root_state(&self) -> &ReadState {
        &self.listing.state
    }

    /// The root to read, unless it is being read or already was.
    pub fn read_root(&mut self) -> Option<PathBuf> {
        match self.listing.state {
            ReadState::Unread | ReadState::Failed(_) => {
                self.listing.state = ReadState::Reading;
                Some(self.root.clone())
            }
            ReadState::Reading | ReadState::Read => None,
        }
    }

    /// Takes the entries of `folder` as read. A folder that is no longer in
    /// the tree is ignored. Subfolders that are read again keep whether
    /// they are expanded and what was read of them.
    pub fn apply_listing(&mut self, folder: &Path, listing: io::Result<Vec<FolderEntry>>) {
        let selected_row = self.selected();
        let Some(target) = self.listing_mut(folder) else {
            return;
        };
        match listing {
            Ok(entries) => {
                let mut old = std::mem::take(&mut target.entries);
                target.entries = entries
                    .into_iter()
                    .map(|entry| {
                        let kept = old
                            .iter()
                            .position(|known| {
                                known.path == entry.path && known.is_dir == entry.is_dir
                            })
                            .map(|index| old.swap_remove(index));
                        Entry {
                            expanded: kept.as_ref().is_some_and(|known| known.expanded),
                            listing: kept.map(|known| known.listing).unwrap_or_default(),
                            name: entry.name,
                            path: entry.path,
                            is_dir: entry.is_dir,
                        }
                    })
                    .collect();
                target.state = ReadState::Read;
            }
            Err(error) => {
                target.entries.clear();
                target.state = ReadState::Failed(error.to_string());
            }
        }
        self.rebuild(selected_row);
    }

    /// The rows shown, top to bottom.
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// The row of the selected entry.
    pub fn selected(&self) -> Option<usize> {
        let selected = self.selected.as_deref()?;
        self.rows.iter().position(|row| row.path == selected)
    }

    /// A click on a row: selects it, opens a file, expands or collapses a
    /// folder.
    pub fn click(&mut self, row: usize) -> TreeAction {
        let Some(path) = self.rows.get(row).map(|row| row.path.clone()) else {
            return TreeAction::Nothing;
        };
        self.selected = Some(path);
        self.activate(row)
    }

    /// A key while the tree has the focus. `page` is the number of rows
    /// shown, for Page Up and Page Down; the rows shown follow the
    /// selection.
    pub fn key(&mut self, key: TreeKey, page: usize) -> TreeAction {
        let total = self.rows.len();
        let current = self.selected();
        let page_step = page.saturating_sub(1).max(1) as isize;
        let target = match (key, current) {
            (TreeKey::Up, _) => step_selection(current, -1, total),
            (TreeKey::Down, _) => step_selection(current, 1, total),
            (TreeKey::PageUp, _) => step_selection(current, -page_step, total),
            (TreeKey::PageDown, _) => step_selection(current, page_step, total),
            (TreeKey::Home, _) => step_selection(None, 1, total),
            (TreeKey::End, _) => step_selection(None, -1, total),
            (_, None) => step_selection(None, 1, total),
            (TreeKey::Enter, Some(row)) => {
                let action = self.activate(row);
                self.reveal_selection(page);
                return action;
            }
            (TreeKey::Right, Some(row)) => {
                let action = self.right(row);
                self.reveal_selection(page);
                return action;
            }
            (TreeKey::Left, Some(row)) => self.left(row),
        };
        if let Some(row) = target {
            self.selected = Some(self.rows[row].path.clone());
        }
        self.reveal_selection(page);
        TreeAction::Nothing
    }

    /// Scrolls so the selected row is among the `page` rows shown.
    pub fn reveal_selection(&mut self, page: usize) {
        if let Some(row) = self.selected() {
            self.scroll.reveal(row, page, self.rows.len());
        }
    }

    /// The folders whose entries are shown: the root and every expanded
    /// folder below expanded folders, in the order of the rows. These are
    /// the folders to watch for changes.
    pub fn shown_folders(&self) -> Vec<PathBuf> {
        let mut folders = vec![self.root.clone()];
        collect_expanded(&self.listing.entries, &mut folders);
        folders
    }

    /// Something changed at `changed`: the shown folder that holds it, to
    /// read again, if there is one.
    pub fn reread_for_change(&mut self, changed: &Path) -> Option<PathBuf> {
        self.reread(changed.parent()?)
    }

    /// `folder`, to read again, if its entries are shown.
    pub fn reread(&mut self, folder: &Path) -> Option<PathBuf> {
        let shown = self
            .shown_folders()
            .into_iter()
            .any(|shown| shown == folder);
        if !shown {
            return None;
        }
        let listing = self.listing_mut(folder)?;
        listing.state = ReadState::Reading;
        Some(folder.to_path_buf())
    }

    /// Selects the row and opens a file or switches a folder.
    fn activate(&mut self, row: usize) -> TreeAction {
        let Some(row) = self.rows.get(row) else {
            return TreeAction::Nothing;
        };
        match row.kind {
            RowKind::File => TreeAction::Open(row.path.clone()),
            RowKind::Folder { expanded, .. } => {
                let path = row.path.clone();
                self.set_expanded(&path, !expanded)
            }
        }
    }

    fn right(&mut self, row: usize) -> TreeAction {
        let Row {
            path, kind, depth, ..
        } = self.rows[row].clone();
        match kind {
            RowKind::Folder {
                expanded: false, ..
            } => self.set_expanded(&path, true),
            RowKind::Folder { expanded: true, .. } => {
                if let Some(child) = self.rows.get(row + 1).filter(|child| child.depth > depth) {
                    self.selected = Some(child.path.clone());
                }
                TreeAction::Nothing
            }
            RowKind::File => TreeAction::Nothing,
        }
    }

    /// Collapses an expanded folder, else selects the folder of the row.
    fn left(&mut self, row: usize) -> Option<usize> {
        let Row {
            path, kind, depth, ..
        } = self.rows[row].clone();
        if let RowKind::Folder { expanded: true, .. } = kind {
            self.set_expanded(&path, false);
            return Some(row);
        }
        let parent = self.rows[..row]
            .iter()
            .rposition(|row| row.depth + 1 == depth);
        Some(parent.unwrap_or(row))
    }

    /// Expands or collapses a folder; expanding reads it (again).
    fn set_expanded(&mut self, folder: &Path, expanded: bool) -> TreeAction {
        let selected_row = self.selected();
        let Some(entry) = find_mut(&mut self.listing.entries, folder).filter(|entry| entry.is_dir)
        else {
            return TreeAction::Nothing;
        };
        entry.expanded = expanded;
        let action = if expanded {
            entry.listing.state = ReadState::Reading;
            TreeAction::Read(entry.path.clone())
        } else {
            TreeAction::Nothing
        };
        self.rebuild(selected_row);
        action
    }

    fn listing_mut(&mut self, folder: &Path) -> Option<&mut Listing> {
        if folder == self.root {
            return Some(&mut self.listing);
        }
        if !folder.starts_with(&self.root) {
            return None;
        }
        find_mut(&mut self.listing.entries, folder)
            .filter(|entry| entry.is_dir)
            .map(|entry| &mut entry.listing)
    }

    /// Builds the rows again. A selected entry that is no longer shown
    /// hands the selection to its nearest shown folder, or to the row that
    /// took its place (`selected_row`, the row it had before).
    fn rebuild(&mut self, selected_row: Option<usize>) {
        self.rows.clear();
        push_rows(&self.listing.entries, 0, &mut self.rows);
        let Some(selected) = self.selected.take() else {
            return;
        };
        let shown = |path: &Path| self.rows.iter().any(|row| row.path == path);
        let replacement = selected
            .ancestors()
            .take_while(|path| *path != self.root)
            .find(|path| shown(path))
            .map(Path::to_path_buf)
            .or_else(|| {
                let row = selected_row?.min(self.rows.len().checked_sub(1)?);
                Some(self.rows[row].path.clone())
            });
        self.selected = replacement;
    }
}

fn find_mut<'a>(entries: &'a mut [Entry], path: &Path) -> Option<&'a mut Entry> {
    let entry = entries
        .iter_mut()
        .find(|entry| path.starts_with(&entry.path))?;
    if entry.path == path {
        Some(entry)
    } else {
        find_mut(&mut entry.listing.entries, path)
    }
}

fn push_rows(entries: &[Entry], depth: usize, rows: &mut Vec<Row>) {
    for entry in entries {
        let kind = if entry.is_dir {
            RowKind::Folder {
                expanded: entry.expanded,
                unreadable: matches!(entry.listing.state, ReadState::Failed(_)),
            }
        } else {
            RowKind::File
        };
        rows.push(Row {
            path: entry.path.clone(),
            name: entry.name.clone(),
            depth,
            kind,
        });
        if entry.is_dir && entry.expanded {
            push_rows(&entry.listing.entries, depth + 1, rows);
        }
    }
}

fn collect_expanded(entries: &[Entry], folders: &mut Vec<PathBuf>) {
    for entry in entries
        .iter()
        .filter(|entry| entry.is_dir && entry.expanded)
    {
        folders.push(entry.path.clone());
        collect_expanded(&entry.listing.entries, folders);
    }
}
