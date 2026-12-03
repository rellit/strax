//! Whether the system shows light or dark windows, on Linux.
//!
//! iced reports the appearance through winit on Windows and macOS. On
//! Linux winit does not know it (X11 and Wayland have no such property),
//! and iced's own detection (`linux-theme-detection`) waits up to 200 ms
//! for the desktop portal before the first frame. So Strax asks the portal
//! itself, after the first frame and only when `theme_light` or
//! `theme_dark` is set, through `gdbus`, which every desktop with a portal
//! has: one call for the current value, and a monitor for changes. Without
//! `gdbus` or a portal the appearance stays unknown and `theme` applies.

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};

const PORTAL: [&str; 6] = [
    "--session",
    "--dest",
    "org.freedesktop.portal.Desktop",
    "--object-path",
    "/org/freedesktop/portal/desktop",
    "--method",
];

/// The portal's `color-scheme` from the output of a `ReadOne` call, e.g.
/// `(<uint32 1>,)`: `Some(true)` for dark, `Some(false)` for light, `None`
/// for no preference or anything unexpected.
pub fn parse_reply(reply: &str) -> Option<bool> {
    scheme(reply.trim().strip_prefix('(')?)
}

/// The new `color-scheme` from a line of `gdbus monitor`, if the line is
/// the portal's signal for it.
pub fn parse_signal(line: &str) -> Option<Option<bool>> {
    let rest = line.split_once("SettingChanged (")?.1;
    let rest = rest.strip_prefix("'org.freedesktop.appearance', 'color-scheme', ")?;
    Some(scheme(rest))
}

/// `<uint32 1>` (possibly inside another `<…>`) → dark, `2` → light.
fn scheme(text: &str) -> Option<bool> {
    let start = text.find("uint32 ")? + "uint32 ".len();
    let digits: String = text[start..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    match digits.parse::<u32>().ok()? {
        1 => Some(true),
        2 => Some(false),
        _ => None,
    }
}

/// Asks the portal once. `None` when it cannot be asked or has no
/// preference.
pub fn read() -> Option<bool> {
    let output = Command::new("gdbus")
        .arg("call")
        .args(PORTAL)
        .args([
            "org.freedesktop.portal.Settings.ReadOne",
            "org.freedesktop.appearance",
            "color-scheme",
        ])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    parse_reply(&String::from_utf8_lossy(&output.stdout))
}

/// Watches the portal and calls `changed` with every new appearance until
/// it returns false or the monitor ends. Returns the monitor process, to be
/// killed on quit, or `None` when it cannot be started.
pub fn watch(mut changed: impl FnMut(Option<bool>) -> bool + Send + 'static) -> Option<Child> {
    let mut child = Command::new("gdbus")
        .arg("monitor")
        .args(&PORTAL[..5])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let stdout = child.stdout.take()?;
    let spawned = std::thread::Builder::new()
        .name("appearance".into())
        .spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else {
                    return;
                };
                if let Some(dark) = parse_signal(&line)
                    && !changed(dark)
                {
                    return;
                }
            }
        });
    if spawned.is_err() {
        let _ = child.kill();
        return None;
    }
    Some(child)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reply_of_one_means_dark_and_two_light() {
        assert_eq!(parse_reply("(<uint32 1>,)\n"), Some(true));
        assert_eq!(parse_reply("(<uint32 2>,)"), Some(false));
        assert_eq!(parse_reply("(<uint32 0>,)"), None);
    }

    #[test]
    fn the_older_nested_reply_is_understood() {
        assert_eq!(parse_reply("(<<uint32 1>>,)"), Some(true));
    }

    #[test]
    fn unexpected_replies_mean_unknown() {
        assert_eq!(parse_reply(""), None);
        assert_eq!(parse_reply("Error: no such interface"), None);
    }

    #[test]
    fn the_monitor_signal_for_the_colour_scheme_is_read() {
        let line = "/org/freedesktop/portal/desktop: org.freedesktop.portal.Settings.\
                    SettingChanged ('org.freedesktop.appearance', 'color-scheme', <uint32 2>)";
        assert_eq!(parse_signal(line), Some(Some(false)));
    }

    #[test]
    fn other_settings_in_the_monitor_are_ignored() {
        let line = "/org/freedesktop/portal/desktop: org.freedesktop.portal.Settings.\
                    SettingChanged ('org.gnome.desktop.interface', 'gtk-theme', <'Adwaita'>)";
        assert_eq!(parse_signal(line), None);
    }
}
