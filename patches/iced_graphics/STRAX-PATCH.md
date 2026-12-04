# Patch an iced_graphics 0.14.0

Grundlage: `iced_graphics` 0.14.0 von crates.io (MIT, Lizenz in `LICENSE`), eingebunden über `[patch.crates-io]` im Workspace-`Cargo.toml`. Geändert sind nur `src/text.rs`, `src/text/paragraph.rs`, `src/damage.rs` und `Cargo.toml`; alles andere ist unverändert. Prüfen:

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
6. `src/damage.rs`, `group`: Ergeben sich mehr als drei Schadensbereiche, werden sie zu einem Rechteck um alle zusammengefasst. Der Software-Renderer (iced_tiny_skia) zeichnet jede Ebene einmal pro Bereich; jeder Durchgang leert eine fenstergroße Clip-Maske und füllt große Flächen (Hintergründe) mit Maske vollständig. Beim Scrollen und Zoomen ändert sich jede sichtbare Zeile, das Original bildet daraus Dutzende Bereiche. Gemessen im Release-Build auf Xvfb, 1200 × 800 Pixel, Software-Renderer: ein Zoomschritt 81 → 6,9 ms, Scrollen in der 100-MB-Datei mit allen unsichtbaren Zeichen 96 → 6,1 ms (Median, Methode: `docs/measurements/results-linux-m11.md`). Wo sich nur wenig ändert (Cursor blinkt, ein Zeichen), bleibt es bei höchstens drei kleinen Bereichen.
7. `src/text.rs`, `Text::visible_bounds`: Bei `Text::Cached` beginnt `bounds` am Ankerpunkt, gezeichnet wird der Text aber je nach Ausrichtung links davon oder darüber (iced_tiny_skia, `draw_cached`). Das Original meldet die Grenzen, als wäre der Text oben links verankert. Der Software-Renderer zeichnet nur die Bereiche neu, deren Primitive sich geändert haben; ein geänderter, senkrecht zentrierter Text wurde deshalb nur in seiner unteren Hälfte neu gezeichnet. Sichtbar war das am Schrift-Auswahlfeld in den Einstellungen: Nach jedem Wechsel von `font_family` standen oben noch Reste des alten Namens. Jetzt werden die Grenzen um den Ankerpunkt herum gelegt, wie gezeichnet wird. Test: `crates/strax-app/tests/text_damage.rs`.

## Pflege

Bei jedem iced-Update: neue Version nach `patches/iced_graphics` kopieren, die Änderungen in `src/text.rs`, `src/text/paragraph.rs`, `src/damage.rs` und `Cargo.toml` übertragen, diese Datei anpassen. Ziel ist, die Änderung upstream anzubieten (eine Einstellung „keine Systemschriften beim Start“), dann entfällt der Patch.
