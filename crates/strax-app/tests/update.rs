//! Looking for new releases and planning their installation
//! (`strax_app::update`).

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::thread;

use strax_app::update::{
    Block, Changes, Check, Downloader, Facts, Install, Plan, Release, ReleaseFile, Source, System,
    UpdateError, Version, appimage_target, check, download_checked, has_package_format, is_due,
    pacman_package_name, parse_checksums, sha256, terminal_candidates, terminal_command,
};

const ARCH: &str = std::env::consts::ARCH;
/// An architecture that is not the one running the tests, for a package the
/// update must not pick.
const OTHER_ARCH: &str = if cfg!(target_arch = "aarch64") {
    "x86_64"
} else {
    "aarch64"
};

fn version(text: &str) -> Version {
    Version::parse(text).expect("a valid version")
}

fn sum(digit: char) -> String {
    std::iter::repeat_n(digit, 64).collect()
}

fn checksums(version: &str) -> String {
    [
        format!("{}  strax-{version}-linux-{OTHER_ARCH}.AppImage", sum('a')),
        format!("{}  strax-{version}-linux-{ARCH}.AppImage", sum('b')),
        format!("{}  strax-{version}-linux-{ARCH}.tar.xz", sum('c')),
        format!("{}  strax-{version}-macos-universal.dmg", sum('d')),
        format!("{}  strax-{version}-windows-{ARCH}.msi", sum('E')),
        format!("{}  strax-{version}-windows-{ARCH}.zip", sum('f')),
    ]
    .join("\n")
}

fn release(version_text: &str) -> Release {
    let (version, files) = parse_checksums(&checksums(version_text), "strax").expect("checksums");
    Release {
        version,
        files,
        changes: Changes::default(),
    }
}

fn source() -> Source {
    Source::github("https://github.com/rellit/strax").expect("a GitHub address")
}

fn facts(system: System) -> Facts {
    Facts {
        system,
        executable: None,
        appimage: None,
        program_files: Vec::new(),
        pacman_package: None,
        packaged: false,
    }
}

#[test]
fn versions_order_by_semantic_versioning() {
    let ordered = [
        "0.1.0",
        "0.1.1",
        "0.2.0",
        "0.10.0",
        "1.0.0-alpha",
        "1.0.0-alpha.1",
        "1.0.0-alpha.beta",
        "1.0.0-beta.2",
        "1.0.0-beta.11",
        "1.0.0-rc.1",
        "1.0.0",
    ];
    for pair in ordered.windows(2) {
        assert!(version(pair[0]) < version(pair[1]), "{pair:?}");
    }
}

#[test]
fn a_leading_v_and_build_metadata_do_not_count() {
    assert_eq!(version("v1.2.3+build.7"), version("1.2.3"));
    assert_eq!(version("1.2.3-rc.1").to_string(), "1.2.3-rc.1");
}

#[test]
fn malformed_versions_are_rejected() {
    for text in [
        "",
        "1.2",
        "1.2.3.4",
        "01.2.3",
        "1.2.3-",
        "1.2.x",
        "1.2.3-r c",
    ] {
        assert_eq!(Version::parse(text), None, "{text:?}");
    }
}

#[test]
fn the_release_version_comes_from_the_package_names() {
    let (version, files) = parse_checksums(&checksums("0.2.0"), "strax").expect("checksums");
    assert_eq!(version, self::version("0.2.0"));
    assert_eq!(files.len(), 6);
    let msi = format!("strax-0.2.0-windows-{ARCH}.msi");
    let msi = files.iter().find(|file| file.name == msi).expect("the MSI");
    assert_eq!(msi.sha256, sum('e'), "sums are kept in lowercase");
}

#[test]
fn checksums_in_binary_mode_are_read_too() {
    let text = format!("{} *strax-0.3.0-linux-x86_64.tar.xz\n", sum('1'));
    let (version, files) = parse_checksums(&text, "strax").expect("checksums");
    assert_eq!(version, self::version("0.3.0"));
    assert_eq!(files[0].name, "strax-0.3.0-linux-x86_64.tar.xz");
}

#[test]
fn checksums_without_packages_of_strax_name_no_release() {
    let text = format!(
        "{}  other-1.0.0-linux-x86_64.tar.xz\nnot a line\n",
        sum('1')
    );
    assert_eq!(parse_checksums(&text, "strax"), Err(UpdateError::NoRelease));
}

const CHANGELOG: &str = "# Changelog

Intro text.

## [Unreleased]

- Not out yet.

## [0.4.0] - 2027-02-01

- Beyond the latest release.

## [0.3.0] - 2027-01-10

The third version.

### Added

- Updates: Strax looks for new
  releases once a day.
- A second item.

### Fixed

- Thin text with the GPU renderer.

## [0.2.0] - 2026-12-20

### Changed

- Faster start.

## [0.1.0] - 2026-12-04

- The first version.
";

#[test]
fn changes_cover_the_versions_after_the_running_one_up_to_the_latest() {
    let changes = Changes::between(CHANGELOG, &version("0.1.0"), &version("0.3.0"));
    let versions: Vec<String> = changes
        .sections
        .iter()
        .map(|section| section.version.to_string())
        .collect();
    assert_eq!(versions, ["0.3.0", "0.2.0"]);
    assert_eq!(changes.sections[0].date.as_deref(), Some("2027-01-10"));
}

#[test]
fn wrapped_lines_are_joined_into_items_and_paragraphs() {
    let changes = Changes::between(CHANGELOG, &version("0.2.0"), &version("0.3.0"));
    assert_eq!(
        changes.sections[0].blocks,
        [
            Block::Paragraph("The third version.".into()),
            Block::Heading("Added".into()),
            Block::Item("Updates: Strax looks for new releases once a day.".into()),
            Block::Item("A second item.".into()),
            Block::Heading("Fixed".into()),
            Block::Item("Thin text with the GPU renderer.".into()),
        ]
    );
}

#[test]
fn a_changelog_without_newer_sections_gives_no_changes() {
    let changes = Changes::between(CHANGELOG, &version("0.4.0"), &version("0.4.0"));
    assert!(changes.is_empty());
}

#[test]
fn github_addresses_lead_to_the_release_files() {
    let source = source();
    let version = version("0.2.0");
    assert_eq!(
        source.checksums_url(),
        "https://github.com/rellit/strax/releases/latest/download/SHA256SUMS"
    );
    assert_eq!(
        source.changelog_url(&version),
        "https://raw.githubusercontent.com/rellit/strax/v0.2.0/CHANGELOG.md"
    );
    assert_eq!(
        source.file_url(&version, "a.msi"),
        "https://github.com/rellit/strax/releases/download/v0.2.0/a.msi"
    );
    assert_eq!(
        source.page_url(&version),
        "https://github.com/rellit/strax/releases/tag/v0.2.0"
    );
    assert_eq!(Source::github("https://gitlab.com/rellit/strax"), None);
}

#[test]
fn a_check_is_due_once_a_day() {
    let day = 24 * 60 * 60;
    assert!(is_due(None, 1_000_000));
    assert!(!is_due(Some(1_000_000), 1_000_000 + day - 1));
    assert!(is_due(Some(1_000_000), 1_000_000 + day));
    assert!(is_due(Some(1_000_000), 999_000), "the clock went back");
}

#[test]
fn an_appimage_is_known_by_its_environment() {
    let mut facts = facts(System::Linux);
    facts.executable = Some("/tmp/.mount_straxAb12/usr/bin/strax".into());
    facts.appimage = Some("/home/u/Apps/strax-0.1.0-linux-x86_64.AppImage".into());
    assert_eq!(
        Install::from_facts(&facts),
        Install::AppImage("/home/u/Apps/strax-0.1.0-linux-x86_64.AppImage".into())
    );
}

#[test]
fn a_pacman_package_means_the_aur() {
    let mut facts = facts(System::Linux);
    facts.executable = Some("/usr/bin/strax".into());
    facts.pacman_package = Some("strax-bin".into());
    assert_eq!(
        Install::from_facts(&facts),
        Install::Aur("strax-bin".into())
    );
    facts.pacman_package = None;
    assert_eq!(Install::from_facts(&facts), Install::Other);
}

#[test]
fn a_deb_or_rpm_belongs_to_the_package_manager() {
    let mut facts = facts(System::Linux);
    facts.executable = Some("/usr/bin/strax".into());
    facts.packaged = true;
    assert_eq!(Install::from_facts(&facts), Install::Packaged);
}

#[test]
fn the_mark_of_deb_and_rpm_lies_beside_the_grammars() {
    let prefix = tempfile::tempdir().expect("a temporary folder");
    let program = prefix.path().join("bin/strax");
    let shared = prefix.path().join("share/strax");
    std::fs::create_dir_all(&shared).expect("share");
    assert!(!has_package_format(&program, "strax"), "the tarball");
    for (content, expected) in [("deb\n", true), ("rpm\n", true), ("other\n", false)] {
        std::fs::write(shared.join("package-format"), content).expect("the mark");
        assert_eq!(has_package_format(&program, "strax"), expected, "{content}");
    }
}

/// Released versions read the version from the first name they understand,
/// and deb and rpm come first in the sorted list.
#[test]
fn deb_and_rpm_names_do_not_change_the_version() {
    let text = format!(
        "{}  strax-0.2.0-1.x86_64.rpm\n{}  strax_0.2.0-1_amd64.deb\n{}",
        sum('1'),
        sum('2'),
        checksums("0.2.0")
    );
    let (found, _) = parse_checksums(&text, "strax").expect("checksums");
    assert_eq!(found, version("0.2.0"));
}

#[test]
fn pacman_folders_name_their_package() {
    assert_eq!(pacman_package_name("strax-bin-0.1.0-1"), Some("strax-bin"));
    assert_eq!(pacman_package_name("strax-0.1.0-2"), Some("strax"));
    assert_eq!(
        pacman_package_name("strax-git-0.1.0.r5.g1a2b3c4-1"),
        Some("strax-git")
    );
    assert_eq!(pacman_package_name("strax"), None);
    assert_eq!(pacman_package_name("bad;name-1.0-1"), None);
}

#[test]
fn the_msi_installs_below_program_files() {
    let mut facts = facts(System::Windows);
    facts.program_files = vec![PathBuf::from(r"C:\Program Files")];
    facts.executable = Some(PathBuf::from(r"C:\PROGRAM FILES\Strax\strax.exe"));
    assert_eq!(Install::from_facts(&facts), Install::Installer);
    facts.executable = Some(PathBuf::from(r"C:\Program Files Tools\strax.exe"));
    assert_eq!(Install::from_facts(&facts), Install::Other);
    facts.executable = Some(PathBuf::from(r"D:\Tools\strax\strax.exe"));
    assert_eq!(
        Install::from_facts(&facts),
        Install::Other,
        "the portable ZIP"
    );
}

#[test]
fn an_app_bundle_came_from_the_disk_image() {
    let mut facts = facts(System::MacOs);
    facts.executable = Some("/Applications/Strax.app/Contents/MacOS/strax".into());
    assert_eq!(Install::from_facts(&facts), Install::DiskImage);
    facts.executable = Some("/Users/u/.cargo/bin/strax".into());
    assert_eq!(Install::from_facts(&facts), Install::Other);
}

#[test]
fn each_installation_gets_its_own_package() {
    let release = release("0.2.0");
    let source = source();
    let download =
        |name: String| format!("https://github.com/rellit/strax/releases/download/v0.2.0/{name}");
    match Plan::new(&Install::Installer, &release, &source, "strax") {
        Plan::Installer { file, url } => {
            assert_eq!(file.name, format!("strax-0.2.0-windows-{ARCH}.msi"));
            assert_eq!(url, download(file.name.clone()));
        }
        other => panic!("{other:?}"),
    }
    match Plan::new(&Install::DiskImage, &release, &source, "strax") {
        Plan::DiskImage { file, .. } => assert_eq!(file.name, "strax-0.2.0-macos-universal.dmg"),
        other => panic!("{other:?}"),
    }
    let current = PathBuf::from(format!("/apps/strax-0.1.0-linux-{ARCH}.AppImage"));
    match Plan::new(
        &Install::AppImage(current.clone()),
        &release,
        &source,
        "strax",
    ) {
        Plan::AppImage {
            file,
            current: running,
            target,
            ..
        } => {
            assert_eq!(file.sha256, sum('b'));
            assert_eq!(running, current);
            assert_eq!(
                target,
                PathBuf::from(format!("/apps/strax-0.2.0-linux-{ARCH}.AppImage"))
            );
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(
        Plan::new(&Install::Aur("strax".into()), &release, &source, "strax"),
        Plan::Aur {
            package: "strax".into()
        }
    );
    assert_eq!(
        Plan::new(&Install::Packaged, &release, &source, "strax"),
        Plan::Packaged {
            url: "https://github.com/rellit/strax/releases/tag/v0.2.0".into()
        }
    );
    assert_eq!(
        Plan::new(&Install::Other, &release, &source, "strax"),
        Plan::Page {
            url: "https://github.com/rellit/strax/releases/tag/v0.2.0".into()
        }
    );
}

#[test]
fn a_release_without_the_package_offers_its_page() {
    let mut release = release("0.2.0");
    release.files.retain(|file| !file.name.ends_with(".msi"));
    assert!(matches!(
        Plan::new(&Install::Installer, &release, &source(), "strax"),
        Plan::Page { .. }
    ));
}

#[test]
fn a_renamed_appimage_keeps_its_name() {
    let new = "strax-0.2.0-linux-x86_64.AppImage";
    assert_eq!(
        appimage_target(Path::new("/a/Strax.AppImage"), new, "strax", "x86_64"),
        PathBuf::from("/a/Strax.AppImage")
    );
    assert_eq!(
        appimage_target(
            Path::new("/a/strax-0.1.0-linux-x86_64.AppImage"),
            new,
            "strax",
            "x86_64"
        ),
        PathBuf::from("/a/strax-0.2.0-linux-x86_64.AppImage")
    );
}

#[test]
fn terminals_get_their_own_way_of_running_a_command() {
    let command = vec![
        "sh".to_string(),
        "-c".to_string(),
        "paru -S strax".to_string(),
    ];
    assert_eq!(
        terminal_command("gnome-terminal", &command),
        ["gnome-terminal", "--", "sh", "-c", "paru -S strax"]
    );
    assert_eq!(
        terminal_command("/usr/bin/kitty", &command),
        ["/usr/bin/kitty", "sh", "-c", "paru -S strax"]
    );
    assert_eq!(
        terminal_command("urxvt", &command),
        ["urxvt", "-e", "sh", "-c", "paru -S strax"],
        "unknown terminals get -e"
    );
}

#[test]
fn the_preferred_terminal_is_tried_first() {
    let candidates = terminal_candidates(Some("footclient".into()));
    assert_eq!(candidates[0], "footclient");
    assert!(candidates.contains(&"xterm".to_string()));
    assert_ne!(terminal_candidates(Some(" ".into()))[0], " ");
}

#[test]
fn sums_are_sha256_in_lowercase_hex() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = folder.path().join("abc");
    std::fs::write(&file, "abc").expect("written");
    assert_eq!(
        sha256(&file).expect("read"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

/// Serves `files` (path → body) over HTTP on 127.0.0.1; everything else
/// is 404. Returns the base address.
fn serve(files: Vec<(String, Vec<u8>)>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
    let address = listener.local_addr().expect("an address");
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut reader = BufReader::new(stream.try_clone().expect("a stream"));
            let mut request = String::new();
            let _ = reader.read_line(&mut request);
            // The rest of the request head.
            let mut line = String::new();
            while reader.read_line(&mut line).is_ok_and(|read| read > 2) {
                line.clear();
            }
            let path = request.split_whitespace().nth(1).unwrap_or_default();
            let found = files.iter().find(|(known, _)| known == path);
            let (status, body): (&str, &[u8]) = match found {
                Some((_, body)) => ("200 OK", body),
                None => ("404 Not Found", b"not found"),
            };
            let head = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(body);
        }
    });
    format!("http://{address}")
}

fn downloader() -> Option<Downloader> {
    match Downloader::find("strax-test".into()) {
        Ok(downloader) => Some(downloader),
        Err(error) => {
            eprintln!("skipped: {error}");
            None
        }
    }
}

#[test]
fn a_check_reads_the_sums_and_the_changes_through_curl_or_wget() {
    let Some(downloader) = downloader() else {
        return;
    };
    let base = serve(vec![
        (
            "/releases/latest/download/SHA256SUMS".into(),
            checksums("0.3.0").into_bytes(),
        ),
        (
            "/raw/v0.3.0/CHANGELOG.md".into(),
            CHANGELOG.as_bytes().to_vec(),
        ),
    ]);
    let source = Source::at(&base);
    match check(&downloader, &source, "strax", &version("0.1.0")).expect("a check") {
        Check::Available(release) => {
            assert_eq!(release.version, version("0.3.0"));
            assert_eq!(release.changes.sections.len(), 2);
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(
        check(&downloader, &source, "strax", &version("0.3.0")).expect("a check"),
        Check::UpToDate(version("0.3.0"))
    );
}

#[test]
fn a_missing_release_is_an_error_with_the_tools_message() {
    let Some(downloader) = downloader() else {
        return;
    };
    let source = Source::at(&serve(Vec::new()));
    match check(&downloader, &source, "strax", &version("0.1.0")) {
        Err(UpdateError::Download(message)) => assert!(!message.is_empty()),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_damaged_download_is_deleted_and_never_installed() {
    let Some(downloader) = downloader() else {
        return;
    };
    let base = serve(vec![("/package".into(), b"the package".to_vec())]);
    let folder = tempfile::tempdir().expect("a temporary folder");
    let destination = folder.path().join("package");
    let file = ReleaseFile {
        name: "package".into(),
        sha256: sum('0'),
    };
    let result = download_checked(&downloader, &format!("{base}/package"), &file, &destination);
    assert_eq!(result, Err(UpdateError::Checksum("package".into())));
    let left: Vec<_> = std::fs::read_dir(folder.path())
        .expect("the folder")
        .collect();
    assert!(left.is_empty(), "{left:?}");
}

#[test]
fn a_correct_download_arrives_complete() {
    let Some(downloader) = downloader() else {
        return;
    };
    let base = serve(vec![("/package".into(), b"abc".to_vec())]);
    let folder = tempfile::tempdir().expect("a temporary folder");
    let destination = folder.path().join("package");
    let file = ReleaseFile {
        name: "package".into(),
        sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into(),
    };
    download_checked(&downloader, &format!("{base}/package"), &file, &destination)
        .expect("a download");
    assert_eq!(std::fs::read(&destination).expect("the file"), b"abc");
}
