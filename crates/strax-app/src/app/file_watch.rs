//! Open files that change on disk (GOAL.md, M24). The folders of the open
//! files are watched after the first frame, each without its subfolders,
//! because many programs save by writing a new file and renaming it over
//! the old one. A tab without unsaved changes takes the new text quietly
//! and keeps its cursors; with changes it asks. A followed tab (`tail -f`)
//! reads only what was appended.

use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use iced::futures::channel::mpsc;
use iced::{Task, window};
use notify::{EventKind, RecursiveMode, Watcher};

use strax_app::paths;
use strax_app::tabs::TabId;
use strax_core::{Command, Document, Motion, TailDecoder};

use super::workspace::{Content, Prompt, Question, Tab};
use super::{App, Message};

/// When and how long the file was when the tab last read or wrote it.
/// Another stamp on disk means someone else changed the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiskStamp {
    modified: SystemTime,
    len: u64,
}

impl DiskStamp {
    /// The stamp of the file at `path`; `None` if it is not there.
    pub fn of(path: &Path) -> Option<Self> {
        let metadata = fs::metadata(path).ok()?;
        Some(Self {
            modified: metadata.modified().ok()?,
            len: metadata.len(),
        })
    }
}

/// A tab that follows its file as it grows (`tail -f`).
pub struct Follow {
    /// How many bytes of the file the text holds.
    offset: u64,
    decoder: TailDecoder,
    /// Whether the tab was read-only before; following makes it so.
    was_read_only: bool,
}

impl std::fmt::Debug for Follow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Follow")
            .field("offset", &self.offset)
            .finish_non_exhaustive()
    }
}

/// The watcher on the folders of the open files.
pub struct FileWatch {
    watcher: notify::RecommendedWatcher,
    watched: Vec<PathBuf>,
}

/// Shown when a file is gone from disk.
const DELETED: &str = "The file was deleted or moved on disk. Saving writes it again.";

impl App {
    /// Watches the folders of the open files, from the first frame on;
    /// called after every message, it only acts when the folders change.
    pub(super) fn sync_file_watch(&mut self) -> Task<Message> {
        if !self.started {
            return Task::none();
        }
        let mut folders: Vec<PathBuf> = self
            .windows
            .iter()
            .flat_map(|(_, window)| window.tabs.iter())
            .filter(|(_, tab)| matches!(tab.content, Content::Ready(_)))
            .filter_map(|(_, tab)| tab.path.as_deref()?.parent().map(Path::to_path_buf))
            .collect();
        folders.sort();
        folders.dedup();
        let mut task = Task::none();
        if self.file_watch.is_none() {
            if folders.is_empty() {
                return Task::none();
            }
            let Some((watch, started)) = FileWatch::start() else {
                return Task::none();
            };
            self.file_watch = Some(watch);
            task = started;
        }
        if let Some(watch) = &mut self.file_watch
            && watch.watched != folders
        {
            watch.follow(folders);
        }
        task
    }

    /// Something happened to `path` in a watched folder.
    pub(super) fn on_open_file_changed(&mut self, path: PathBuf) -> Task<Message> {
        let identity = paths::identity(&path);
        let tabs: Vec<(window::Id, TabId)> = self
            .windows
            .iter()
            .flat_map(|(id, window)| {
                window
                    .tabs
                    .iter()
                    .filter(|(_, tab)| tab.path.as_ref() == Some(&identity))
                    .map(move |(tab, _)| (*id, tab))
            })
            .collect();
        for (id, tab) in tabs {
            self.check_disk(id, tab);
        }
        Task::none()
    }

    /// Compares a tab's file with what the tab last read or wrote and
    /// acts on a difference.
    fn check_disk(&mut self, id: window::Id, tab_id: TabId) {
        let prompt_open = self
            .window(id)
            .is_some_and(|window| window.prompt.is_some());
        let Some(tab) = self.tab_mut(id, tab_id) else {
            return;
        };
        // The hex view reads the file itself; a comparison has no file.
        let Some(path) = tab.path.clone().filter(|_| tab.hex.is_none()) else {
            return;
        };
        let Content::Ready(document) = &tab.content else {
            return;
        };
        let now = DiskStamp::of(&path);
        if now == tab.disk {
            return;
        }
        let Some(stamp) = now else {
            tab.disk = None;
            tab.notice = Some(DELETED.into());
            return;
        };
        if tab.follow.is_some() {
            follow_file(tab, &path);
            return;
        }
        if !document.is_dirty() {
            reload_tab(tab, &path);
            return;
        }
        // Asked once per change: the stamp counts as seen.
        tab.disk = Some(stamp);
        let question = format!(
            "{} changed on disk. Reload it and lose your changes, or keep your version?",
            paths::label(&path)
        );
        if prompt_open {
            tab.notice = Some(question);
            return;
        }
        if let Some(window) = self.window_mut(id) {
            window.prompt = Some(Prompt {
                tab: tab_id,
                question: Question::ChangedOnDisk,
                text: question,
            });
        }
    }

    /// The answer "Reload" to [`Question::ChangedOnDisk`].
    pub(super) fn reload_from_disk(&mut self, id: window::Id, tab_id: TabId) {
        let Some(tab) = self.tab_mut(id, tab_id) else {
            return;
        };
        if let Some(path) = tab.path.clone() {
            reload_tab(tab, &path);
        }
    }

    /// View › Show › Follow: the tab follows its file as it grows, or
    /// stops doing so.
    pub(super) fn toggle_follow(&mut self, id: window::Id) {
        let Some(tab) = self.focused_tab_mut(id) else {
            return;
        };
        if let Some(follow) = tab.follow.take() {
            if let Some(document) = tab.document_mut() {
                document.set_read_only(follow.was_read_only);
            }
            return;
        }
        let Some(path) = tab.path.clone() else {
            tab.notice = Some("Only a file on disk can be followed. Save it first.".into());
            return;
        };
        if tab.document().is_some_and(Document::is_dirty) {
            tab.notice = Some(
                "Following shows the file as it grows on disk. Save or undo your changes first."
                    .into(),
            );
            return;
        }
        start_following(tab, &path);
    }
}

impl FileWatch {
    /// A watcher that reports the paths that change in its folders.
    fn start() -> Option<(Self, Task<Message>)> {
        let (sender, receiver) = mpsc::unbounded();
        let watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
            let Ok(event) = event else {
                return;
            };
            if matches!(event.kind, EventKind::Access(_)) {
                return;
            }
            for path in event.paths {
                let _ = sender.unbounded_send(path);
            }
        })
        .ok()?;
        // The stream ends when the watcher is dropped with its sender.
        let task = Task::run(receiver, Message::OpenFileChanged);
        Some((
            Self {
                watcher,
                watched: Vec::new(),
            },
            task,
        ))
    }

    fn follow(&mut self, folders: Vec<PathBuf>) {
        for gone in self
            .watched
            .iter()
            .filter(|folder| !folders.contains(folder))
        {
            let _ = self.watcher.unwatch(gone);
        }
        for added in folders
            .iter()
            .filter(|folder| !self.watched.contains(folder))
        {
            // A folder that cannot be watched only misses the changes;
            // saving still asks before it writes over one.
            let _ = self.watcher.watch(added, RecursiveMode::NonRecursive);
        }
        self.watched = folders;
    }
}

/// Reads the whole file into the tab's document.
fn reload_tab(tab: &mut Tab, path: &Path) {
    let stamp = DiskStamp::of(path);
    let Ok(bytes) = fs::read(path) else {
        return;
    };
    let Some(document) = tab.document_mut() else {
        return;
    };
    if document.reload(&bytes) {
        tab.notice = None;
    } else {
        tab.notice = Some(format!(
            "The file changed on disk, but its bytes are not valid {}. Reopen it with another character set.",
            document.encoding().encoding.name()
        ));
    }
    tab.disk = stamp;
}

/// Starts following: the text becomes the file as it is now, read-only,
/// with the cursor at the end.
fn start_following(tab: &mut Tab, path: &Path) {
    let stamp = DiskStamp::of(path);
    let Ok(bytes) = fs::read(path) else {
        tab.notice = Some(format!("{} cannot be read.", path.display()));
        return;
    };
    let Some(document) = tab.document_mut() else {
        return;
    };
    if !document.reload(&bytes) {
        tab.notice = Some(format!(
            "The file's bytes are not valid {}; it cannot be followed.",
            document.encoding().encoding.name()
        ));
        return;
    }
    let was_read_only = document.is_read_only();
    document.set_read_only(true);
    document.apply(Command::Move {
        motion: Motion::DocumentEnd,
        extend: false,
    });
    tab.follow = Some(Follow {
        offset: bytes.len() as u64,
        decoder: TailDecoder::new(document.encoding().encoding),
        was_read_only,
    });
    tab.disk = stamp;
    tab.notice = None;
}

/// Reads what was appended to a followed file. A file that got shorter
/// (truncated or rotated) is read again from the start.
fn follow_file(tab: &mut Tab, path: &Path) {
    let stamp = DiskStamp::of(path);
    let Some(follow) = &mut tab.follow else {
        return;
    };
    let len = stamp.map_or(0, |stamp| stamp.len);
    if len < follow.offset {
        let was_read_only = follow.was_read_only;
        start_following(tab, path);
        if let Some(follow) = &mut tab.follow {
            follow.was_read_only = was_read_only;
        }
        return;
    }
    let Some(appended) = read_from(path, follow.offset) else {
        return;
    };
    follow.offset += appended.len() as u64;
    let text = follow.decoder.decode(&appended);
    tab.disk = stamp;
    let Some(document) = tab.document_mut() else {
        return;
    };
    // The view follows the end while the cursor is there.
    let at_end = document.selections().primary().head == document.len_chars();
    document.append_from_disk(&text);
    if at_end {
        document.apply(Command::Move {
            motion: Motion::DocumentEnd,
            extend: false,
        });
    }
}

/// The bytes of the file from `offset` to its end.
fn read_from(path: &Path, offset: u64) -> Option<Vec<u8>> {
    let mut file = File::open(path).ok()?;
    file.seek(SeekFrom::Start(offset)).ok()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use strax_core::Loaded;

    use super::*;

    fn tab_for(path: &Path) -> Tab {
        let Ok(Loaded::Text(document)) = Document::open(path) else {
            panic!("a text file");
        };
        let mut tab = Tab::with_document(document);
        tab.disk = DiskStamp::of(path);
        tab
    }

    #[test]
    fn a_file_that_changed_gets_another_stamp() {
        let folder = tempfile::tempdir().expect("temp dir");
        let path = folder.path().join("notes.txt");
        fs::write(&path, "one").expect("write");
        let before = DiskStamp::of(&path);
        fs::write(&path, "one two").expect("write");
        assert_ne!(DiskStamp::of(&path), before);
        fs::remove_file(&path).expect("remove");
        assert_eq!(DiskStamp::of(&path), None);
    }

    #[test]
    fn a_reloaded_tab_shows_the_new_text_and_stays_saved() {
        let folder = tempfile::tempdir().expect("temp dir");
        let path = folder.path().join("notes.txt");
        fs::write(&path, "one\n").expect("write");
        let mut tab = tab_for(&path);
        fs::write(&path, "one\ntwo\n").expect("write");
        reload_tab(&mut tab, &path);
        let document = tab.document().expect("document");
        assert_eq!(document.contents(), "one\ntwo\n");
        assert!(!document.is_dirty());
        assert_eq!(tab.disk, DiskStamp::of(&path));
    }

    #[test]
    fn a_followed_file_gets_what_was_appended_and_the_cursor_stays_at_the_end() {
        let folder = tempfile::tempdir().expect("temp dir");
        let path = folder.path().join("app.log");
        fs::write(&path, "started\n").expect("write");
        let mut tab = tab_for(&path);
        start_following(&mut tab, &path);
        let mut file = fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .expect("open");
        std::io::Write::write_all(&mut file, "ready ✓\n".as_bytes()).expect("append");
        follow_file(&mut tab, &path);
        let document = tab.document().expect("document");
        assert_eq!(document.contents(), "started\nready ✓\n");
        assert!(document.is_read_only());
        assert_eq!(document.selections().primary().head, document.len_chars());
    }

    #[test]
    fn a_followed_file_that_was_truncated_is_read_from_the_start() {
        let folder = tempfile::tempdir().expect("temp dir");
        let path = folder.path().join("app.log");
        fs::write(&path, "a long first log\n").expect("write");
        let mut tab = tab_for(&path);
        start_following(&mut tab, &path);
        // A later modification time, also on file systems with coarse ones.
        std::thread::sleep(Duration::from_millis(20));
        fs::write(&path, "new\n").expect("write");
        follow_file(&mut tab, &path);
        assert_eq!(tab.document().expect("document").contents(), "new\n");
    }

    #[test]
    fn following_ends_with_the_read_only_state_from_before() {
        let folder = tempfile::tempdir().expect("temp dir");
        let path = folder.path().join("app.log");
        fs::write(&path, "x\n").expect("write");
        let mut tab = tab_for(&path);
        start_following(&mut tab, &path);
        let follow = tab.follow.take().expect("following");
        assert!(!follow.was_read_only);
    }
}
