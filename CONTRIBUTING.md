# Contributing to Strax

Thank you for helping. Strax is the image viewer among editors: it opens a
file and you can type in under 150 ms. Every change is measured against that
promise. Read this page before opening an issue or a pull request.

The design documents under [`docs/`](docs/) are written in German; code,
comments, commit messages and these root files are in English.

## Check against the non-goals first

Strax will never be an IDE (debugger, build systems, project configuration),
an AI editor, a language-server host, a platform with an extension
marketplace, or a terminal or browser replacement. For every proposal ask:
**does it make start-up slower or the interface busier?** If yes, it does not
belong in the core.

## Before you send a pull request

Run exactly what CI runs:

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test --all
```

- Core logic (`crates/strax-core`) is written test-first. The core has no GUI,
  window or graphics dependencies (`cargo xtask check-core-deps`).
- Performance claims need a measured value and the method. Use
  `cargo xtask bench-startup` for start-up time and put results under
  `docs/measurements/`.
- New dependencies need a reason in `docs/DEPENDENCIES.md` with their size and
  start-up impact. Only permissive licences (MIT, Apache-2.0, BSD, ISC, Zlib,
  …); `cargo deny check` enforces this. When in doubt: no dependency.
- No `unsafe` without a comment that explains why it is needed.
- Small, thematic commits. One topic per commit.

## Commit messages

```
[part] Short summary in the imperative, at most 60 characters

A longer description: what changes and why, in full sentences, wrapped
at 72 characters. Lists with "- " are fine.
```

`part` is the affected area in lower case: `[core]`, `[core/diff]`,
`[app/ribbon]`, `[xtask]`, `[ci]`, `[docs]`, `[deps]`.

## Code style

- `rustfmt` defaults, clippy without warnings; an `#[allow(…)]` needs a
  comment why.
- Names say what something is; no abbreviations beyond established ones.
- Every public item has a doc comment describing behaviour.
- Errors in the core are own types with `Display`, never panics. The
  interface shows errors as messages and does not crash.
- Tests are named after the expected behaviour
  (`mixed_line_endings_survive_a_save`), one thing per test.
