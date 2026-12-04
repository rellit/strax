//! The program icon on the windows (docs/DESIGN.md, "Logo"). The icon
//! files come from `assets/logo/generate.py`; nothing is decoded at run
//! time.
//!
//! - Linux: the 64-pixel icon as raw RGBA bytes compiled in, handed over
//!   with the window settings; X11 shows it through `_NET_WM_ICON`.
//!   Wayland has no window icons: the compositor takes the icon from the
//!   desktop file that the app id names (`assets/linux/strax.desktop`),
//!   so the icon shows once that file and `assets/icon/hicolor` are
//!   installed.
//! - Windows: build.rs links `assets/icon/strax.ico` into strax.exe.
//!   Once a window is open it gets that icon as its large and small icon,
//!   in the sizes the system asks for. Through iced, winit sets only the
//!   small one, but the taskbar and Alt+Tab ask for the large one.
//! - macOS: the Dock shows the icon of the app bundle
//!   (`assets/icon/strax.icns`); there is no bundle yet.

use iced::{Task, window};

/// The settings with the app id and the icon: the app id names the
/// desktop file and, under X11, the window class.
#[cfg(target_os = "linux")]
pub(super) fn window_settings(mut settings: window::Settings) -> window::Settings {
    // The desktop file and the icon are named like the binary.
    settings.platform_specific.application_id = crate::BIN_NAME.to_owned();
    settings.icon = linux::icon();
    settings
}

/// The settings unchanged: the icon comes from strax.exe or the bundle.
#[cfg(not(target_os = "linux"))]
pub(super) fn window_settings(settings: window::Settings) -> window::Settings {
    settings
}

/// What the window `id` needs once it is open: its icon.
#[cfg(target_os = "windows")]
pub(super) fn once_open<T: Send + 'static>(id: window::Id) -> Task<T> {
    windows::set_icon(id)
}

/// Nothing: the window got its icon with the settings, or has none.
#[cfg(not(target_os = "windows"))]
pub(super) fn once_open<T: Send + 'static>(_id: window::Id) -> Task<T> {
    Task::none()
}

#[cfg(target_os = "linux")]
mod linux {
    use iced::window;

    /// Width and height of the compiled-in icon in pixels.
    pub(super) const SIZE: u32 = 64;
    /// Straight (not premultiplied) RGBA, row by row from the top.
    pub(super) static PIXELS: &[u8] = include_bytes!("../../../../assets/icon/strax-64.rgba");

    /// The icon, or none if the pixels do not fit the size (a test checks
    /// that they do; without an icon the window still opens).
    pub(super) fn icon() -> Option<window::Icon> {
        window::icon::from_rgba(PIXELS.to_vec(), SIZE, SIZE).ok()
    }
}

#[cfg(target_os = "windows")]
mod windows {
    use iced::window::raw_window_handle::RawWindowHandle;
    use iced::{Task, window};
    use windows_sys::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_SHARED, LoadImageW, SM_CXICON,
        SM_CXSMICON, SendMessageW, WM_SETICON,
    };

    /// The resource ID of the icon group; build.rs writes it under this ID.
    const ICON_ID: usize = 1;

    pub(super) fn set_icon<T: Send + 'static>(id: window::Id) -> Task<T> {
        window::run(id, |window| {
            if let Ok(handle) = window.window_handle()
                && let RawWindowHandle::Win32(handle) = handle.as_raw()
            {
                set_icons(handle.hwnd.get() as HWND);
            }
        })
        .discard()
    }

    fn set_icons(window: HWND) {
        for (kind, metric) in [(ICON_BIG, SM_CXICON), (ICON_SMALL, SM_CXSMICON)] {
            // SAFETY: plain Win32 calls without pointers into Rust memory.
            // GetModuleHandleW(null) is the handle of strax.exe and stays
            // valid while the process runs. The name is the resource ID in
            // a pointer, as MAKEINTRESOURCE does it. LoadImageW returns
            // null if the resource is missing, and nothing is sent then;
            // with LR_SHARED the system owns the icon, so it is never
            // destroyed while the window uses it. `window` is a live
            // window of this process: window::run calls back only for
            // open windows, on the thread that owns them.
            unsafe {
                let size = GetSystemMetrics(metric);
                let icon = LoadImageW(
                    GetModuleHandleW(std::ptr::null()),
                    std::ptr::without_provenance(ICON_ID),
                    IMAGE_ICON,
                    size,
                    size,
                    LR_SHARED,
                );
                if !icon.is_null() {
                    SendMessageW(window, WM_SETICON, kind as WPARAM, icon as LPARAM);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use crate::BIN_NAME;

    #[cfg(target_os = "linux")]
    #[test]
    fn the_compiled_in_icon_has_the_pixels_of_its_size() {
        use super::linux::{PIXELS, SIZE};
        assert_eq!(PIXELS.len(), (SIZE * SIZE * 4) as usize);
        assert!(super::linux::icon().is_some());
    }

    #[test]
    fn the_desktop_file_names_the_binary_and_its_icon() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let desktop =
            std::fs::read_to_string(root.join(format!("assets/linux/{BIN_NAME}.desktop")))
                .expect("the desktop file is in the repository");
        for line in [
            format!("Exec={BIN_NAME} %F"),
            format!("Icon={BIN_NAME}"),
            format!("StartupWMClass={BIN_NAME}"),
        ] {
            assert!(
                desktop.lines().any(|found| found == line),
                "missing: {line}"
            );
        }
        let icon = root.join(format!("assets/icon/hicolor/48x48/apps/{BIN_NAME}.png"));
        assert!(icon.is_file(), "missing: {}", icon.display());
    }
}
