//! The extension thread (GOAL.md, M18): opens views of extensions and
//! renders their lines, so a slow or broken extension never holds up the
//! user interface. The thread starts when the first view opens; it finds
//! the extensions then, and compiles a module the first time one of its
//! views is opened.
//!
//! Requests are handled in batches: of several requests for the lines of
//! one view only the newest is rendered, so fast scrolling costs one
//! call per batch, not one per wheel step.
//!
//! An editable view (the hex editor) gets the edits the application made
//! ([`ByteEdits`], shared, not copied) and shows the bytes with them; the
//! application keeps the edits, their history and the cursor.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use strax_core::extension::{
    Extension, ExtensionError, Found, Limits, Module, Runtime, Source, View, ViewLine,
    find_extensions,
};
use strax_core::{ByteEdits, SaveSnapshot};

use crate::locale::trf;

/// Identifies an open view; the application numbers them.
pub type ViewKey = u64;

/// The bytes a view shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bytes {
    /// A file on disk, read as the extension asks.
    File(PathBuf),
    /// Bytes in memory.
    Memory(Arc<[u8]>),
    /// What saving a document would write; encoded on the thread, so a
    /// large text does not hold up the user interface.
    Text(SaveSnapshot),
}

/// What the application asks of the extension thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// Open the view with the id `view` (such as `hex`) on `bytes`.
    Open {
        key: ViewKey,
        view: String,
        bytes: Bytes,
    },
    /// Show the bytes of the view with `edits`, made on the bytes it
    /// opened with.
    Edits { key: ViewKey, edits: ByteEdits },
    /// Render `count` lines from `first` on.
    Lines {
        key: ViewKey,
        first: u64,
        count: u32,
    },
    /// The view is not needed any more.
    Close { key: ViewKey },
}

/// What the extension thread reports.
#[derive(Debug, Clone)]
pub enum Report {
    /// The view is open.
    Opened {
        key: ViewKey,
        /// The name of the view, from its manifest.
        name: String,
        /// How many lines it has.
        lines: u64,
        /// How many bytes it shows.
        len: u64,
        /// For an editable view: the bytes of each line (`bytes_per_line`
        /// in its manifest).
        bytes_per_line: Option<u16>,
        /// The bytes it shows, shared, when they are in memory rather than
        /// in a file (what saving a text would write).
        memory: Option<Arc<[u8]>>,
        /// From the request to here: finding, compiling, opening, counting.
        took: Duration,
    },
    /// The view shows the edits it was sent; it has `lines` lines for
    /// `len` bytes now.
    Changed { key: ViewKey, lines: u64, len: u64 },
    /// Lines of the view from `first` on; fewer than asked at its end.
    Lines {
        key: ViewKey,
        first: u64,
        lines: Vec<ViewLine>,
    },
    /// The view could not open or stopped; it is closed on the thread.
    Failed { key: ViewKey, message: String },
}

/// The handle of the running extension thread. Dropping every copy and
/// every [`ViewHandle`] ends the thread once it has finished its current
/// batch.
#[derive(Debug, Clone)]
pub struct ExtensionThread {
    requests: Sender<Request>,
}

impl ExtensionThread {
    /// Starts the thread; it looks for extensions in `roots` (see
    /// [`crate::paths::extension_roots`]) and runs them within `limits`.
    /// `deliver` runs on the thread for every report; when it returns
    /// false (nobody listens any more) the thread ends.
    pub fn start(
        roots: Vec<PathBuf>,
        limits: Limits,
        deliver: impl FnMut(Report) -> bool + Send + 'static,
    ) -> std::io::Result<Self> {
        let (requests, receiver) = mpsc::channel();
        thread::Builder::new()
            .name("extensions".into())
            .spawn(move || run(Host::new(roots, limits), &receiver, deliver))?;
        Ok(Self { requests })
    }

    /// Hands a request to the thread; false if the thread has ended.
    pub fn send(&self, request: Request) -> bool {
        self.requests.send(request).is_ok()
    }

    /// Asks the thread to open the view `view` on `bytes` as `key`; the
    /// view is closed when the handle is dropped.
    pub fn open(&self, key: ViewKey, view: &str, bytes: Bytes) -> ViewHandle {
        self.send(Request::Open {
            key,
            view: view.into(),
            bytes,
        });
        ViewHandle {
            key,
            requests: self.requests.clone(),
        }
    }
}

/// An open view on the extension thread; dropping it closes the view, so
/// the bytes and the file it holds are let go wherever its tab goes.
#[derive(Debug)]
pub struct ViewHandle {
    key: ViewKey,
    requests: Sender<Request>,
}

impl ViewHandle {
    /// The key of the view, which its reports carry.
    pub fn key(&self) -> ViewKey {
        self.key
    }

    /// Shows the bytes with `edits`; false if the thread has ended. Lines
    /// asked for before are dropped: ask again.
    pub fn edits(&self, edits: ByteEdits) -> bool {
        self.requests
            .send(Request::Edits {
                key: self.key,
                edits,
            })
            .is_ok()
    }

    /// Asks for `count` lines from `first` on; false if the thread has
    /// ended.
    pub fn lines(&self, first: u64, count: u32) -> bool {
        self.requests
            .send(Request::Lines {
                key: self.key,
                first,
                count,
            })
            .is_ok()
    }
}

impl Drop for ViewHandle {
    fn drop(&mut self) {
        // A thread that has ended has closed every view already.
        let _ = self.requests.send(Request::Close { key: self.key });
    }
}

/// The extensions and the open views, on the extension thread.
struct Host {
    roots: Vec<PathBuf>,
    limits: Limits,
    /// Set up with the first view.
    runtime: Option<Runtime>,
    /// Read with the first view, again when a view is not found.
    found: Option<Found>,
    /// Compiled modules by extension folder.
    modules: HashMap<PathBuf, Module>,
    /// Open views and their names.
    views: HashMap<ViewKey, (String, View)>,
}

fn run(mut host: Host, requests: &Receiver<Request>, mut deliver: impl FnMut(Report) -> bool) {
    while let Ok(first) = requests.recv() {
        let batch = Batch::of(std::iter::once(first).chain(requests.try_iter()));
        let mut reports = Vec::new();
        for change in batch.changes {
            match change {
                Request::Open { key, view, bytes } => reports.push(host.open(key, &view, bytes)),
                Request::Edits { key, edits } => reports.extend(host.edit(key, edits)),
                Request::Close { key } => {
                    host.views.remove(&key);
                }
                Request::Lines { .. } => {}
            }
        }
        for (key, first, count) in batch.lines {
            if let Some(report) = host.lines(key, first, count) {
                reports.push(report);
            }
        }
        for report in reports {
            if !deliver(report) {
                return;
            }
        }
    }
}

/// What a batch of requests comes to.
#[derive(Debug, Default, PartialEq)]
struct Batch {
    /// Opening, editing and closing, in order.
    changes: Vec<Request>,
    /// Then the newest request for lines of each view, unless the view was
    /// opened, edited or closed after it.
    lines: Vec<(ViewKey, u64, u32)>,
}

impl Batch {
    fn of(requests: impl IntoIterator<Item = Request>) -> Self {
        let mut batch = Self::default();
        for request in requests {
            match request {
                Request::Lines { key, first, count } => {
                    batch.lines.retain(|(wanted, ..)| *wanted != key);
                    batch.lines.push((key, first, count));
                }
                Request::Open { key, .. } | Request::Edits { key, .. } | Request::Close { key } => {
                    batch.lines.retain(|(wanted, ..)| *wanted != key);
                    batch.changes.push(request);
                }
            }
        }
        batch
    }
}

impl Host {
    fn new(roots: Vec<PathBuf>, limits: Limits) -> Self {
        Self {
            roots,
            limits,
            runtime: None,
            found: None,
            modules: HashMap::new(),
            views: HashMap::new(),
        }
    }

    fn open(&mut self, key: ViewKey, view_id: &str, bytes: Bytes) -> Report {
        let start = Instant::now();
        match self.open_view(view_id, bytes) {
            Ok((name, mut view, bytes_per_line)) => match view.line_count() {
                Ok(lines) => {
                    let len = view.len();
                    let memory = view.memory();
                    self.views.insert(key, (name.clone(), view));
                    Report::Opened {
                        key,
                        name,
                        lines,
                        len,
                        bytes_per_line,
                        memory,
                        took: start.elapsed(),
                    }
                }
                Err(error) => Report::Failed {
                    key,
                    message: stopped(&name, &error),
                },
            },
            Err(message) => Report::Failed { key, message },
        }
    }

    /// The view's name, the view and its bytes per line if it is
    /// editable, or a message saying what failed.
    fn open_view(
        &mut self,
        view_id: &str,
        bytes: Bytes,
    ) -> Result<(String, View, Option<u16>), String> {
        let (extension, index) = self.find(view_id)?;
        let info = &extension.manifest.views[index];
        let name = info.name.clone();
        let bytes_per_line = info.bytes_per_line;
        let source = match bytes {
            Bytes::File(path) => Source::open(&path)
                .map_err(|error| format!("{} could not be read: {error}", path.display()))?,
            Bytes::Memory(bytes) => Source::from_bytes(bytes),
            Bytes::Text(snapshot) => Source::from_bytes(snapshot.to_bytes().map_err(|error| {
                trf(
                    "The bytes saving would write cannot be shown: {}",
                    &[&error],
                )
            })?),
        };
        let runtime = match &mut self.runtime {
            Some(runtime) => runtime,
            None => self
                .runtime
                .insert(Runtime::new().map_err(|error| stopped(&name, &error))?),
        };
        let module = match self.modules.get(&extension.dir) {
            Some(module) => module.clone(),
            None => {
                let module = runtime
                    .load(&extension)
                    .map_err(|error| stopped(&name, &error))?;
                self.modules.insert(extension.dir.clone(), module.clone());
                module
            }
        };
        let mut view = runtime
            .open(&module, index, source, self.limits)
            .map_err(|error| stopped(&name, &error))?;
        if bytes_per_line.is_some() {
            view = view.with_byte_places();
        }
        Ok((name, view, bytes_per_line))
    }

    /// The extension offering `view_id`; the folders are read again if no
    /// extension known so far offers it, so one installed meanwhile counts.
    fn find(&mut self, view_id: &str) -> Result<(Extension, usize), String> {
        let known = self
            .found
            .as_ref()
            .and_then(|found| found.view(view_id))
            .map(|(extension, index)| (extension.clone(), index));
        if let Some(known) = known {
            return Ok(known);
        }
        let found = self.found.insert(find_extensions(&self.roots));
        if let Some((extension, index)) = found.view(view_id) {
            return Ok((extension.clone(), index));
        }
        Err(not_found(view_id, &self.roots, found))
    }

    fn edit(&mut self, key: ViewKey, edits: ByteEdits) -> Option<Report> {
        let (name, view) = self.views.get_mut(&key)?;
        view.set_edits(edits);
        Some(match view.line_count() {
            Ok(lines) => Report::Changed {
                key,
                lines,
                len: view.len(),
            },
            Err(error) => {
                let message = stopped(name, &error);
                self.views.remove(&key);
                Report::Failed { key, message }
            }
        })
    }

    fn lines(&mut self, key: ViewKey, first: u64, count: u32) -> Option<Report> {
        let (name, view) = self.views.get_mut(&key)?;
        Some(match view.lines(first, count) {
            Ok(lines) => Report::Lines { key, first, lines },
            Err(error) => {
                let message = stopped(name, &error);
                self.views.remove(&key);
                Report::Failed { key, message }
            }
        })
    }
}

fn stopped(name: &str, error: &ExtensionError) -> String {
    trf("The {} view stopped: {}.", &[&name, &error])
}

/// Names the folders looked in, and the extensions that could not be read
/// there, which may be the one that was meant.
fn not_found(view_id: &str, roots: &[PathBuf], found: &Found) -> String {
    let folders: Vec<String> = roots
        .iter()
        .map(|root| root.display().to_string())
        .collect();
    let mut message = trf(
        "No extension offers a {} view. Strax looks for extensions in {}.",
        &[&view_id, &folders.join(", ")],
    );
    for problem in &found.problems {
        message.push_str(&format!(" {problem}."));
    }
    message
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(key: ViewKey, first: u64) -> Request {
        Request::Lines {
            key,
            first,
            count: 60,
        }
    }

    #[test]
    fn a_batch_renders_only_the_newest_lines_of_each_view() {
        let batch = Batch::of([lines(1, 0), lines(2, 5), lines(1, 30), lines(1, 60)]);
        assert!(batch.changes.is_empty());
        assert_eq!(batch.lines, [(2, 5, 60), (1, 60, 60)]);
    }

    #[test]
    fn lines_asked_before_an_edit_are_dropped_and_the_edit_kept_in_order() {
        let edits = Request::Edits {
            key: 1,
            edits: ByteEdits::new(10),
        };
        let batch = Batch::of([lines(1, 0), edits.clone(), lines(1, 5), lines(2, 0)]);
        assert_eq!(batch.changes, [edits]);
        assert_eq!(batch.lines, [(1, 5, 60), (2, 0, 60)]);
    }

    #[test]
    fn lines_asked_before_a_view_closes_or_reopens_are_dropped() {
        let open = Request::Open {
            key: 2,
            view: "hex".into(),
            bytes: Bytes::Memory(Arc::from(&[][..])),
        };
        let batch = Batch::of([
            lines(1, 0),
            lines(2, 0),
            Request::Close { key: 1 },
            open.clone(),
        ]);
        assert_eq!(batch.changes, [Request::Close { key: 1 }, open]);
        assert!(batch.lines.is_empty());
    }
}
