//! Downloads through the system's `curl` (Windows 10 and 11 and macOS ship
//! it, most Linux systems too) or `wget`, and starting the programs that
//! install or open a download. Strax carries no HTTP or TLS code of its own
//! (docs/DEPENDENCIES.md, "Updates").

use std::ffi::OsStr;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use sha2::{Digest, Sha256};

use super::{ReleaseFile, UpdateError};

/// Seconds to wait for a connection, and for a whole text or file.
const CONNECT_TIMEOUT: u32 = 20;
const TEXT_TIMEOUT: u32 = 60;
const FILE_TIMEOUT: u32 = 900;

/// The download tool found on this system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Downloader {
    tool: Tool,
    path: PathBuf,
    /// Sent as `User-Agent`: the program and its version, nothing else.
    user_agent: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tool {
    Curl,
    Wget,
}

impl Downloader {
    /// `curl`, else `wget`, from `PATH`.
    pub fn find(user_agent: String) -> Result<Self, UpdateError> {
        [(Tool::Curl, "curl"), (Tool::Wget, "wget")]
            .into_iter()
            .find_map(|(tool, name)| {
                find_program(name).map(|path| Self {
                    tool,
                    path,
                    user_agent: user_agent.clone(),
                })
            })
            .ok_or(UpdateError::NoDownloader)
    }

    /// The body of `url` as text.
    pub fn text(&self, url: &str) -> Result<String, UpdateError> {
        let output = self
            .command(url, None, TEXT_TIMEOUT)
            .stdin(Stdio::null())
            .output()
            .map_err(|error| UpdateError::Io(format!("{}: {error}", self.name())))?;
        if !output.status.success() {
            return Err(self.failure(url, &output.stderr));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    /// Writes `url` to `destination`.
    pub fn file(&self, url: &str, destination: &Path) -> Result<(), UpdateError> {
        let output = self
            .command(url, Some(destination), FILE_TIMEOUT)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .output()
            .map_err(|error| UpdateError::Io(format!("{}: {error}", self.name())))?;
        if !output.status.success() {
            let _ = fs::remove_file(destination);
            return Err(self.failure(url, &output.stderr));
        }
        Ok(())
    }

    /// The command line for `url`, to standard output or into a file. Only
    /// HTTPS is allowed, also after redirects, unless `url` itself is plain
    /// HTTP (a local test server).
    fn command(&self, url: &str, destination: Option<&Path>, timeout: u32) -> Command {
        let mut command = Command::new(&self.path);
        let https = url.starts_with("https://");
        match self.tool {
            Tool::Curl => {
                command.args(["--fail", "--location", "--silent", "--show-error"]);
                if https {
                    command.args(["--proto", "=https", "--proto-redir", "=https"]);
                }
                command
                    .arg("--connect-timeout")
                    .arg(CONNECT_TIMEOUT.to_string())
                    .arg("--max-time")
                    .arg(timeout.to_string())
                    .arg("--user-agent")
                    .arg(&self.user_agent);
                if let Some(destination) = destination {
                    command.arg("--output").arg(destination);
                }
            }
            Tool::Wget => {
                command.args(["--quiet", "--tries=2"]);
                if https {
                    command.arg("--https-only");
                }
                command
                    .arg(format!("--timeout={CONNECT_TIMEOUT}"))
                    .arg(format!("--user-agent={}", self.user_agent))
                    .arg("--output-document")
                    .arg(destination.map_or(OsStr::new("-"), Path::as_os_str));
            }
        }
        command.arg(url);
        hide_console(&mut command);
        command
    }

    fn name(&self) -> &'static str {
        match self.tool {
            Tool::Curl => "curl",
            Tool::Wget => "wget",
        }
    }

    /// The tool's own message, named after the tool, or the tool and the
    /// address.
    fn failure(&self, url: &str, stderr: &[u8]) -> UpdateError {
        let name = self.name();
        let message = String::from_utf8_lossy(stderr);
        let message = message.lines().map(str::trim).find(|line| !line.is_empty());
        UpdateError::Download(match message {
            Some(line) if line.starts_with(&format!("{name}:")) => line.to_string(),
            Some(line) => format!("{name}: {line}"),
            None => format!("{name} could not load {url}"),
        })
    }
}

/// A program in `PATH`, as the shell would find it.
pub fn find_program(name: &str) -> Option<PathBuf> {
    let file = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    };
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|folder| folder.join(&file))
        .find(|candidate| is_program(candidate))
}

#[cfg(unix)]
fn is_program(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(path).is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_program(path: &Path) -> bool {
    path.is_file()
}

/// Programs started from the GUI program on Windows would each open a
/// console window.
fn hide_console(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        /// `CREATE_NO_WINDOW` from the Windows API.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = command;
}

/// Downloads a file of the release to `destination` and checks it against
/// its sum. It is written beside, as `.<name>.part`, and renamed only when
/// complete and correct, so `destination` is never half a file.
pub fn download_checked(
    downloader: &Downloader,
    url: &str,
    file: &ReleaseFile,
    destination: &Path,
) -> Result<(), UpdateError> {
    let folder = destination.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(folder).map_err(|error| io_error(folder, &error))?;
    let partial = folder.join(format!(".{}.part", file.name));
    downloader.file(url, &partial)?;
    let sum = sha256(&partial).map_err(|error| io_error(&partial, &error))?;
    if !sum.eq_ignore_ascii_case(&file.sha256) {
        let _ = fs::remove_file(&partial);
        return Err(UpdateError::Checksum(file.name.clone()));
    }
    fs::rename(&partial, destination).map_err(|error| io_error(destination, &error))
}

/// The SHA-256 sum of a file in lowercase hex.
pub fn sha256(path: &Path) -> io::Result<String> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

/// Makes the downloaded AppImage executable and puts it at `target`; the
/// running one at `current` goes if `target` is another file. The running
/// program keeps its mounted image until it quits.
pub fn put_appimage_in_place(
    downloaded: &Path,
    current: &Path,
    target: &Path,
) -> Result<(), UpdateError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(downloaded, fs::Permissions::from_mode(0o755))
            .map_err(|error| io_error(downloaded, &error))?;
    }
    fs::rename(downloaded, target).map_err(|error| io_error(target, &error))?;
    if target != current {
        let _ = fs::remove_file(current);
    }
    Ok(())
}

/// The command that runs the MSI installer with its normal dialogs; it asks
/// for administrator rights itself.
pub fn installer_command(msi: &Path) -> Command {
    let mut command = Command::new("msiexec");
    command.arg("/i").arg(msi);
    command
}

/// The command that shows a file or address with its default program: the
/// browser for a web page, the Finder for a disk image.
pub fn open_command(target: &OsStr) -> Command {
    let mut command = if cfg!(windows) {
        // `start` in cmd would read `&` in an address as a command
        // separator; the URL handler takes the address as it is.
        let mut command = Command::new("rundll32");
        command.arg("url.dll,FileProtocolHandler");
        command
    } else if cfg!(target_os = "macos") {
        Command::new("open")
    } else {
        Command::new("xdg-open")
    };
    command.arg(target);
    hide_console(&mut command);
    command
}

/// Starts `command` without waiting for it.
pub fn spawn(command: &mut Command) -> Result<(), UpdateError> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
        .map_err(|error| {
            let program = command.get_program().to_string_lossy().into_owned();
            UpdateError::Io(format!("{program} could not be started: {error}"))
        })
}

fn io_error(path: &Path, error: &io::Error) -> UpdateError {
    UpdateError::Io(format!("{}: {error}", path.display()))
}
