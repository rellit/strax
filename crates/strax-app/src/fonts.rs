//! Fonts: the bundled editor font, one interface font found at a fixed path,
//! and the system fonts, which are read only after the first frame.
//!
//! Before the first frame Strax never scans the system fonts (spike report:
//! 21 ms warm, 381 ms cold). iced_graphics is patched for this
//! (`patches/iced_graphics/STRAX-PATCH.md`).

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use iced::advanced::graphics::text::cosmic_text::fontdb;
use iced::advanced::graphics::text::{Version, font_system};
use iced::futures::channel::oneshot;

/// Version of iced's font system, see [`version`].
pub type FontVersion = Version;

/// Family name of the bundled editor font.
pub const EDITOR_FAMILY: &str = "JetBrains Mono";

/// JetBrains Mono 2.304 (OFL-1.1, `crates/strax-app/fonts/OFL.txt`).
const EDITOR_FONTS: [&[u8]; 4] = [
    include_bytes!("../fonts/JetBrainsMono-Regular.ttf"),
    include_bytes!("../fonts/JetBrainsMono-Italic.ttf"),
    include_bytes!("../fonts/JetBrainsMono-Bold.ttf"),
    include_bytes!("../fonts/JetBrainsMono-BoldItalic.ttf"),
];

/// The editor font for printing (GOAL.md, M31): always the bundled one,
/// whose four styles can be embedded in a PDF.
pub fn print_fonts() -> strax_app::print::PrintFonts<'static> {
    let [regular, italic, bold, bold_italic] = EDITOR_FONTS;
    strax_app::print::PrintFonts {
        regular,
        bold,
        italic,
        bold_italic,
    }
}

/// Interface font files per platform, best first. The first group whose
/// first file exists is loaded; the other files of a group are its weights.
fn interface_font_candidates() -> Vec<Vec<PathBuf>> {
    let group = |paths: &[&str]| paths.iter().map(PathBuf::from).collect::<Vec<_>>();
    if cfg!(windows) {
        let fonts = std::env::var_os("WINDIR")
            .map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from)
            .join("Fonts");
        vec![
            vec![fonts.join("SegUIVar.ttf")],
            vec![
                fonts.join("segoeui.ttf"),
                fonts.join("seguisb.ttf"),
                fonts.join("segoeuib.ttf"),
            ],
        ]
    } else if cfg!(target_os = "macos") {
        vec![
            group(&["/System/Library/Fonts/SFNS.ttf"]),
            group(&["/System/Library/Fonts/Helvetica.ttc"]),
        ]
    } else {
        vec![
            group(&["/usr/share/fonts/Adwaita/AdwaitaSans-Regular.ttf"]),
            group(&["/usr/share/fonts/adwaita-sans-fonts/AdwaitaSans-Regular.ttf"]),
            group(&["/usr/share/fonts/truetype/adwaita/AdwaitaSans-Regular.ttf"]),
            group(&["/usr/share/fonts/cantarell/Cantarell-VF.otf"]),
            group(&["/usr/share/fonts/abattis-cantarell-vf-fonts/Cantarell-VF.otf"]),
            group(&["/usr/share/fonts/truetype/cantarell/Cantarell-VF.otf"]),
            group(&["/usr/share/fonts/truetype/ubuntu/Ubuntu[wdth,wght].ttf"]),
            group(&["/usr/share/fonts/google-noto-vf/NotoSans[wght].ttf"]),
            group(&[
                "/usr/share/fonts/noto/NotoSans-Regular.ttf",
                "/usr/share/fonts/noto/NotoSans-Medium.ttf",
                "/usr/share/fonts/noto/NotoSans-SemiBold.ttf",
                "/usr/share/fonts/noto/NotoSans-Bold.ttf",
            ]),
            group(&[
                "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
                "/usr/share/fonts/truetype/noto/NotoSans-Medium.ttf",
                "/usr/share/fonts/truetype/noto/NotoSans-SemiBold.ttf",
                "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
            ]),
            group(&[
                "/usr/share/fonts/TTF/DejaVuSans.ttf",
                "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
            ]),
            group(&[
                "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
            ]),
        ]
    }
}

/// What [`load_startup_fonts`] found.
#[derive(Debug, Clone)]
pub struct StartupFonts {
    /// Family name of the interface font; `None` means the editor font is
    /// used for the interface as well.
    pub interface_family: Option<&'static str>,
    /// When loading finished and how long it took.
    pub finished: Instant,
    pub duration: Duration,
}

impl StartupFonts {
    /// No fonts loaded, e.g. because the loading thread failed.
    pub fn none() -> Self {
        Self {
            interface_family: None,
            finished: Instant::now(),
            duration: Duration::ZERO,
        }
    }
}

/// Loads the bundled editor font and the interface font into iced's font
/// system. Reads at most a few files, never a directory.
pub fn load_startup_fonts() -> StartupFonts {
    let start = Instant::now();
    let mut database = fontdb::Database::new();
    for bytes in EDITOR_FONTS {
        let _ = database.load_font_source(fontdb::Source::Binary(Arc::new(bytes)));
    }
    let interface_family = load_interface_font(&mut database);
    let faces: Vec<fontdb::FaceInfo> = database.faces().cloned().collect();
    if let Ok(mut fonts) = font_system().write() {
        fonts.add_faces(faces);
    }
    StartupFonts {
        interface_family,
        finished: Instant::now(),
        duration: start.elapsed(),
    }
}

fn load_interface_font(database: &mut fontdb::Database) -> Option<&'static str> {
    let group = interface_font_candidates()
        .into_iter()
        .find(|group| group.first().is_some_and(|path| path.is_file()))?;
    let mut family = None;
    for path in group {
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        let ids = database.load_font_source(fontdb::Source::Binary(Arc::new(bytes)));
        if family.is_none() {
            family = ids
                .first()
                .and_then(|&id| database.face(id))
                .and_then(|face| face.families.first())
                .map(|(name, _)| name.clone());
        }
    }
    // The family name lives as long as the program; iced's `Font` needs a
    // `&'static str`, and this happens once.
    family.map(|name| &*Box::leak(name.into_boxed_str()))
}

/// Reads all system fonts into a separate database and then adds them to
/// iced's font system, so text with characters missing from the bundled
/// fonts can use fallbacks. Call after the first frame, off the UI thread.
/// Returns how long it took.
pub fn load_system_fonts() -> Duration {
    let start = Instant::now();
    let mut database = fontdb::Database::new();
    database.load_system_fonts();
    let faces: Vec<fontdb::FaceInfo> = database.faces().cloned().collect();
    if let Ok(mut fonts) = font_system().write() {
        fonts.add_faces(faces);
    }
    start.elapsed()
}

/// Runs [`load_system_fonts`] on its own thread; the receiver gets how long
/// it took.
pub fn load_system_fonts_in_background() -> oneshot::Receiver<Duration> {
    let (sender, receiver) = oneshot::channel();
    let spawned = std::thread::Builder::new()
        .name("system-fonts".into())
        .spawn(move || {
            let _ = sender.send(load_system_fonts());
        });
    if let Err(error) = spawned {
        // Without fallback fonts Strax still works; missing glyphs stay boxes.
        log::warn!("cannot read the system fonts: {error}");
    }
    receiver
}

/// The current version of iced's font system; it grows whenever fonts are
/// added, and shaped text must then be shaped again.
pub fn version() -> Option<Version> {
    font_system().read().ok().map(|fonts| fonts.version())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Family names in the font system, and whether any face was read from
    /// a file on disk (system fonts are; bundled and interface fonts are
    /// loaded from memory). One name per face, the first, as
    /// `load_interface_font` takes it: macOS's SF carries its family name
    /// in many languages.
    fn loaded() -> (Vec<String>, bool) {
        let mut fonts = font_system().write().expect("font system");
        let database = fonts.raw().db();
        let mut names: Vec<String> = database
            .faces()
            .filter_map(|face| face.families.first().map(|(name, _)| name.clone()))
            .collect();
        names.sort();
        names.dedup();
        let from_disk = database
            .faces()
            .any(|face| !matches!(face.source, fontdb::Source::Binary(_)));
        (names, from_disk)
    }

    // One test, because the font system is global to the process.
    #[test]
    fn system_fonts_are_read_only_when_asked_for() {
        let (_, from_disk) = loaded();
        assert!(!from_disk, "the patched font system reads no system fonts");

        let startup = load_startup_fonts();
        let (names, from_disk) = loaded();
        assert!(names.iter().any(|name| name == EDITOR_FAMILY), "{names:?}");
        assert!(!from_disk, "startup fonts are read into memory: {names:?}");
        let expected = 2 + usize::from(startup.interface_family.is_some());
        assert!(
            names.len() <= expected,
            "only icons, the editor font and the interface font: {names:?}"
        );

        let version = version();
        load_system_fonts();
        assert_ne!(version, self::version(), "adding fonts changes the version");
    }

    #[test]
    fn release_licenses_carry_the_font_license() {
        let license = include_str!("../fonts/OFL.txt")
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        let template = include_str!("../../../about.hbs");
        assert!(
            template.contains(&license),
            "about.hbs must contain crates/strax-app/fonts/OFL.txt verbatim"
        );
    }
}
