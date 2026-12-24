# Changelog

All notable changes are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.6.0] - 2026-12-24

Packages for Debian, Ubuntu, Fedora and openSUSE. Nothing changes on
Windows and macOS.

### Added

- Packages for Debian, Ubuntu, Fedora and openSUSE (deb and rpm), for
  x86_64 and ARM64. In them, the update dialog points to the package
  manager.

## [0.5.0] - 2026-12-23

An About dialog, and Split view and New window where they are easier to
find.

### Added

- Menu › About Strax: version, commit and build date, links to the
  website, the source and the issue list, a button that copies these
  facts for a bug report, and the licenses of Strax and of every
  component in it, with a search.

### Changed

- Split view and New window are in the ribbon now (View › Window)
  instead of the menu. Their shortcuts stay Ctrl+2 and Ctrl+Shift+N.

## [0.4.0] - 2026-12-21

A fix for Windows: Strax no longer needs the Visual C++ runtime
installed. Nothing else changes for users.

### Fixed

- Windows: Strax starts without the Visual C++ runtime. 0.3.0 failed
  on systems without it with "VCRUNTIME140.dll was not found".

## [0.3.0] - 2026-12-11

What Notepad++ has and Strax lacked, except a plugin manager and a Run
menu (the terminal of each tab covers that), and the interface in German.
Like 0.2, it has been used and measured on Linux only; Windows and macOS
are built and tested by CI.

### Added

- Home starts with a large New button (Ctrl+N); the plus at the end of
  the tab bar was easy to miss.
- Read-only tabs: Menu › Read-only or the field in the status bar. Files
  you may not write open read-only. Cursors and selections still move;
  typing shows a notice.
- Home › Insert puts the date and time (ISO 8601 and other formats, in
  local time) or a number sequence at every cursor (start, step, repeat,
  base, padding) into the text. Tools › Convert › Checksum copies the
  MD5, SHA-1, SHA-256 or SHA-512 of the selection or of the file to the
  clipboard.
- Strax notices when an open file changes on disk. A tab without unsaved
  changes reloads quietly and keeps its cursor and place; one with
  changes asks. A deleted file is reported, and saving over a file that
  changed elsewhere asks first. Menu › Follow file follows a growing file
  such as a log, like `tail -f`; the tab is read-only meanwhile.
- Bookmarks: Ctrl+F2 sets or removes one, F2 and Shift+F2 jump to the
  next and previous. They follow your edits and stay in the session.
  Home › Find › Bookmarks marks the lines with matches, copies, cuts or
  deletes the marked lines, deletes the others, or removes all marks.
- Word completion from the words of the document, after three letters or
  with Ctrl+Space; no AI and no language server. Up and Down choose,
  Enter or Tab take a word, Esc closes. `word_completion = false` turns
  it off.
- Word wrap (View › Show › Word wrap) at the width of the window and at
  word boundaries. Up and Down move through the wrapped rows. Only the
  lines on screen are wrapped, so large files stay fast.
- Folding by indentation, and by headings in Markdown: marks in the
  gutter, Ctrl+K Ctrl+L folds or unfolds, Ctrl+K Ctrl+0 folds all,
  Ctrl+K Ctrl+J unfolds all. A cursor or a match in a folded block opens
  it.
- Split view (Menu › Split view, or Show beside in the menu of a tab):
  the same file at two places, or two tabs, side by side. A click or
  Ctrl+1 and Ctrl+2 choose the side the keys go to.
- Function list (Ctrl+R, Language › Overview › Function list): the
  definitions of the file from tree-sitter, or the headings of a
  Markdown file, with a search; Enter jumps there.
- Document map at the right edge (Language › Overview › Document map, or
  the settings): the file in small, the visible part marked; click, drag
  or scroll it. Off unless you turn it on.
- Menu › Print … and Export as PDF …: A4 pages with the editor font
  embedded, line numbers, syntax colours and a header with path and page
  number. Print opens the PDF in the system's viewer.
- Named sessions: Menu › Save session … keeps the open windows with their
  files, Open session … brings them back.
- Own shortcuts in `settings.toml`, section `[keys]`, such as
  `"Ctrl+Alt+P" = "print"`, for every command of the ribbon and the menu;
  `"none"` frees a built-in one. Mistakes are shown with their line and a
  suggestion.
- 14 more languages, 36 in all: Batch, CMake, Dart, Diff, Elixir,
  Haskell, INI, Lua, Makefile, Pascal, PowerShell, R, Swift and Zig.
- Own languages: a file in the `languages` folder of the config folder
  names the extensions, keywords, comments, strings and numbers of a
  language, and Strax colours its files at once. Define a language … at
  the end of the language picker creates an example.
- The interface in German. It follows the language of the system, or
  `interface_language` (`system`, `en`, `de`) and its switch in the
  settings. Messages about mistakes in `settings.toml`, themes and
  language files stay English.

### Changed

- When the window is too narrow for the ribbon, the small buttons of a
  group show only their icon, group by group from the right; their
  tooltips keep the name and the shortcut. The ribbon scrolls only when
  that is not enough.
- Next occurrence has the key tip O; N is New now.
- The language picker is sorted regardless of case.

### Fixed

- A language chosen by hand for a file was kept in the session but not
  used again after a restart. Detect automatically now forgets the
  choice.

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
