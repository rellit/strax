//! Files on a server through the system's `sftp` (GOAL.md, M22). A file
//! named `ssh://server/path` is fetched into a copy below the data folder,
//! opened from there like any file, and saving sends the copy back. Signing
//! in is left to OpenSSH: the user's `~/.ssh/config`, keys and agent; a
//! password cannot be asked for, because `sftp` runs without a terminal.
//!
//! Until a saved copy has reached the server, a mark beside it (in a second
//! folder) says so; a mark keeps the copy from being fetched over, so
//! nothing saved is lost when sending fails or Strax quits meanwhile.

use std::ffi::OsString;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use strax_core::{SshPath, sftp_argument, sftp_failure};

use crate::locale::tr;
use crate::program::{find_program, hide_console};

/// Seconds to wait for the server to answer a connection, and between
/// signs of life while a file goes back and forth.
const CONNECT_TIMEOUT: u32 = 15;
const ALIVE_INTERVAL: u32 = 10;

/// The folders of the copies and of the marks of unsent copies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteFolders {
    pub copies: PathBuf,
    pub unsent: PathBuf,
}

impl RemoteFolders {
    /// The folders below `data`, the data folder of Strax.
    pub fn below(data: &Path) -> Self {
        Self {
            copies: data.join("remote"),
            unsent: data.join("remote-unsent"),
        }
    }

    /// The server file whose copy is `path`; `None` for other files.
    pub fn file_of(&self, path: &Path) -> Option<SshPath> {
        SshPath::from_copy_path(&self.copies, path)
    }

    /// The copy of `file`.
    pub fn copy_of(&self, file: &SshPath) -> PathBuf {
        file.copy_path(&self.copies)
    }

    fn mark_of(&self, file: &SshPath) -> PathBuf {
        file.copy_path(&self.unsent)
    }

    /// Whether a saved copy of `file` has not reached the server yet.
    pub fn is_unsent(&self, file: &SshPath) -> bool {
        self.mark_of(file).exists()
    }

    /// Notes that the copy of `file` was saved and still has to be sent.
    pub fn mark_unsent(&self, file: &SshPath) -> io::Result<()> {
        let mark = self.mark_of(file);
        if let Some(folder) = mark.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(mark, b"")
    }

    /// Notes that the copy of `file` is on the server.
    pub fn mark_sent(&self, file: &SshPath) {
        // A mark that is already gone is fine.
        let _ = fs::remove_file(self.mark_of(file));
    }

    /// Removes the copy of `file` unless it still has to be sent.
    pub fn forget(&self, file: &SshPath) {
        if !self.is_unsent(file) {
            let _ = fs::remove_file(self.copy_of(file));
        }
    }
}

/// The system's `sftp`, with options for `ssh`.
#[derive(Debug, Clone)]
pub struct Sftp {
    program: PathBuf,
    /// Extra arguments before the server (tests give their own
    /// configuration with `-F`).
    options: Vec<OsString>,
}

impl Sftp {
    /// The `sftp` in `PATH`; the reason as an error when there is none.
    pub fn find() -> Result<Self, String> {
        find_program("sftp")
            .map(|program| Self {
                program,
                options: Vec::new(),
            })
            .ok_or_else(|| {
                tr("Files on a server need the sftp program of OpenSSH, and it was not found.")
                    .into()
            })
    }

    /// Passes `options` to `sftp` before the server, e.g. `-F config`.
    pub fn with_options(mut self, options: impl IntoIterator<Item = impl Into<OsString>>) -> Self {
        self.options.extend(options.into_iter().map(Into::into));
        self
    }

    /// Fetches `file` into `copy`, which is replaced only once the whole
    /// file has arrived.
    pub fn fetch(&self, file: &SshPath, copy: &Path) -> Result<(), String> {
        let folder = copy
            .parent()
            .ok_or_else(|| tr("The copy has no folder.").to_string())?;
        fs::create_dir_all(folder).map_err(|error| error.to_string())?;
        let part = copy.with_file_name(format!(
            ".{}.part",
            copy.file_name()
                .map_or_else(Default::default, |name| name.to_string_lossy())
        ));
        let command = format!(
            "get {} {}\n",
            remote_argument(file)?,
            local_argument(&part)?
        );
        let result = self.run(file, &command);
        if result.is_err() {
            let _ = fs::remove_file(&part);
            return result;
        }
        fs::rename(&part, copy).map_err(|error| error.to_string())
    }

    /// Sends `copy` to `file` on the server. The file is written in place,
    /// as `sftp put` does, so it keeps its owner and permissions.
    pub fn send(&self, copy: &Path, file: &SshPath) -> Result<(), String> {
        let command = format!("put {} {}\n", local_argument(copy)?, remote_argument(file)?);
        self.run(file, &command)
    }

    /// Runs one batch command against the server of `file`.
    fn run(&self, file: &SshPath, batch: &str) -> Result<(), String> {
        let mut command = Command::new(&self.program);
        // Without -q: it would silence ssh's reasons, e.g. an unknown
        // host key. What sftp prints of its commands goes nowhere.
        command
            .args(["-b", "-"])
            .args(["-o", "BatchMode=yes"])
            .arg("-o")
            .arg(format!("ConnectTimeout={CONNECT_TIMEOUT}"))
            .arg("-o")
            .arg(format!("ServerAliveInterval={ALIVE_INTERVAL}"))
            .args(["-o", "ServerAliveCountMax=3"])
            .args(&self.options);
        if let Some(port) = file.port() {
            command.arg("-P").arg(port.to_string());
        }
        command
            // The server is no option, whatever it is called.
            .arg("--")
            .arg(file.destination())
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        hide_console(&mut command);
        let mut child = command.spawn().map_err(|error| error.to_string())?;
        if let Some(mut input) = child.stdin.take() {
            // A failed write shows in the exit status and the errors.
            let _ = input.write_all(batch.as_bytes());
        }
        let mut errors = String::new();
        if let Some(mut stderr) = child.stderr.take() {
            let _ = stderr.read_to_string(&mut errors);
        }
        let status = child.wait().map_err(|error| error.to_string())?;
        if status.success() {
            Ok(())
        } else {
            Err(sftp_failure(&errors, file.host()))
        }
    }
}

fn remote_argument(file: &SshPath) -> Result<String, String> {
    sftp_argument(&file.remote_path())
        .ok_or_else(|| tr("The path on the server cannot be passed to sftp.").to_string())
}

/// A local path for a batch command; on Windows with `/`, which sftp takes
/// there too, because a backslash would be read as an escape.
fn local_argument(path: &Path) -> Result<String, String> {
    let text = path.to_string_lossy();
    let text = if cfg!(windows) {
        text.replace('\\', "/")
    } else {
        text.into_owned()
    };
    sftp_argument(&text).ok_or_else(|| tr("The copy's path cannot be passed to sftp.").to_string())
}
