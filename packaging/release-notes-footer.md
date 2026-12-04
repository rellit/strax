
### Downloads

| System | File | How |
| --- | --- | --- |
| Windows 10 and 11 | `…-windows-x86_64.msi` | Installs Strax for all users, with a Start menu entry, *Open with* for text files and `strax` on the `PATH`. |
| | `…-windows-x86_64.zip` | Portable: unpack anywhere and start `strax.exe`. |
| macOS 11 or newer | `…-macos-universal.dmg` | For Apple silicon and Intel: drag Strax to Applications. *Open With* offers it for text files. |
| Linux | `…-linux-<arch>.AppImage` | Runs without installation: make it executable and start it. |
| | `…-linux-<arch>.tar.xz` | Portable: start `bin/strax` in place, or copy `bin` and `share` into `~/.local` or `/usr/local`. |
| Arch Linux | AUR | `strax` (built from source) or `strax-bin`. |

The installers are not signed yet. Windows SmartScreen may warn on the first
start (*More info › Run anyway*). On macOS, open Strax once, then allow it in
*System Settings › Privacy & Security › Open Anyway*.

`SHA256SUMS` holds the checksums: `sha256sum --check --ignore-missing SHA256SUMS`.
