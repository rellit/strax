# Changelog

All notable changes are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.2.0] - 2026-12-09

Phase 2 of the concept: Git, files on SSH servers and the hex editor as
the first extension, plus a terminal and the update check. Like 0.1, it
has been used and measured on Linux only; Windows and macOS are built and
tested by CI.

### Added

- Git: marks beside the line numbers show the lines added, changed and
  removed since the last commit and follow your typing. The file tree
  marks changed files with a letter (M, A, U, D, R) and folders with
  changes with a dot. View › Compare › Compare with last commit shows the
  committed version beside the tab. Strax uses the `git` installed on your
  computer and runs it only in the background, after the window appears;
  without it, nothing changes.
- Files on a server: open `ssh://server/path/to/file` (or `sftp://`, with
  `/~/` for the home folder) on the command line, in quick open or with
  Menu › Open from server …. Strax fetches the file with the `sftp` of
  OpenSSH, using your `~/.ssh/config`, keys and agent, and sends it back
  in the background on every save. If the server cannot be reached, the
  copy from the last time opens with a notice; a saved copy that has not
  reached the server is never overwritten, and closing its tab asks.
  Strax never asks for passwords; it says what to do instead.
- A terminal for each tab (View › Panels › Terminal, Ctrl+J) below the
  text, starting in the folder of the tab's file. It runs your shell in a
  pseudo console (ConPTY on Windows) with 256 and true colours, the
  second screen of vim, less and htop, 2000 rows of scrollback, mouse
  selection, copy and paste. Nothing of it starts before you open it.
- A hex editor (Tools › Bytes › Hex editor) shows the bytes of a tab
  instead of its text: the file on disk, or the bytes saving would write.
  Change them as hex digits or as ASCII characters, overwrite or insert,
  select, copy, cut and paste them, find hex digits or text, undo, and
  save them as they are. A file that looks binary opens with a button for
  it. The view is the first extension, WebAssembly in a sandbox that reads
  only the one file and only the lines on screen.

- Strax looks for a new release once a day, a moment after the window
  appears, and offers it with a button in the header. The dialog lists
  the changes of every version since the running one. Menu › Check for
  updates asks at once; `check_for_updates = false` (or the switch in
  the settings) turns the daily check off.
- Updates start the way Strax was installed: the MSI installer runs
  again, the disk image opens, an AppImage is replaced and restarted, an
  AUR package is rebuilt by the AUR helper in a terminal. Portable
  packages and source builds get the release page. Downloads are checked
  against `SHA256SUMS` before anything is replaced.

### Changed

- The file tree moved from View › Show to View › Panels, beside the
  terminal; View › Show is about characters (whitespace, line endings).
- Strax now connects to the network for the update check and for the
  servers you open files from, and for nothing else.

### Fixed

- The GPU renderer drew text thinner and paler than the software renderer;
  both now blend colours the same way.
- A window whose active file could not be opened at start-up never loaded
  its file tree, the system fonts or the update check.

## [0.1.0] - 2026-12-04

The first version. It has been measured on Linux only; Windows and macOS
are built and tested by CI, but nobody has used them yet. The state of each
goal, the measurements and the open points are in `docs/V01-REPORT.md`.

### Added

- Opening and saving with encoding detection (BOM, UTF-16, UTF-8, legacy
  encodings), line ending and indentation detection and conversion.
- Multiple cursors and VS Code-style copy and paste.
- Automatic closing of brackets, quotes and tags.
- Search and replace with text or regular expressions, find in files,
  line tools, text transforms (Base64, URL encoding, JSON) and macros.
- Comparison of two texts by lines, words and characters.
- Themes (light, dark, high contrast) and theme files with `extends`.
- Syntax highlighting for 20 languages with tree-sitter; the grammars are
  WebAssembly folders loaded at run time (`cargo xtask build-grammars`).
- Window with header, menu, ribbon (collapsible with Ctrl+F1, KeyTips
  with Alt), tabs at the top, left or right, and a status bar whose fields
  open their choices.
- Several windows, a single running instance that takes over files from
  further calls, and a session with crash recovery for unsaved tabs.
- Search bar with match count, replace and go to line; invisible
  characters; font zoom; bracket matching; column selection.
- Open folder with a file tree (Ctrl+B), quick open (Ctrl+P) and find in
  files (Ctrl+Shift+F).
- Comparison view: `strax --diff a b` or View › Compare, side by side with
  placeholders, word and character marks, an overview bar, F7 and
  Shift+F7, and taking blocks over with Alt+arrows.
- `settings.toml` with live reload and a separate session state.
- The logo: in the header it is the menu button and takes the colours of
  the theme; the README shows it in light and dark.
- A program icon made from the logo: in strax.exe and on its windows
  (Windows), on the window under X11 with the window class `strax`, and
  as files for Linux (icon theme, desktop file draft) and a future macOS
  app bundle (`assets/icon`, `assets/linux`).
- A settings dialog (Ctrl+, or Menu › Settings) for appearance, editor and
  start-up; every change is written to `settings.toml` at once. It works
  without a mouse: Tab and Shift+Tab move a visible focus ring, arrows
  change values and move between theme cards, Space and Enter toggle or
  choose, Ctrl+PageUp and Ctrl+PageDown switch sections.
- 14 popular free themes: Catppuccin Latte, Frappé, Macchiato and Mocha,
  Dracula, Nord, Gruvbox Dark and Light, Solarized Dark and Light, One
  Dark, Tokyo Night, Rosé Pine and Rosé Pine Dawn. Theme files can extend
  them.
- Find in files without an open folder: it searches the folder of the
  active file or the home folder, and a button picks another folder.
- An own title bar: the header moves and maximises the window, the edges
  resize it, and minimise, maximise and close sit in the top right corner.
  On macOS the system's buttons stay.
- Release packages, built by GitHub Actions for each version tag: an MSI
  installer and a portable ZIP for Windows, a disk image with a universal
  app for macOS, an AppImage and a portable tarball for Linux (x86_64 and
  aarch64), each with the grammars and the licences of all dependencies.
  The AUR packages `strax` and `strax-bin` are updated when a release is
  published.
- On macOS Strax takes files from the Finder: it is offered in *Open With*
  for text and source files, and opens files from a double-click and from
  a drop on its Dock icon, also when it is already running.

### Changed

- Light and dark take their accent from the blue of the logo instead of
  indigo.
- The logo replaces the File button as the menu button.
- The View tab of the ribbon is merged into Home. Theme and tab position
  moved to the settings dialog, and the light/dark button in the header is
  gone.
- The file tree runs from the ribbon to the status bar; the tab bar sits
  above the text only.
- The compare buttons say "Compare with …" next to their icons.
- On Windows, `strax.exe` starts without a console window. `--help`,
  `--version`, usage errors, `--verbose` and `--bench-startup` still write
  to the terminal it was started from, or into a pipe or file.
