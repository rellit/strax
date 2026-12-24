//! New releases of Strax: whether there is one, what changed since the
//! running version, and how to install it in the way Strax was installed
//! (docs/RELEASE.md, "Updates").
//!
//! A check reads two plain text files: `SHA256SUMS` of the latest release,
//! whose file names carry the version and whose sums check the download,
//! and `CHANGELOG.md` at that release's tag. GitHub's `releases/latest`
//! never points to a draft or a pre-release. Both are fetched with the
//! system's `curl` or `wget`. The application checks after the first frame
//! at most once a day, or when asked.

mod changes;
mod fetch;
mod install;
mod version;

use std::fmt;

use crate::locale::{tr, trf};

pub use changes::{Block, Changes, Section};
pub use fetch::{
    Downloader, download_checked, installer_command, open_command, put_appimage_in_place, sha256,
    spawn,
};
pub use install::{
    AUR_HELPERS, Facts, Install, Plan, System, appimage_target, aur_command, has_package_format,
    pacman_package_name, terminal_candidates, terminal_command,
};
pub use version::Version;

/// Seconds between two automatic checks.
pub const CHECK_INTERVAL: i64 = 24 * 60 * 60;

/// Where releases are published.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// `https://github.com/<owner>/<name>/releases`
    releases: String,
    /// The files of the repository by tag:
    /// `https://raw.githubusercontent.com/<owner>/<name>`.
    raw: String,
}

impl Source {
    /// The releases of the GitHub repository at `repository`
    /// (`https://github.com/owner/name`).
    pub fn github(repository: &str) -> Option<Self> {
        let path = repository
            .trim_end_matches('/')
            .strip_prefix("https://github.com/")?;
        let (owner, name) = path.split_once('/')?;
        if owner.is_empty() || name.is_empty() || name.contains('/') {
            return None;
        }
        Some(Self {
            releases: format!("https://github.com/{owner}/{name}/releases"),
            raw: format!("https://raw.githubusercontent.com/{owner}/{name}"),
        })
    }

    /// A server laid out like GitHub at `base`: `<base>/releases/…` and
    /// `<base>/raw/<tag>/CHANGELOG.md`. For tests with a local server.
    pub fn at(base: &str) -> Self {
        let base = base.trim_end_matches('/');
        Self {
            releases: format!("{base}/releases"),
            raw: format!("{base}/raw"),
        }
    }

    /// The checksums of the latest release.
    pub fn checksums_url(&self) -> String {
        format!("{}/latest/download/SHA256SUMS", self.releases)
    }

    /// The changelog as of a release's tag.
    pub fn changelog_url(&self, version: &Version) -> String {
        format!("{}/v{version}/CHANGELOG.md", self.raw)
    }

    /// A file of a release.
    pub fn file_url(&self, version: &Version, name: &str) -> String {
        format!("{}/download/v{version}/{name}", self.releases)
    }

    /// The page of a release.
    pub fn page_url(&self, version: &Version) -> String {
        format!("{}/tag/v{version}", self.releases)
    }
}

/// A file of a release with its SHA-256 sum (lowercase hex).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseFile {
    pub name: String,
    pub sha256: String,
}

/// The latest release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    pub files: Vec<ReleaseFile>,
    /// What changed since the running version; empty if the changelog could
    /// not be read.
    pub changes: Changes,
}

impl Release {
    /// The file of this name, if the release has it.
    pub fn file(&self, name: &str) -> Option<&ReleaseFile> {
        self.files.iter().find(|file| file.name == name)
    }
}

/// The answer of a check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Check {
    /// The running version is the latest one (or newer).
    UpToDate(Version),
    Available(Release),
}

/// Why a check or an installation did not work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateError {
    /// Neither `curl` nor `wget` is installed.
    NoDownloader,
    /// The download tool failed; its message.
    Download(String),
    /// `SHA256SUMS` names no package of Strax.
    NoRelease,
    /// A downloaded file does not match its sum.
    Checksum(String),
    /// Writing, renaming or starting something failed.
    Io(String),
}

impl fmt::Display for UpdateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDownloader => f.write_str(tr("Neither curl nor wget is installed.")),
            Self::Download(message) => write!(f, "{message}"),
            Self::NoRelease => f.write_str(tr("The latest release lists no packages of Strax.")),
            Self::Checksum(name) => f.write_str(&trf(
                "{} arrived damaged: its checksum does not match. Nothing was installed.",
                &[name],
            )),
            Self::Io(message) => write!(f, "{message}"),
        }
    }
}

/// Reads `SHA256SUMS` (`<sum>  <file>` per line, as `sha256sum` writes it).
/// The version comes from the names of the packages:
/// `<program>-<version>-<system>-<arch>.<ext>`.
pub fn parse_checksums(
    text: &str,
    program: &str,
) -> Result<(Version, Vec<ReleaseFile>), UpdateError> {
    let files: Vec<ReleaseFile> = text
        .lines()
        .filter_map(|line| {
            let (sum, name) = line.trim().split_once(char::is_whitespace)?;
            let name = name.trim_start().trim_start_matches('*');
            let valid = sum.len() == 64 && sum.bytes().all(|byte| byte.is_ascii_hexdigit());
            (valid && !name.is_empty()).then(|| ReleaseFile {
                name: name.to_string(),
                sha256: sum.to_ascii_lowercase(),
            })
        })
        .collect();
    let version = files
        .iter()
        .find_map(|file| package_version(&file.name, program))
        .ok_or(UpdateError::NoRelease)?;
    Ok((version, files))
}

/// The version in a package name such as `strax-1.2.0-linux-x86_64.tar.xz`.
fn package_version(name: &str, program: &str) -> Option<Version> {
    let rest = name.strip_prefix(program)?.strip_prefix('-')?;
    ["-windows-", "-macos-", "-linux-"]
        .iter()
        .filter_map(|system| rest.split_once(system))
        .find_map(|(version, _)| Version::parse(version))
}

/// Asks for the latest release. The changelog is a second request; if it
/// fails, the release still counts, without its changes.
pub fn check(
    downloader: &Downloader,
    source: &Source,
    program: &str,
    running: &Version,
) -> Result<Check, UpdateError> {
    let checksums = downloader.text(&source.checksums_url())?;
    let (version, files) = parse_checksums(&checksums, program)?;
    if version <= *running {
        return Ok(Check::UpToDate(version));
    }
    let changes = downloader
        .text(&source.changelog_url(&version))
        .map(|changelog| Changes::between(&changelog, running, &version))
        .unwrap_or_default();
    Ok(Check::Available(Release {
        version,
        files,
        changes,
    }))
}

/// Whether an automatic check is due at `now`, after the last one at
/// `last` (seconds since the Unix epoch). A clock that went back counts as
/// due.
pub fn is_due(last: Option<i64>, now: i64) -> bool {
    last.is_none_or(|last| now < last || now - last >= CHECK_INTERVAL)
}
