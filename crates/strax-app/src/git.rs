//! Git through the system's `git` program (GOAL.md, M21): the version of a
//! file in the last commit, for the marks beside the line numbers and for
//! "Compare with last commit", and the state of the files for the file
//! tree. Strax carries no Git code of its own; without `git` these marks
//! are simply missing (docs/DEPENDENCIES.md, "Git und SSH").
//!
//! Every call runs `git` once and waits for it, so it belongs on a thread
//! of its own. `git` is told not to take optional locks, so a call never
//! gets in the way of the user's own `git` in a terminal.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use strax_core::{BatchAnswer, GitStatus};

use crate::program::{find_program, hide_console};

/// Files larger than this in the last commit get no marks: comparing them
/// on every change would cost more than the marks are worth.
pub const MAX_COMMITTED_LEN: u64 = 16 << 20;

/// The folder of the repository that `folder` lies in: the nearest folder,
/// `folder` itself included, that holds a `.git` folder or file (a work
/// tree or submodule has a file). `None` outside any repository.
pub fn repository_root(folder: &Path) -> Option<PathBuf> {
    folder
        .ancestors()
        .find(|candidate| candidate.join(".git").symlink_metadata().is_ok())
        .map(Path::to_path_buf)
}

/// A file as the last commit has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommittedFile {
    /// Git's object id of the content; equal ids mean equal bytes.
    pub id: String,
    pub bytes: Vec<u8>,
}

/// The system's `git`.
#[derive(Debug)]
pub struct Git {
    program: PathBuf,
}

impl Git {
    /// The `git` in `PATH`, looked up once. `None` where there is none, and
    /// on macOS where `/usr/bin/git` is only the stand-in that offers to
    /// install the developer tools: starting it would show that offer.
    pub fn find() -> Option<&'static Git> {
        static GIT: OnceLock<Option<Git>> = OnceLock::new();
        GIT.get_or_init(|| {
            let program = find_program("git")?;
            if cfg!(target_os = "macos")
                && program == Path::new("/usr/bin/git")
                && !developer_tools_installed()
            {
                return None;
            }
            Some(Git { program })
        })
        .as_ref()
    }

    fn command(&self, root: &Path) -> Command {
        let mut command = Command::new(&self.program);
        command
            .arg("-C")
            .arg(root)
            .arg("--no-optional-locks")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        hide_console(&mut command);
        command
    }

    /// Which files of the repository at `root` differ from the last
    /// commit, staged or not, and which are new.
    pub fn status(&self, root: &Path) -> io::Result<GitStatus> {
        let output = self
            .command(root)
            .args([
                "status",
                "--porcelain=v1",
                "-z",
                "--untracked-files=normal",
                "--ignore-submodules=dirty",
            ])
            .output()?;
        if !output.status.success() {
            return Err(failure(&output.stderr));
        }
        Ok(GitStatus::parse(root, &output.stdout))
    }

    /// The file at `path` as the last commit of the repository at `root`
    /// has it. `None` when it is not in that commit (a new file, a
    /// repository without commits) or larger than [`MAX_COMMITTED_LEN`].
    pub fn committed(&self, root: &Path, path: &Path) -> io::Result<Option<CommittedFile>> {
        let Some(name) = name_in_commit(root, path) else {
            return Ok(None);
        };
        let mut child = self
            .command(root)
            .args(["cat-file", "--batch"])
            .stdin(Stdio::piped())
            .spawn()?;
        let read = (|| {
            let mut input = child
                .stdin
                .take()
                .ok_or_else(|| io::Error::other("no input"))?;
            input.write_all(&name)?;
            // Closing the input lets git end after its answer.
            drop(input);
            let output = child
                .stdout
                .take()
                .ok_or_else(|| io::Error::other("no output"))?;
            read_answer(BufReader::new(output))
        })();
        let read = match read {
            // The rest of a file too large to compare is not read: git can
            // stop.
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Ok(None);
            }
            read => read,
        };
        let mut errors = Vec::new();
        if let Some(mut stderr) = child.stderr.take() {
            let _ = stderr.read_to_end(&mut errors);
        }
        let status = child.wait()?;
        if !status.success() {
            return Err(failure(&errors));
        }
        read
    }
}

/// `HEAD:<path>` and a line feed, the path relative to `root` with `/`.
/// `None` for a path outside `root` or with a line feed in it, which the
/// line-wise request cannot carry.
fn name_in_commit(root: &Path, path: &Path) -> Option<Vec<u8>> {
    let relative = path.strip_prefix(root).ok()?;
    let mut name = b"HEAD:".to_vec();
    for (index, part) in relative.components().enumerate() {
        if index > 0 {
            name.push(b'/');
        }
        name.extend_from_slice(&component_bytes(part.as_os_str())?);
    }
    if name.contains(&b'\n') {
        return None;
    }
    name.push(b'\n');
    Some(name)
}

#[cfg(unix)]
fn component_bytes(part: &std::ffi::OsStr) -> Option<Vec<u8>> {
    use std::os::unix::ffi::OsStrExt;
    Some(part.as_bytes().to_vec())
}

/// Git for Windows takes paths as UTF-8.
#[cfg(not(unix))]
fn component_bytes(part: &std::ffi::OsStr) -> Option<Vec<u8>> {
    part.to_str().map(|text| text.as_bytes().to_vec())
}

/// Reads one answer of `git cat-file --batch`; `Ok(None)` for no file and
/// for one too large to compare.
fn read_answer(mut output: impl BufRead) -> io::Result<Option<CommittedFile>> {
    let mut line = String::new();
    output.read_line(&mut line)?;
    let answer = BatchAnswer::parse(line.trim_end_matches(['\n', '\r']))
        .ok_or_else(|| io::Error::other(format!("git answered {line:?}")))?;
    let BatchAnswer::File { id, len } = answer else {
        return Ok(None);
    };
    if len > MAX_COMMITTED_LEN {
        return Ok(None);
    }
    // At most 16 MiB (checked above), so the length fits.
    let mut bytes = vec![0; len as usize];
    output.read_exact(&mut bytes)?;
    // The line feed after the content: closing the pipe before git wrote
    // it would end git with SIGPIPE.
    io::copy(&mut output, &mut io::sink())?;
    Ok(Some(CommittedFile { id, bytes }))
}

/// The last line git wrote to its error output, as the reason.
fn failure(errors: &[u8]) -> io::Error {
    let text = String::from_utf8_lossy(errors);
    let reason = text
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("git failed");
    io::Error::other(reason.trim().to_string())
}

/// Whether macOS has the developer tools, so `/usr/bin/git` is real.
fn developer_tools_installed() -> bool {
    let mut command = Command::new("/usr/bin/xcode-select");
    command
        .arg("-p")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command.status().is_ok_and(|status| status.success())
}
