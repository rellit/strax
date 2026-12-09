//! Reading the output of the system's `git` (GOAL.md, M21): which files
//! of a repository are changed, new, deleted or in conflict (`git status
//! --porcelain=v1 -z`), for the file tree, and the answers of `git
//! cat-file --batch`, which give a file as the last commit has it.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// What Git says about a file, as the file tree shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileState {
    /// Changed since the last commit, staged or not.
    Modified,
    /// New and staged.
    Added,
    /// New and not known to Git.
    Untracked,
    /// Deleted, staged or not.
    Deleted,
    /// Renamed or copied and staged.
    Renamed,
    /// A merge left it in conflict.
    Conflicted,
}

impl FileState {
    /// The letter the file tree shows beside the name.
    pub fn letter(self) -> char {
        match self {
            Self::Modified => 'M',
            Self::Added => 'A',
            Self::Untracked => 'U',
            Self::Deleted => 'D',
            Self::Renamed => 'R',
            Self::Conflicted => '!',
        }
    }

    /// The state of a porcelain entry with index status `index` and work
    /// tree status `work` (the `XY` of `git status`).
    fn of(index: char, work: char) -> Option<Self> {
        Some(match (index, work) {
            ('?', '?') => Self::Untracked,
            ('U', _) | (_, 'U') | ('D', 'D') | ('A', 'A') => Self::Conflicted,
            ('D', _) | (_, 'D') => Self::Deleted,
            ('A', _) => Self::Added,
            ('R' | 'C', _) => Self::Renamed,
            ('M' | 'T', _) | (_, 'M' | 'T') => Self::Modified,
            _ => return None,
        })
    }
}

/// The changed files of a repository.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GitStatus {
    root: PathBuf,
    files: HashMap<PathBuf, FileState>,
    /// Folders Git lists as untracked as a whole (`?? folder/`).
    untracked_folders: Vec<PathBuf>,
    /// Every folder that holds a changed file, up to the root.
    changed_folders: HashSet<PathBuf>,
}

impl GitStatus {
    /// Reads the output of `git status --porcelain=v1 -z` run in the
    /// repository whose top folder is `root`. Entries it does not know are
    /// skipped.
    pub fn parse(root: &Path, output: &[u8]) -> Self {
        let mut status = Self {
            root: root.to_path_buf(),
            ..Self::default()
        };
        let text = String::from_utf8_lossy(output);
        let mut entries = text.split('\0');
        while let Some(entry) = entries.next() {
            let mut characters = entry.chars();
            let (Some(index), Some(work), Some(' ')) =
                (characters.next(), characters.next(), characters.next())
            else {
                continue;
            };
            let relative = characters.as_str();
            if matches!(index, 'R' | 'C') {
                // The path it came from follows as an entry of its own.
                entries.next();
            }
            let Some(state) = FileState::of(index, work) else {
                continue;
            };
            status.add(relative, state);
        }
        status
    }

    fn add(&mut self, relative: &str, state: FileState) {
        let folder = relative.ends_with('/');
        let path = relative
            .split('/')
            .filter(|part| !part.is_empty())
            .fold(self.root.clone(), |path, part| path.join(part));
        let mut parent = if folder {
            self.untracked_folders.push(path.clone());
            Some(path.as_path())
        } else {
            self.files.insert(path.clone(), state);
            path.parent()
        };
        while let Some(folder) = parent {
            if !folder.starts_with(&self.root) || !self.changed_folders.insert(folder.into()) {
                break;
            }
            parent = folder.parent();
        }
    }

    /// The top folder of the repository.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// What Git says about the file at `path`; `None` for an unchanged file
    /// or one outside the repository.
    pub fn file(&self, path: &Path) -> Option<FileState> {
        self.files.get(path).copied().or_else(|| {
            self.untracked_folders
                .iter()
                .any(|folder| path.starts_with(folder))
                .then_some(FileState::Untracked)
        })
    }

    /// Whether the folder at `path` holds a changed, new or deleted file.
    pub fn folder_changed(&self, path: &Path) -> bool {
        self.changed_folders.contains(path)
            || self
                .untracked_folders
                .iter()
                .any(|folder| path.starts_with(folder))
    }

    /// How many files are changed, new or deleted.
    pub fn len(&self) -> usize {
        self.files.len() + self.untracked_folders.len()
    }

    /// Whether nothing is changed.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// The first line of an answer of `git cat-file --batch` to one name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatchAnswer {
    /// A file: its object id, and how many bytes follow the line.
    File { id: String, len: u64 },
    /// No such file in that commit, or not a file (a folder, a submodule).
    Missing,
}

impl BatchAnswer {
    /// Reads the line without its line feed: `<id> blob <len>`, or the
    /// name followed by `missing` or `ambiguous`. `None` for anything else.
    pub fn parse(line: &str) -> Option<Self> {
        let mut words = line.rsplitn(3, ' ');
        let last = words.next()?;
        if matches!(last, "missing" | "ambiguous") {
            return Some(Self::Missing);
        }
        let kind = words.next()?;
        let id = words.next()?;
        if id.is_empty() || !id.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        let len = last.parse().ok()?;
        Some(match kind {
            "blob" => Self::File { id: id.into(), len },
            "tree" | "commit" | "tag" => Self::Missing,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_committed_file_answers_with_its_id_and_length() {
        assert_eq!(
            BatchAnswer::parse("3b18e512dba79e4c8300dd08aeb37f8e728b8dad blob 12"),
            Some(BatchAnswer::File {
                id: "3b18e512dba79e4c8300dd08aeb37f8e728b8dad".into(),
                len: 12
            })
        );
    }

    #[test]
    fn a_name_git_does_not_know_is_missing() {
        assert_eq!(
            BatchAnswer::parse("HEAD:new file.rs missing"),
            Some(BatchAnswer::Missing)
        );
        assert_eq!(
            BatchAnswer::parse("HEAD:x ambiguous"),
            Some(BatchAnswer::Missing)
        );
    }

    #[test]
    fn a_folder_or_submodule_is_no_file() {
        assert_eq!(
            BatchAnswer::parse("4b825dc642cb6eb9a060e54bf8d69288fbee4904 tree 0"),
            Some(BatchAnswer::Missing)
        );
    }

    #[test]
    fn an_odd_line_is_no_answer() {
        assert_eq!(BatchAnswer::parse(""), None);
        assert_eq!(BatchAnswer::parse("fatal: not a git repository"), None);
        assert_eq!(BatchAnswer::parse("abc blob many"), None);
    }

    fn status(output: &str) -> GitStatus {
        GitStatus::parse(Path::new("/repo"), output.as_bytes())
    }

    #[test]
    fn each_kind_of_entry_has_its_state() {
        let status = status(
            " M src/main.rs\0M  staged.rs\0A  new.rs\0?? scratch.txt\0 D gone.rs\0UU both.rs\0MM twice.rs\0",
        );
        let state = |path: &str| status.file(&Path::new("/repo").join(path));
        assert_eq!(state("src/main.rs"), Some(FileState::Modified));
        assert_eq!(state("staged.rs"), Some(FileState::Modified));
        assert_eq!(state("new.rs"), Some(FileState::Added));
        assert_eq!(state("scratch.txt"), Some(FileState::Untracked));
        assert_eq!(state("gone.rs"), Some(FileState::Deleted));
        assert_eq!(state("both.rs"), Some(FileState::Conflicted));
        assert_eq!(state("twice.rs"), Some(FileState::Modified));
        assert_eq!(state("clean.rs"), None);
    }

    #[test]
    fn a_rename_names_the_new_path_and_skips_the_old_one() {
        let status = status("R  new name.rs\0old name.rs\0 M after.rs\0");
        let root = Path::new("/repo");
        assert_eq!(
            status.file(&root.join("new name.rs")),
            Some(FileState::Renamed)
        );
        assert_eq!(status.file(&root.join("old name.rs")), None);
        assert_eq!(
            status.file(&root.join("after.rs")),
            Some(FileState::Modified)
        );
    }

    #[test]
    fn folders_above_a_changed_file_count_as_changed() {
        let status = status(" M src/app/view.rs\0");
        let root = Path::new("/repo");
        assert!(status.folder_changed(&root.join("src")));
        assert!(status.folder_changed(&root.join("src/app")));
        assert!(status.folder_changed(root));
        assert!(!status.folder_changed(&root.join("docs")));
    }

    #[test]
    fn everything_in_an_untracked_folder_is_untracked() {
        let status = status("?? notes/\0");
        let root = Path::new("/repo");
        assert_eq!(
            status.file(&root.join("notes/a/b.txt")),
            Some(FileState::Untracked)
        );
        assert!(status.folder_changed(&root.join("notes")));
        assert!(status.folder_changed(&root.join("notes/a")));
        assert_eq!(status.len(), 1);
    }

    #[test]
    fn an_empty_or_odd_output_has_no_entries() {
        assert!(status("").is_empty());
        assert!(status("garbage\0!! ignored\0").is_empty());
    }

    #[test]
    fn each_state_has_a_letter() {
        assert_eq!(FileState::Modified.letter(), 'M');
        assert_eq!(FileState::Untracked.letter(), 'U');
        assert_eq!(FileState::Conflicted.letter(), '!');
    }
}
