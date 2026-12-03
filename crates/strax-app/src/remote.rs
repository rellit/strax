//! Whether Strax runs in a remote session or a virtual machine, where every
//! animated frame costs CPU or goes over the network (docs/KONZEPT-LANG.md,
//! "Remote und virtuelle Maschinen"). Remote mode then draws sparingly: no
//! blinking caret, no shadows, no animations.
//!
//! Only cheap checks run, before the first frame: environment variables and,
//! on Linux, two small sysfs files. No system API, no `unsafe`. What these
//! checks cannot see (VNC to a local display, VMs on Windows and macOS, an
//! emulated GPU) needs `remote_mode = "on"`.

use strax_core::RemoteMode;

/// Whether to draw in remote mode for the `remote_mode` setting, given
/// what [`detect`] found.
pub fn remote(mode: RemoteMode, detected: bool) -> bool {
    match mode {
        RemoteMode::Auto => detected,
        RemoteMode::On => true,
        RemoteMode::Off => false,
    }
}

/// Why this session counts as remote, or `None`.
pub fn detect() -> Option<&'static str> {
    detect_with(
        |name| std::env::var(name).ok(),
        |path| std::fs::read_to_string(path).ok(),
    )
}

/// [`detect`] with the environment and the file system given, for tests.
pub fn detect_with(
    env: impl Fn(&str) -> Option<String>,
    read: impl Fn(&str) -> Option<String>,
) -> Option<&'static str> {
    let set = |name: &str| env(name).is_some_and(|value| !value.is_empty());
    if set("SSH_CONNECTION") || set("SSH_CLIENT") || set("SSH_TTY") {
        return Some("started over SSH");
    }
    // Windows names the session of a Remote Desktop login "RDP-Tcp#…".
    if env("SESSIONNAME").is_some_and(|name| name.to_ascii_uppercase().starts_with("RDP-")) {
        return Some("Remote Desktop session");
    }
    if set("XRDP_SESSION") || set("XRDP_SOCKET_PATH") {
        return Some("xrdp session");
    }
    if set("X2GO_SESSION") || set("NXSESSIONID") {
        return Some("X2Go or NoMachine session");
    }
    // WSLg shows Linux windows on Windows over RDP.
    if set("WSL_DISTRO_NAME") {
        return Some("WSL (WSLg draws over RDP)");
    }
    // A display with a host name ("localhost:10.0" from ssh -X) is remote;
    // local ones start with ':' or name a socket path.
    if env("DISPLAY").is_some_and(|display| remote_display(&display)) {
        return Some("remote X display");
    }
    if cfg!(target_os = "linux") {
        return virtual_machine(read);
    }
    None
}

fn remote_display(display: &str) -> bool {
    let host = display.rsplit_once(':').map_or("", |(host, _)| host);
    !(host.is_empty() || host.starts_with('/') || host == "unix")
}

/// Hypervisors by the vendor and product names they give the machine.
const VIRTUAL_MACHINES: [&str; 8] = [
    "virtualbox",
    "vmware",
    "qemu",
    "kvm",
    "xen",
    "parallels",
    "bochs",
    "virtual machine", // Hyper-V: "Microsoft Corporation" / "Virtual Machine"
];

fn virtual_machine(read: impl Fn(&str) -> Option<String>) -> Option<&'static str> {
    if read("/sys/hypervisor/type").is_some_and(|kind| !kind.trim().is_empty()) {
        return Some("virtual machine (hypervisor)");
    }
    let names = [
        "/sys/class/dmi/id/sys_vendor",
        "/sys/class/dmi/id/product_name",
    ];
    let virtual_name = names.iter().filter_map(|path| read(path)).any(|name| {
        let name = name.to_ascii_lowercase();
        VIRTUAL_MACHINES.iter().any(|known| name.contains(known))
    });
    virtual_name.then_some("virtual machine")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_env(pairs: &[(&str, &str)]) -> Option<&'static str> {
        let pairs: Vec<(String, String)> = pairs
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect();
        detect_with(
            move |name| {
                pairs
                    .iter()
                    .find(|(known, _)| known == name)
                    .map(|(_, value)| value.clone())
            },
            |_| None,
        )
    }

    #[test]
    fn a_local_desktop_is_not_remote() {
        assert_eq!(
            with_env(&[("DISPLAY", ":0"), ("SSH_AUTH_SOCK", "/run/agent")]),
            None
        );
    }

    #[test]
    fn ssh_sessions_are_remote() {
        assert!(with_env(&[("SSH_CONNECTION", "10.0.0.2 5000 10.0.0.1 22")]).is_some());
    }

    #[test]
    fn rdp_sessions_on_windows_are_remote() {
        assert!(with_env(&[("SESSIONNAME", "RDP-Tcp#3")]).is_some());
        assert_eq!(with_env(&[("SESSIONNAME", "Console")]), None);
    }

    #[test]
    fn forwarded_x_displays_are_remote() {
        assert!(with_env(&[("DISPLAY", "localhost:10.0")]).is_some());
        assert_eq!(with_env(&[("DISPLAY", "unix:0")]), None);
        assert_eq!(
            with_env(&[("DISPLAY", "/private/tmp/com.apple.launchd.x/org.xquartz:0")]),
            None
        );
    }

    #[test]
    fn xrdp_sessions_are_remote() {
        assert!(with_env(&[("XRDP_SESSION", "1")]).is_some());
    }

    #[test]
    fn a_virtual_machine_is_found_by_its_dmi_names() {
        let found = virtual_machine(|path| {
            (path == "/sys/class/dmi/id/sys_vendor").then(|| "innotek GmbH\n".to_string())
        });
        assert_eq!(found, None);
        let found = virtual_machine(|path| {
            (path == "/sys/class/dmi/id/product_name").then(|| "VirtualBox\n".to_string())
        });
        assert!(found.is_some());
    }

    #[test]
    fn real_hardware_is_not_a_virtual_machine() {
        let found = virtual_machine(|path| match path {
            "/sys/class/dmi/id/sys_vendor" => Some("System manufacturer\n".into()),
            "/sys/class/dmi/id/product_name" => Some("System Product Name\n".into()),
            _ => None,
        });
        assert_eq!(found, None);
    }

    #[test]
    fn the_setting_overrides_the_detection() {
        assert!(remote(RemoteMode::On, false));
        assert!(!remote(RemoteMode::Off, true));
        assert!(remote(RemoteMode::Auto, true));
    }
}
