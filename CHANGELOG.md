# Changelog

All notable changes are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

First version (0.1) in progress; see [`GOAL.md`](GOAL.md) for the state of
each milestone.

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
- Window with header, File menu, ribbon (collapsible with Ctrl+F1, KeyTips
  with Alt), tabs at the top, left or right, and a status bar whose fields
  open their choices.
- Several windows, a single running instance that takes over files from
  further calls, and a session with crash recovery for unsaved tabs.
- Search bar with match count, replace and go to line; invisible
  characters; font zoom; bracket matching; column selection.
- Open folder with a file tree (Ctrl+B), quick open (Ctrl+P) and find in
  files (Ctrl+Shift+F).
- Comparison view: `strax --diff a b` or Tools › Compare, side by side with
  placeholders, word and character marks, an overview bar, F7 and
  Shift+F7, and taking blocks over with Alt+arrows.
- `settings.toml` with live reload and a separate session state.
