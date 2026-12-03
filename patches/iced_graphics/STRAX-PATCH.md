# Patch an iced_graphics 0.14.0

Grundlage: `iced_graphics` 0.14.0 von crates.io (MIT, Lizenz in `LICENSE`), eingebunden über `[patch.crates-io]` im Workspace-`Cargo.toml`. Geändert sind nur `src/text.rs`, `src/text/paragraph.rs` und `Cargo.toml`; alles andere ist unverändert. Prüfen:

```bash
diff -r ~/.cargo/registry/src/*/iced_graphics-0.14.0/src patches/iced_graphics/src
```

## Warum

`font_system()` legt beim ersten Aufruf cosmic-texts `FontSystem` mit `new_with_fonts` an, und das liest immer alle Systemschriften ein. Im Spike kostete das warm 21 ms und kalt 381 ms vor dem ersten Bild (`docs/SPIKE-REPORT.md`). Strax lädt vor dem ersten Bild nur die eingebaute Editorschrift und eine Oberflächenschrift und liest die Systemschriften danach in einem eigenen Thread.

## Was geändert ist

1. `font_system()` legt die Datenbank selbst an: nur die eingebauten iced-Schriften, dieselben generischen Familien wie cosmic-text, Sprache über `sys-locale` (dieselbe Crate, die cosmic-text nutzt). Danach `cosmic_text::FontSystem::new_with_locale_and_db`.
2. Neu: `FontSystem::add_faces(faces)` übernimmt Schriften, die ein anderer Thread in eine eigene `fontdb::Database` gelesen hat, und zählt die Version hoch. So hält der Aufrufer die Sperre nur für das Kopieren der Einträge, und iceds Absätze formen sich beim nächsten Layout neu (`Paragraph::compare` vergleicht die Version).
3. `Cargo.toml`: Abhängigkeit `sys-locale = "0.3"`.
4. `rustfmt.toml` mit iceds Zeilenbreite, damit `cargo fmt --all` den Code nicht umformatiert.
5. `src/text/paragraph.rs`, `Paragraph::with_spans`: Ein ausdrücklich verlangtes `Shaping::Basic` bleibt erhalten; das Original formt Absätze mit mehreren Spans immer mit `Advanced`. Der Editor färbt Zeilen über Spans (Syntaxfarben, unsichtbare Zeichen) und verlangt `Basic` für Zeilen aus ASCII-Zeichen. Damit formen sich farbige Zeilen so schnell wie einfarbige, und es entstehen keine Ligaturen (JetBrains Mono setzt sie mit `calt`, das nur `Advanced` anwendet; Ligaturen sind im Theme standardmäßig aus). `Auto` und `Advanced` verhalten sich wie im Original.

## Pflege

Bei jedem iced-Update: neue Version nach `patches/iced_graphics` kopieren, die Änderungen in `src/text.rs`, `src/text/paragraph.rs` und `Cargo.toml` übertragen, diese Datei anpassen. Ziel ist, die Änderung upstream anzubieten (eine Einstellung „keine Systemschriften beim Start“), dann entfällt der Patch.
