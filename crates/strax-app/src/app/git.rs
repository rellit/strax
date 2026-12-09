//! Git in the window (GOAL.md, M21): marks beside the line numbers for
//! lines changed since the last commit, letters in the file tree, and
//! "Compare with last commit". Everything runs the system's `git` on
//! threads of their own; [`App::sync_git`] starts after every message what
//! has become due, at most one reading per tab and per tree at a time.
//!
//! Only the active tab of a window keeps its marks current. The committed
//! version is read again when the window gets the focus, after a save and
//! when Git's own folder changes (a commit, a checkout), because then the
//! last commit may be another one.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use iced::futures::channel::oneshot;
use iced::{Task, window};
use ropey::Rope;

use strax_app::git::{Git, repository_root};
use strax_app::tabs::TabId;
use strax_core::{Document, GitStatus, LineChange, TextEncoding, line_changes, split_lines};

use super::compare::SideSource;
use super::workspace::Tab;
use super::{App, Message};

/// After this long the comparison with the commit reports the rest of the
/// file coarsely; it runs on every change of the text.
const CHANGES_TIME_LIMIT: Duration = Duration::from_millis(250);

/// What a tab knows of its file in the last commit.
#[derive(Debug, Default)]
pub struct TabGit {
    /// The file and character set the committed version was read for.
    source: Option<(PathBuf, TextEncoding)>,
    committed: Option<Committed>,
    /// A reading of the committed version is under way.
    reading: bool,
    /// The last commit may have changed: read it again.
    stale: bool,
    /// The lines changed since the commit, for text revision
    /// `changes_revision`.
    changes: Vec<LineChange>,
    changes_revision: Option<u64>,
    computing: bool,
}

/// The file as the last commit has it.
#[derive(Debug, Clone)]
struct Committed {
    /// Git's object id; another id means other bytes.
    id: String,
    bytes: std::sync::Arc<[u8]>,
    /// The bytes read in the tab's character set.
    text: Rope,
}

impl TabGit {
    /// The lines to mark, once they are known.
    pub fn changes(&self) -> &[LineChange] {
        if self.committed.is_some() {
            &self.changes
        } else {
            &[]
        }
    }

    /// Whether the last commit has this file, so it can be compared.
    pub fn has_committed(&self) -> bool {
        self.committed.is_some()
    }

    /// The last commit may have changed; read it again when it is shown.
    pub fn mark_stale(&mut self) {
        self.stale = true;
    }
}

/// The Git status shown in a window's file tree.
#[derive(Debug, Default)]
pub struct TreeGit {
    /// `None` outside a repository or without `git`.
    pub status: Option<GitStatus>,
    /// Git's own folder of the repository, watched for commits.
    pub git_folder: Option<PathBuf>,
    reading: bool,
    /// Files may have changed: read the status again.
    stale: bool,
}

impl TreeGit {
    /// A status that is read as soon as the tree is shown.
    pub fn unread() -> Self {
        Self {
            stale: true,
            ..Self::default()
        }
    }

    /// Files changed: read the status again.
    pub fn mark_stale(&mut self) {
        self.stale = true;
    }
}

/// What a `git` thread reports.
#[derive(Debug, Clone)]
pub enum GitReport {
    /// The committed version of a tab's file was read; `None` when there
    /// is none (no repository, no `git`, a new or large file).
    Committed {
        window: window::Id,
        tab: TabId,
        source: (PathBuf, TextEncoding),
        committed: Option<Box<CommittedReport>>,
    },
    /// The lines of a tab changed since the commit, for one text revision.
    Changes {
        window: window::Id,
        tab: TabId,
        committed_id: String,
        revision: u64,
        changes: Vec<LineChange>,
    },
    /// The status of the repository of a tree's folder.
    Status {
        window: window::Id,
        root: PathBuf,
        status: Option<GitStatus>,
        git_folder: Option<PathBuf>,
    },
}

/// A committed version as read on the thread.
#[derive(Debug, Clone)]
pub struct CommittedReport {
    id: String,
    bytes: std::sync::Arc<[u8]>,
    text: Rope,
}

impl App {
    /// Starts the `git` work that is due: the committed version of each
    /// window's active tab when its file or character set changed or the
    /// commit may have, the changed lines when the text changed, and the
    /// status of a shown tree.
    pub(super) fn sync_git(&mut self) -> Task<Message> {
        // No `git` before the first frame: it would compete with the start.
        if !self.started {
            return Task::none();
        }
        let mut tasks = Vec::new();
        for (id, window) in &mut self.windows {
            let id = *id;
            if window.comparison().is_none()
                && let Some(tab_id) = window.tabs.active_id()
                && let Some(tab) = window.tabs.get_mut(tab_id)
            {
                tasks.extend(sync_tab(id, tab_id, tab));
            }
            if window.file_tree_open
                && let Some(tree) = window.folder_view.tree.as_mut()
                && tree.git.stale
                && !tree.git.reading
            {
                tree.git.stale = false;
                tree.git.reading = true;
                tasks.push(read_status(id, tree.tree.root().to_path_buf()));
            }
        }
        Task::batch(tasks)
    }

    pub(super) fn on_git_report(&mut self, report: GitReport) -> Task<Message> {
        match report {
            GitReport::Committed {
                window,
                tab,
                source,
                committed,
            } => {
                let Some(tab) = self.tab_mut(window, tab) else {
                    return Task::none();
                };
                let git = &mut tab.git;
                if git.source.as_ref() != Some(&source) {
                    return Task::none();
                }
                git.reading = false;
                let committed = committed.map(|report| Committed {
                    id: report.id,
                    bytes: report.bytes,
                    text: report.text,
                });
                let same = match (&git.committed, &committed) {
                    (Some(old), Some(new)) => old.id == new.id,
                    _ => false,
                };
                if !same {
                    git.committed = committed;
                    git.changes.clear();
                    git.changes_revision = None;
                }
            }
            GitReport::Changes {
                window,
                tab,
                committed_id,
                revision,
                changes,
            } => {
                let Some(tab) = self.tab_mut(window, tab) else {
                    return Task::none();
                };
                let git = &mut tab.git;
                git.computing = false;
                if git
                    .committed
                    .as_ref()
                    .is_some_and(|committed| committed.id == committed_id)
                {
                    git.changes = changes;
                    git.changes_revision = Some(revision);
                }
            }
            GitReport::Status {
                window,
                root,
                status,
                git_folder,
            } => {
                let Some(tree) = self
                    .window_mut(window)
                    .and_then(|window| window.folder_view.tree.as_mut())
                else {
                    return Task::none();
                };
                if tree.tree.root() != root {
                    return Task::none();
                }
                tree.git.reading = false;
                tree.git.status = status;
                if tree.git.git_folder != git_folder {
                    tree.git.git_folder = git_folder;
                    tree.follow_shown();
                }
            }
        }
        Task::none()
    }

    /// The window got the focus: a commit may have been made elsewhere.
    pub(super) fn git_may_have_changed(&mut self, id: window::Id) {
        let Some(window) = self.window_mut(id) else {
            return;
        };
        for (_, tab) in window.tabs.iter_mut() {
            tab.git.mark_stale();
        }
        if let Some(tree) = window.folder_view.tree.as_mut() {
            tree.git.mark_stale();
        }
    }

    /// "Compare with last commit": the file as the last commit has it on
    /// the left, the active tab on the right.
    pub(super) fn compare_with_commit(&mut self, id: window::Id) -> Task<Message> {
        let Some(window) = self.window(id) else {
            return Task::none();
        };
        let (Some(active), Some(tab)) = (window.document_tab(), window.active()) else {
            return Task::none();
        };
        let (Some(committed), Some(document)) = (&tab.git.committed, tab.document()) else {
            return Task::none();
        };
        let encoding = document.encoding().encoding;
        let committed_document = Document::from_bytes_with_encoding(&committed.bytes, encoding);
        let title = format!("{} (last commit)", tab.label());
        let own = SideSource::Own {
            id: TabId::unique(),
            tab: Box::new(Tab::with_document(committed_document)),
            title,
        };
        self.open_comparison(id, [own, SideSource::Tab(active)]);
        Task::none()
    }
}

/// The work due for the active tab of a window.
fn sync_tab(id: window::Id, tab_id: TabId, tab: &mut Tab) -> Option<Task<Message>> {
    if tab.hex.is_some() {
        return None;
    }
    let path = tab.path.clone()?;
    let document = tab.document()?;
    let encoding = document.encoding().encoding;
    let revision = document.text_revision();
    // Cloning a rope shares its storage.
    let current = document.rope();
    let source = (path, encoding);
    let git = &mut tab.git;
    if git.source.as_ref() != Some(&source) {
        git.source = Some(source.clone());
        git.committed = None;
        git.changes.clear();
        git.changes_revision = None;
        git.stale = true;
        git.reading = false;
    }
    if git.stale && !git.reading {
        git.stale = false;
        git.reading = true;
        return Some(read_committed(id, tab_id, source));
    }
    let committed = git.committed.as_ref()?;
    if git.computing || git.changes_revision == Some(revision) {
        return None;
    }
    git.computing = true;
    let committed_text = committed.text.clone();
    let committed_id = committed.id.clone();
    Some(compute_changes(
        id,
        tab_id,
        committed_id,
        committed_text,
        current,
        revision,
    ))
}

/// Runs `work` on a thread of its own and hands its report to the app.
fn in_background(name: &str, work: impl FnOnce() -> GitReport + Send + 'static) -> Task<Message> {
    let (sender, receiver) = oneshot::channel();
    let spawned = std::thread::Builder::new()
        .name(name.into())
        .spawn(move || {
            // The window may be gone meanwhile.
            let _ = sender.send(work());
        });
    if spawned.is_err() {
        return Task::none();
    }
    Task::perform(receiver, Result::ok).and_then(|report| Task::done(Message::Git(report)))
}

/// Reads the committed version of a tab's file.
fn read_committed(id: window::Id, tab: TabId, source: (PathBuf, TextEncoding)) -> Task<Message> {
    in_background("strax-git-file", move || {
        let committed = committed_version(&source.0, source.1).map(Box::new);
        GitReport::Committed {
            window: id,
            tab,
            source,
            committed,
        }
    })
}

/// The file at `path` in the last commit, read in `encoding`; `None` for
/// every reason there is none.
fn committed_version(path: &Path, encoding: TextEncoding) -> Option<CommittedReport> {
    let root = repository_root(path.parent()?)?;
    let file = Git::find()?.committed(&root, path).ok()??;
    let text = Document::from_bytes_with_encoding(&file.bytes, encoding).rope();
    Some(CommittedReport {
        id: file.id,
        bytes: file.bytes.into(),
        text,
    })
}

/// Compares a tab's text with its committed version.
fn compute_changes(
    id: window::Id,
    tab: TabId,
    committed_id: String,
    committed: Rope,
    current: Rope,
    revision: u64,
) -> Task<Message> {
    in_background("strax-git-lines", move || {
        let committed = text_of(&committed);
        let current = text_of(&current);
        let deadline = Instant::now() + CHANGES_TIME_LIMIT;
        // Nothing cancels it: a newer text waits until it is done.
        let never = AtomicBool::new(false);
        let changes = line_changes(
            &split_lines(&committed),
            &split_lines(&current),
            Some(deadline),
            &never,
        )
        .unwrap_or_default();
        GitReport::Changes {
            window: id,
            tab,
            committed_id,
            revision,
            changes,
        }
    })
}

/// Reads the status of the repository a tree's folder lies in.
fn read_status(id: window::Id, root: PathBuf) -> Task<Message> {
    in_background("strax-git-status", move || {
        let repository = repository_root(&root);
        let status = repository
            .as_deref()
            .and_then(|repository| Git::find()?.status(repository).ok());
        let git_folder = repository
            .map(|repository| repository.join(".git"))
            .filter(|folder| folder.is_dir() && status.is_some());
        GitReport::Status {
            window: id,
            root,
            status,
            git_folder,
        }
    })
}

/// A rope as one string, so its lines can be borrowed.
fn text_of(rope: &Rope) -> String {
    let mut text = String::with_capacity(rope.len_bytes());
    rope.chunks().for_each(|chunk| text.push_str(chunk));
    text
}
