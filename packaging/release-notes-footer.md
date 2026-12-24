
### Downloads

| System | File | How |
| --- | --- | --- |
| Linux | `…-linux-<arch>.AppImage` | Runs without installation: make it executable and start it. |
| | `…-linux-<arch>.tar.xz` | Portable: start `bin/strax` in place, or copy `bin` and `share` into `~/.local` or `/usr/local`. |
| Debian 12, Ubuntu 22.04 or newer | `strax_…_amd64.deb`, `strax_…_arm64.deb` | `sudo apt install ./strax_*.deb` |
| Fedora, openSUSE | `strax-….x86_64.rpm`, `strax-….aarch64.rpm` | `sudo dnf install ./strax-*.rpm` or `sudo zypper install --allow-unsigned-rpm ./strax-*.rpm` |
| Arch Linux | AUR | `strax` (built from source) or `strax-bin`. |
| Windows 10 and 11 | `…-windows-x86_64.msi` | Installs Strax for all users, with a Start menu entry, *Open with* for text files and `strax` on the `PATH`. |
| | `…-windows-x86_64.zip` | Portable: unpack anywhere and start `strax.exe`. |
| macOS 11 or newer | `…-macos-universal.dmg` | For Apple silicon and Intel: drag Strax to Applications. *Open With* offers it for text files. |

**Windows:** The packages aren't signed. Windows therefore warns when you
start them, or blocks them if Smart App Control is on.
[What this means and what you can do](https://strax-edit.dev/install/#windows-warning)

**macOS:** The app isn't signed with a Developer ID. Open Strax once, then
allow it in *System Settings › Privacy & Security › Open Anyway*.
[Step by step](https://strax-edit.dev/install/#macos)

`SHA256SUMS` holds the checksums: `sha256sum --check --ignore-missing SHA256SUMS`.
