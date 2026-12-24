<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/strax-logo-dark.svg">
    <img alt="Strax" src="assets/logo/strax-logo.svg" width="160">
  </picture>
</h1>

**The image viewer among text editors.** Double-click a file, and you can type
in under 150 ms.

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

> **Early stage.** Strax is at 0.5 and has only been used and measured on
> Linux so far; Windows and macOS are built and tested by CI, but nobody
> has tried them yet. [Install](#install) says how to get it. Expect rough
> edges, and please do not trust it with files you cannot restore.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/strax-dark.png">
  <img alt="Strax with a Rust file, the file tree and the ribbon" src="docs/images/strax-light.png">
</picture>

Strax is a lean text editor for Windows, macOS and Linux. It opens single
files and small folders, looks calm and modern, and gets out of the way:
the window shows the text of the file you double-clicked before you notice
it starting. Everything is measured against that promise. Strax has a
ribbon instead of a menu bar, tabs at the top or on either side, syntax
colours for 20 languages, multiple cursors like VS Code, a side-by-side
comparison of two files, Git marks and files on SSH servers. It is written in Rust with
[iced](https://github.com/iced-rs/iced) and draws either on the GPU or, where
that is slow to start or not available, in software.

## The name

Strax comes from the German *schnurstracks*: straight away, without
detours, at once. That is the whole philosophy of the editor. A
double-click on a file leads straight to its text, ready for typing, with
nothing in between: no splash screen, no project to load, no plugins
starting up first. Every change is weighed against that path, and whatever
would make it slower or the window busier stays out of Strax.

## Measured, not estimated

Measured on Linux (AMD Ryzen 7 5800X, Arch Linux, release build of commit
5036dc6) on a virtual X display (Xvfb) with the software renderer, the
default on Linux. Start times are medians of 20 starts, keystrokes medians
of 3 × 200, memory of 3 runs; raw data and method in the linked files.

| What | Goal | Measured | Data |
| --- | --- | --- | --- |
| Start until the 100 KB file is editable, cold | < 150 ms | **39.5 ms** | [cold](docs/measurements/results-linux-software-v01-kalt.md) |
| Start until the 100 KB file is editable, warm | < 150 ms | **28.1 ms** | [warm](docs/measurements/results-linux-software-v01.md) |
| Start with a session of 50 tabs, cold | < 150 ms | **41.2 ms** | [cold](docs/measurements/results-linux-software-tabs50-v01-kalt.md) |
| Open a file in the running instance | < 50 ms | **16.0 ms** | [second start](docs/measurements/results-linux-single-instance-software-v01.md) |
| Keystroke until the character is drawn, one cursor | < 16 ms | **6.5 ms** | [frame times](docs/measurements/results-linux-v01.md#tastendruck-bis-bild) |
| Keystroke at 10 000 cursors (build of milestone M11) | < 16 ms | **12.5–13.0 ms** | [frame times](docs/measurements/results-linux-m11.md) |
| Memory when idle, a 100 KB Rust file open | < 60 MB | **37.4 MiB** | [memory](docs/measurements/results-linux-v01.md#arbeitsspeicher-im-leerlauf) |
| 100 MB log until the first view (10 runs) | < 1 s | **223 ms** | [100 MB](docs/measurements/results-linux-software-log-100mb-v01.md) |
| Program size, Linux x86_64 | < 30 MB | **22.7 MB** | [overview](docs/measurements/results-linux-v01.md) |

"Cold" means the program, the file, the fonts and the system libraries were
dropped from the page cache before each start. A text in many scripts
needs 111 MiB when idle, almost all of it system font files that the font
fallback reads through the page cache; its own memory stays at 13 MiB. The
keystroke time runs from applying the key until the frame is presented,
not counting the system's input and display delays. About 8 MB of the program
size is the WebAssembly runtime that loads the grammars; see
[`docs/measurements/results-linux-syntax.md`](docs/measurements/results-linux-syntax.md).
Measurements on Windows and macOS, on a real screen and with a real GPU are
still to come. The overview with every number and its method is
[`docs/measurements/results-linux-v01.md`](docs/measurements/results-linux-v01.md).

## Features

Available in 0.1:

- Opens files at once and only loads the active tab of a session.
- Encodings: detection (BOM, UTF-16, UTF-8, legacy encodings via
  chardetng), shown in the status bar with "guessed" where it is a guess;
  separate *Reopen with* and *Save with*; nothing is replaced silently.
- Line endings LF, CRLF and CR, mixed ones shown and converted in one undo
  step; indentation detected and converted.
- Multiple cursors and selections like VS Code: Alt+click, Ctrl+D,
  Ctrl+Shift+L, column selection, copy and paste across cursors.
- Automatic closing of brackets, quotes and tags, with linked renaming of
  HTML and XML tags.
- Syntax colours for 20 languages with tree-sitter, parsed in the
  background. The grammars are WebAssembly files loaded at run time, so
  you can add your own.
- Search and replace with regular expressions, find in files (in the
  open folder or any folder you pick), go to line.
- Line tools, comments, text tools (remove duplicates, trailing spaces,
  empty lines), Base64, URL encoding, JSON formatting, macros.
- Side-by-side comparison of two files, the saved version or the
  clipboard, live while you edit, with taking blocks over.
- Folder with a file tree, quick open (Ctrl+P).
- Invisible characters, font zoom, three own themes (light, dark, high
  contrast), 14 popular free ones (Catppuccin, Dracula, Nord, Gruvbox,
  Solarized, One Dark, Tokyo Night, Rosé Pine) and your own theme files.
  The logo in the header takes the theme's colours.
- A settings dialog for everyday settings; `settings.toml` stays the source
  and changes take effect at once.
- Its own title bar: the header with the ribbon tabs is the title bar.
- Several windows, one running instance, crash recovery for unsaved text.
- Remote mode without animations and shadows for remote desktop and VMs.

New in 0.2:

- Git: marks beside the line numbers for lines added, changed and removed
  since the last commit, updated as you type; letters for changed files
  in the file tree; *Compare with last commit* in the comparison view.
  Strax runs the `git` of your system in the background and never writes
  to the repository.
- Files on SSH servers: `strax ssh://server/etc/nginx/nginx.conf`, the same
  name in quick open, or *Open from server …* in the menu. Strax fetches
  the file with your system's `sftp`, so `~/.ssh/config`, keys, agent and
  jump hosts work as in a terminal, and sends it back on every save. A
  saved copy that has not reached the server is kept and never
  overwritten.
- Looks for a new release once a day and shows what changed; the update
  starts the way Strax was installed (MSI installer, disk image, AppImage,
  AUR helper, or the release page). It sends nothing but the request and
  can be switched off (`check_for_updates = false`). Apart from this check
  and the servers you open files from, Strax does not use the network.
- A terminal for each tab (Ctrl+J), below the text, starting in the folder
  of the tab's file. It runs your shell in a pseudo console and starts
  only when you open it, so start-up stays as fast.
- A hex editor (Tools › Bytes › Hex editor) instead of a tab's text: the
  file on disk, or the bytes saving would write. Change bytes as hex
  digits or as ASCII characters, overwrite or insert, select, copy and
  paste them, find hex digits or text, undo, and save them as they are.
  A file that looks binary opens with a button for it. It is the first
  extension: WebAssembly in a sandbox that reads only the one file and
  only the lines on screen, so a 100 MB file scrolls as fast as a small
  one; Strax itself keeps the edits. Extension API 1 is described in
  [`docs/EXTENSIONS.md`](docs/EXTENSIONS.md).

Planned (see the roadmap below): more kinds of extensions, files above
1 GB, input methods and screen readers.

## What Strax will never be

These are firm, and they keep Strax fast:

- an IDE: no debugger, no build systems, no project configuration;
- an AI editor: no agents, no chat, no AI completion;
- a host for language servers (LSP);
- a platform with an extension marketplace.

Every change is checked against one question: does it make start-up slower
or the interface busier? If it does, it does not belong in the core.

## Install

Packages are on the
[releases page](https://github.com/rellit/strax/releases/latest).

- **Linux:** on Debian, Ubuntu, Fedora and openSUSE from
  [our package repository](https://strax-edit.dev/install/#linux), so
  updates come with the system; on Arch Linux `strax` or `strax-bin` from
  the AUR; elsewhere the AppImage or the portable `.tar.xz`. All for
  x86_64 and aarch64.
- **Windows 10 and 11:** the MSI, or the portable ZIP.
- **macOS 11 or newer:** the disk image, for Apple silicon and Intel.
  macOS blocks the first start;
  [how to allow it](https://strax-edit.dev/install/#macos).

**Windows:** The packages aren't signed. Windows therefore warns when you
start them, or blocks them if Smart App Control is on.
[What this means and what you can do](https://strax-edit.dev/install/#windows-warning)

**winget: coming later.** The package has been submitted but not accepted
yet. Until then, use the MSI or the ZIP.

Every step, checking the download, updating and uninstalling:
[strax-edit.dev/install](https://strax-edit.dev/install/).

## Build from source

You need Rust 1.100 or newer (stable, edition 2024) and CMake, which a build
script of the WebAssembly runtime calls. For the syntax colours you also need
clang with the WebAssembly target and wasm-ld:

- Debian, Ubuntu: `sudo apt-get install cmake clang lld`
- Arch Linux: `sudo pacman -S cmake clang lld`
- macOS: `brew install cmake llvm lld`, then put both `bin` folders of
  `llvm` and `lld` on your `PATH`
- Windows: `winget install Kitware.CMake LLVM.LLVM`

For the hex view you need Rust's WebAssembly target:
`rustup target add wasm32-unknown-unknown`.

```sh
cargo build --release
cargo xtask build-grammars
cargo xtask build-extensions
```

The program is `target/release/strax` (`strax.exe` on Windows). It finds the
grammars in `target/grammars` and the extensions in `target/extensions`;
without them it works, just without colours and without the hex view.
CI runs exactly these commands on Windows, macOS and Linux.

Run it with a file, two files to compare, or nothing:

```sh
target/release/strax notes.txt
target/release/strax --diff old.rs new.rs
```

## Keyboard

Ctrl stands for Cmd on macOS.

| Keys | Action |
| --- | --- |
| Ctrl+N, Ctrl+O, Ctrl+S, Ctrl+Shift+S | new, open, save, save as |
| Ctrl+W, Ctrl+Shift+T | close tab, reopen the closed tab |
| Ctrl+Tab, Ctrl+PageDown / PageUp | last used tab, next / previous tab |
| Ctrl+Shift+O, Ctrl+B, Ctrl+P | open folder, file tree, quick open |
| Ctrl+J (also Ctrl+` outside macOS) | terminal of the tab: show, focus, hide |
| Ctrl+F, Ctrl+H, Ctrl+G, F3 | find, replace, go to line, next match |
| Ctrl+Shift+F | find in files |
| Ctrl+D, Ctrl+Shift+L, Alt+click | next occurrence, all occurrences, add cursor |
| Ctrl+/, Ctrl+Shift+K | toggle line comment, delete lines |
| Ctrl+Plus, Ctrl+Minus, Ctrl+0 | zoom in, out, reset |
| Ctrl+Shift+8 | show invisible characters |
| F7, Shift+F7, Alt+Right / Left | next / previous difference, take a block over |
| Ctrl+F1, Alt | collapse the ribbon, show KeyTips |
| Ctrl+, | settings dialog |

The ribbon shows every command with its shortcut in a tooltip; the full
table, per system, is in
[`docs/KONZEPT-LANG.md`](docs/KONZEPT-LANG.md).

## Roadmap

- **0.1** (4 December 2026): the features above, measured on Linux, with
  packages for Windows, macOS and Linux.
- **0.2** (9 December 2026): extension API in WebAssembly with the hex
  editor, Git (using the comparison view), files on SSH servers, a
  terminal for each tab and the update check.
- **1.0:** files above 1 GB, input methods, accessibility, winget,
  Homebrew and Flatpak.

The concept, the design and the plan are in [`docs/`](docs/), written in
German: [`docs/KONZEPT.md`](docs/KONZEPT.md) (short),
[`docs/KONZEPT-LANG.md`](docs/KONZEPT-LANG.md) (long),
[`docs/DESIGN.md`](docs/DESIGN.md) and [`GOAL.md`](GOAL.md) for the current
milestones.

## Contributing

Read [`CONTRIBUTING.md`](CONTRIBUTING.md) first: it explains the
non-goals, the checks every pull request runs and the commit format.
Security issues go the way [`SECURITY.md`](SECURITY.md) describes. Everyone
taking part follows the [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md).

## License

Strax is [MIT](LICENSE) licensed. Its dependencies are all under permissive
licences (MIT, Apache-2.0, BSD, ISC, Zlib and similar, checked by
`cargo deny` in CI); releases carry their texts in
`THIRD-PARTY-LICENSES.html`, generated with `cargo about generate about.hbs`.
The bundled font JetBrains Mono is under the SIL Open Font License 1.1
([`crates/strax-app/fonts/OFL.txt`](crates/strax-app/fonts/OFL.txt)).

## Acknowledgements

Strax stands on [iced](https://github.com/iced-rs/iced),
[cosmic-text](https://github.com/pop-os/cosmic-text),
[wgpu](https://github.com/gfx-rs/wgpu),
[tiny-skia](https://github.com/linebender/tiny-skia),
[ropey](https://github.com/cessen/ropey),
[encoding_rs](https://github.com/hsivonen/encoding_rs),
[chardetng](https://github.com/hsivonen/chardetng),
[tree-sitter](https://github.com/tree-sitter/tree-sitter),
[wasmtime](https://github.com/bytecodealliance/wasmtime),
[regex](https://github.com/rust-lang/regex),
[ignore](https://github.com/BurntSushi/ripgrep/tree/master/crates/ignore),
[notify](https://github.com/notify-rs/notify) and
[JetBrains Mono](https://github.com/JetBrains/JetBrainsMono). Thank you.
