//! Writes the session and the recovery copies on a background thread, so the
//! user interface never waits for the disk. Jobs run in the order they were
//! sent; the thread starts with the first job, never at start-up.

use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use strax_core::{TextSnapshot, write_file_atomically};

use crate::locale::trf;
use crate::recovery;

/// Something to write or delete.
#[derive(Debug)]
pub enum Job {
    /// Write the recovery copy `name` with this text.
    Backup { name: String, text: TextSnapshot },
    /// Delete the recovery copy `name`; its tab was saved or closed.
    RemoveBackup { name: String },
    /// Write the session file. With `sweep`, recovery copies not in `keep`
    /// are deleted afterwards (only the instance that owns the data folder
    /// may do that).
    Session {
        text: String,
        keep: HashSet<String>,
        sweep: bool,
    },
}

enum Request {
    Job(Job),
    /// Answer once every job sent before is done.
    Flush(mpsc::Sender<()>),
}

/// Paths of the files the worker writes.
#[derive(Debug, Clone)]
struct Targets {
    session_file: PathBuf,
    recovery_dir: PathBuf,
}

/// The background writer.
#[derive(Debug)]
pub struct Persister {
    targets: Targets,
    sender: Option<mpsc::Sender<Request>>,
    /// The last failure, for the user.
    error: Arc<Mutex<Option<String>>>,
}

impl Persister {
    /// A writer for the session file and the recovery folder. No thread yet.
    pub fn new(session_file: PathBuf, recovery_dir: PathBuf) -> Self {
        Self {
            targets: Targets {
                session_file,
                recovery_dir,
            },
            sender: None,
            error: Arc::default(),
        }
    }

    /// Queues a job. If no thread can be started, the job runs right here.
    pub fn send(&mut self, job: Job) {
        let request = match self.sender() {
            Some(sender) => sender.send(Request::Job(job)),
            None => {
                run(&self.targets, job, &self.error);
                return;
            }
        };
        // The worker only stops when its channel closes, so a failed send
        // means it died; run the job here instead.
        if let Err(mpsc::SendError(Request::Job(job))) = request {
            self.sender = None;
            run(&self.targets, job, &self.error);
        }
    }

    /// Waits until every job sent so far is done, at most `timeout`.
    /// Returns whether everything was written in time.
    pub fn flush(&mut self, timeout: Duration) -> bool {
        let Some(sender) = &self.sender else {
            return true;
        };
        let (done, wait) = mpsc::channel();
        if sender.send(Request::Flush(done)).is_err() {
            return false;
        }
        wait.recv_timeout(timeout).is_ok()
    }

    /// The last failure since asked, as a line for the user.
    pub fn take_error(&self) -> Option<String> {
        self.error.lock().ok()?.take()
    }

    fn sender(&mut self) -> Option<&mpsc::Sender<Request>> {
        if self.sender.is_none() {
            let (sender, receiver) = mpsc::channel::<Request>();
            let targets = self.targets.clone();
            let error = self.error.clone();
            let spawned = thread::Builder::new()
                .name("persist".into())
                .spawn(move || {
                    for request in receiver {
                        match request {
                            Request::Job(job) => run(&targets, job, &error),
                            Request::Flush(done) => {
                                let _ = done.send(());
                            }
                        }
                    }
                });
            if spawned.is_ok() {
                self.sender = Some(sender);
            }
        }
        self.sender.as_ref()
    }
}

fn run(targets: &Targets, job: Job, error: &Mutex<Option<String>>) {
    let result = match &job {
        Job::Backup { name, text } => recovery::write(&targets.recovery_dir, name, text)
            .map_err(|failure| trf("Recovery copy not written: {}", &[&failure])),
        Job::RemoveBackup { name } => recovery::remove(&targets.recovery_dir, name)
            .map_err(|failure| trf("Old recovery copy not deleted: {}", &[&failure])),
        Job::Session { text, keep, sweep } => write_session(targets, text)
            .and_then(|()| {
                if *sweep {
                    recovery::sweep(&targets.recovery_dir, keep).map(|_| ())
                } else {
                    Ok(())
                }
            })
            .map_err(|failure| trf("Session not saved: {}", &[&failure])),
    };
    if let Err(message) = result {
        log::warn!("{message}");
        if let Ok(mut slot) = error.lock() {
            *slot = Some(message);
        }
    }
}

fn write_session(targets: &Targets, text: &str) -> std::io::Result<()> {
    if let Some(folder) = targets.session_file.parent() {
        fs::create_dir_all(folder)?;
    }
    write_file_atomically(&targets.session_file, text.as_bytes())
}
