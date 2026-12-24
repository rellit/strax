//! How Strax was installed, and what installing a release means for that
//! way (docs/RELEASE.md, "Updates"): the MSI installer runs again, the disk
//! image opens, an AppImage is replaced, an AUR package is rebuilt by the
//! AUR helper, a deb or rpm is left to the package manager; everything else
//! gets the release page.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use super::{Release, ReleaseFile, Source};

/// The system Strax runs on, as far as installing goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum System {
    Windows,
    MacOs,
    Linux,
    Other,
}

impl System {
    /// The system this program was built for.
    pub fn current() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::MacOs
        } else if cfg!(target_os = "linux") {
            Self::Linux
        } else {
            Self::Other
        }
    }
}

/// How the running Strax was installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Install {
    /// The MSI installer (also through winget), in `Program Files`.
    Installer,
    /// `Strax.app` from the disk image.
    DiskImage,
    /// An AppImage at this path.
    AppImage(PathBuf),
    /// A pacman package of this name (`strax`, `strax-bin`) from the AUR.
    Aur(String),
    /// The deb or rpm, updated by apt, dnf or zypper.
    Packaged,
    /// The portable ZIP or tarball, a build from source, or unknown.
    Other,
}

/// What Strax can find out about its installation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    pub system: System,
    /// The program with symbolic links resolved.
    pub executable: Option<PathBuf>,
    /// `$APPIMAGE`: the AppImage the program was started from.
    pub appimage: Option<PathBuf>,
    /// `%ProgramFiles%` and `%ProgramW6432%` on Windows.
    pub program_files: Vec<PathBuf>,
    /// The pacman package that installed `/usr/bin/<program>`.
    pub pacman_package: Option<String>,
    /// Whether the program came in a deb or rpm (see [`has_package_format`]).
    pub packaged: bool,
}

impl Facts {
    /// Looks at the running program: its path, the environment and, for
    /// `/usr/bin/<program>` on Linux, pacman's database. A few file system
    /// calls; meant for a background thread.
    pub fn gather(program: &str) -> Self {
        let system = System::current();
        let executable = std::env::current_exe()
            .ok()
            .map(|path| crate::paths::identity(&path));
        let environment = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty());
        let program_files = ["ProgramFiles", "ProgramW6432"]
            .into_iter()
            .filter_map(environment)
            .map(PathBuf::from)
            .collect();
        let in_usr_bin = executable
            .as_deref()
            .is_some_and(|path| path == Path::new("/usr/bin").join(program));
        let pacman_package = (system == System::Linux && in_usr_bin)
            .then(|| pacman_owner(Path::new("/var/lib/pacman/local"), program))
            .flatten();
        let packaged = system == System::Linux
            && executable
                .as_deref()
                .is_some_and(|path| has_package_format(path, program));
        Self {
            system,
            executable,
            appimage: environment("APPIMAGE").map(PathBuf::from),
            program_files,
            pacman_package,
            packaged,
        }
    }
}

impl Install {
    /// The way of installation the facts point to.
    pub fn from_facts(facts: &Facts) -> Self {
        match facts.system {
            System::Linux => {
                if let Some(appimage) = &facts.appimage {
                    Self::AppImage(appimage.clone())
                } else if let Some(package) = &facts.pacman_package {
                    Self::Aur(package.clone())
                } else if facts.packaged {
                    Self::Packaged
                } else {
                    Self::Other
                }
            }
            System::Windows => {
                let installed = facts.executable.as_deref().is_some_and(|executable| {
                    facts
                        .program_files
                        .iter()
                        .any(|folder| starts_with_ignoring_case(executable, folder))
                });
                if installed {
                    Self::Installer
                } else {
                    Self::Other
                }
            }
            System::MacOs => {
                let in_bundle = facts.executable.as_deref().is_some_and(|executable| {
                    let mut parts = executable.iter().rev().skip(1);
                    parts.next() == Some("MacOS".as_ref())
                        && parts.next() == Some("Contents".as_ref())
                        && parts.next().is_some_and(|bundle| {
                            Path::new(bundle).extension() == Some("app".as_ref())
                        })
                });
                if in_bundle {
                    Self::DiskImage
                } else {
                    Self::Other
                }
            }
            System::Other => Self::Other,
        }
    }
}

/// Windows paths compare without regard to case.
fn starts_with_ignoring_case(path: &Path, folder: &Path) -> bool {
    let path = path.to_string_lossy().to_lowercase();
    let folder = folder.to_string_lossy().to_lowercase();
    let folder = folder.trim_end_matches(['\\', '/']);
    path.strip_prefix(folder)
        .is_some_and(|rest| rest.starts_with(['\\', '/']))
}

/// Whether the installation of `executable` (`<prefix>/bin/<program>`) has
/// the mark that only the deb and rpm packages carry: the file
/// `<prefix>/share/<program>/package-format` with `deb` or `rpm`
/// (packaging/linux/nfpm.yaml).
pub fn has_package_format(executable: &Path, program: &str) -> bool {
    let Some(prefix) = executable.parent().and_then(Path::parent) else {
        return false;
    };
    let mark = prefix.join("share").join(program).join("package-format");
    fs::read_to_string(mark).is_ok_and(|format| matches!(format.trim(), "deb" | "rpm"))
}

/// The package in pacman's database `local` that owns `usr/bin/<program>`.
/// Only folders named after the program are read (`strax-0.1.0-1`,
/// `strax-bin-0.1.0-1`), not the whole database.
fn pacman_owner(local: &Path, program: &str) -> Option<String> {
    let wanted = format!("usr/bin/{program}");
    fs::read_dir(local)
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let package = pacman_package_name(&name)?;
            if package != program && !package.starts_with(&format!("{program}-")) {
                return None;
            }
            let files = fs::read_to_string(entry.path().join("files")).ok()?;
            files
                .lines()
                .any(|line| line == wanted)
                .then(|| package.to_string())
        })
        .next()
}

/// The package name of a folder in pacman's database:
/// `<name>-<version>-<release>`. Names use only the characters pacman
/// allows, so one can go into a shell command as it is.
pub fn pacman_package_name(folder: &str) -> Option<&str> {
    let (rest, _release) = folder.rsplit_once('-')?;
    let (name, _version) = rest.rsplit_once('-')?;
    let allowed = |byte: u8| byte.is_ascii_alphanumeric() || b"@._+-".contains(&byte);
    (!name.is_empty() && name.bytes().all(allowed)).then_some(name)
}

/// What installing a release means for the way Strax was installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plan {
    /// Download the MSI and run it once Strax has quit.
    Installer { file: ReleaseFile, url: String },
    /// Download the disk image and open it once Strax has quit; the user
    /// drags Strax to Applications as the first time.
    DiskImage { file: ReleaseFile, url: String },
    /// Download the new AppImage next to the running one and put it in its
    /// place.
    AppImage {
        file: ReleaseFile,
        url: String,
        /// The running AppImage.
        current: PathBuf,
        /// Where the new one goes (see [`appimage_target`]).
        target: PathBuf,
    },
    /// Rebuild the AUR package with an AUR helper in a terminal.
    Aur { package: String },
    /// Leave it to the package manager; the button opens the release page,
    /// for those who installed the deb or rpm by hand.
    Packaged { url: String },
    /// Open the release page; the user downloads by hand.
    Page { url: String },
}

impl Plan {
    /// The plan for `release`. Without the expected file in the release the
    /// page is the way.
    pub fn new(install: &Install, release: &Release, source: &Source, program: &str) -> Self {
        let version = &release.version;
        let arch = std::env::consts::ARCH;
        let download = |name: String| {
            release
                .file(&name)
                .map(|file| (file.clone(), source.file_url(version, &name)))
        };
        let page = || Self::Page {
            url: source.page_url(version),
        };
        match install {
            Install::Installer => download(format!("{program}-{version}-windows-{arch}.msi"))
                .map_or_else(page, |(file, url)| Self::Installer { file, url }),
            Install::DiskImage => download(format!("{program}-{version}-macos-universal.dmg"))
                .map_or_else(page, |(file, url)| Self::DiskImage { file, url }),
            Install::AppImage(current) => download(format!(
                "{program}-{version}-linux-{arch}.AppImage"
            ))
            .map_or_else(page, |(file, url)| Self::AppImage {
                target: appimage_target(current, &file.name, program, arch),
                file,
                url,
                current: current.clone(),
            }),
            Install::Aur(package) => Self::Aur {
                package: package.clone(),
            },
            Install::Packaged => Self::Packaged {
                url: source.page_url(version),
            },
            Install::Other => page(),
        }
    }
}

/// Where a new AppImage goes. One that still has its release name
/// (`strax-0.1.0-linux-x86_64.AppImage`) is replaced by one with the new
/// release name beside it; one the user renamed (`Strax.AppImage`) keeps
/// its name, so launchers that point to it still work.
pub fn appimage_target(current: &Path, new_name: &str, program: &str, arch: &str) -> PathBuf {
    let released = current
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| {
            name.strip_prefix(&format!("{program}-"))
                .and_then(|rest| rest.strip_suffix(&format!("-linux-{arch}.AppImage")))
                .is_some_and(|version| super::Version::parse(version).is_some())
        });
    if released {
        current.with_file_name(new_name)
    } else {
        current.to_path_buf()
    }
}

/// AUR helpers that rebuild a package with `-S <package>`, in the order
/// they are looked for.
pub const AUR_HELPERS: &[&str] = &["paru", "yay", "pikaur", "trizen"];

/// Terminals and how each runs a command: the arguments before it.
const TERMINALS: &[(&str, &[&str])] = &[
    ("xdg-terminal-exec", &[]),
    ("gnome-terminal", &["--"]),
    ("konsole", &["-e"]),
    ("xfce4-terminal", &["-x"]),
    ("kitty", &[]),
    ("alacritty", &["-e"]),
    ("foot", &[]),
    ("wezterm", &["start", "--"]),
    ("xterm", &["-e"]),
];

/// The terminals to try, in order: `$TERMINAL` first, then the list above.
pub fn terminal_candidates(preferred: Option<OsString>) -> Vec<String> {
    let mut candidates: Vec<String> = preferred
        .and_then(|value| value.into_string().ok())
        .filter(|value| !value.trim().is_empty())
        .into_iter()
        .collect();
    candidates.extend(TERMINALS.iter().map(|(name, _)| name.to_string()));
    candidates
}

/// The command line that opens `terminal` running `command`. A terminal
/// that is not in the list gets `-e`, as most do.
pub fn terminal_command(terminal: &str, command: &[String]) -> Vec<String> {
    let name = Path::new(terminal)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(terminal);
    let before: &[&str] = TERMINALS
        .iter()
        .find(|(known, _)| *known == name)
        .map_or(&["-e"], |(_, before)| before);
    std::iter::once(terminal.to_string())
        .chain(before.iter().map(|part| part.to_string()))
        .chain(command.iter().cloned())
        .collect()
}

/// The shell command run in the terminal: the AUR helper, then a pause so
/// the window stays until its output is read.
pub fn aur_command(helper: &str, package: &str) -> Vec<String> {
    vec![
        "sh".into(),
        "-c".into(),
        format!("{helper} -S {package}; printf '\\nPress Enter to close this window. '; read -r _"),
    ]
}
