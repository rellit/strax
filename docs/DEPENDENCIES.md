# Abhängigkeiten

Jede Abhängigkeit steht hier mit Zweck, Lizenz und Einfluss auf Größe und Startzeit. Regel aus `CLAUDE.md`: Im Zweifel keine Abhängigkeit. Erlaubte Lizenzen: siehe `CLAUDE.md` und `deny.toml`; geprüft mit `cargo deny check licenses bans sources` (CI-Job „Licenses and sources“).

Rust: stable, mindestens 1.100 (`rust-version` im Workspace).

## strax-core (Editor-Kern, ohne GUI)

| Crate | Lizenz | Zweck | Größe / Startzeit |
| --- | --- | --- | --- |
| regex 1.13 (nur `std`, `unicode`, `perf`) | MIT oder Apache-2.0; mit regex-automata und regex-syntax (beide MIT oder Apache-2.0) und memchr (MIT oder Unlicense) | Suchen und Ersetzen mit regulären Ausdrücken (Konzept Phase 1), Gruppen `$1` beim Ersetzen; Textsuche läuft über dieselbe Maschine mit maskiertem Muster. Garantiert lineare Laufzeit, kein Backtracking | keine Startkosten: Muster werden erst beim Suchen übersetzt. Die Programmgröße wird gemessen, sobald die Suchleiste die Suche nutzt (M11); vorher entfernt LTO den ungenutzten Code |
| ropey 1.6 | MIT | Textspeicher (Rope). Ohne Standard-Feature `unicode_lines`: nur LF, CR, CRLF trennen Zeilen | klein; Laden einer Datei kostet einmal das Kopieren in die Rope-Blöcke |
| chardetng 1.0 (ohne Standard-Features, also ohne rayon) | MIT oder Apache-2.0; zieht cfg-if (MIT oder Apache-2.0) und memchr (MIT oder Unlicense) nach, beide stecken über futures-util und quick-xml ohnehin im Programm | Zeichensatz raten, wenn eine Datei weder BOM hat noch gültiges UTF-8 ist (Konzept: „Zeichensatz erkennen“). Die Erkennung von Firefox, passt zu encoding_rs | +100 840 Bytes Programmgröße zusammen mit dem übrigen M5-Code (11 827 128 → 11 927 968, Linux x86_64, Release). Keine Kosten bei UTF-8-Dateien; bei Altzeichensätzen 3,5 ms für 100 KB und 35 ms ab 1 MiB (höchstens das erste MiB wird angesehen; Median aus 21 Läufen, `guessing_the_encoding_of_a_large_legacy_file_is_fast` in `crates/strax-core/tests/encodings.rs`) |
| encoding_rs 0.8 | (MIT oder Apache-2.0) und BSD-3-Clause | Zeichensätze lesen und schreiben (Windows-1252 usw.) | Tabellen für alle WHATWG-Zeichensätze, einige hundert KB; keine Startkosten |
| ignore 0.4 (Standard-Features) | Unlicense oder MIT; zieht globset, walkdir, same-file und unter Windows winapi-util (alle Unlicense oder MIT) sowie bstr, crossbeam-deque und crossbeam-epoch (MIT oder Apache-2.0) nach. memchr, log, aho-corasick, regex-automata, regex-syntax und crossbeam-utils stecken ohnehin im Programm | „In Dateien suchen“ (M6): Ordner durchlaufen mit denselben Regeln wie Git und ripgrep – `.gitignore`, `.git/info/exclude` und globale Git-Excludes innerhalb eines Git-Repositorys, `.ignore` überall, versteckte Dateien und Ordner übersprungen. Selbst geschrieben wäre das ein eigener gitignore-Matcher mit allen Sonderfällen. Der Durchlauf ist einfädig; die crossbeam-Crates braucht nur der parallele Durchlauf | keine Startkosten: läuft erst beim Suchen, im Hintergrund-Thread. +246 384 Bytes für `search_folder` samt ignore-Baum, gemessen an einem Testprogramm mit dem Release-Profil des Workspace (Linux x86_64, `Document::open` und Suche ohne / mit `search_folder`: 2 063 632 → 2 310 016 Bytes). Im Editor wird die Größe gemessen, sobald die Oberfläche die Ordnersuche aufruft; vorher entfernt LTO den Code. Laufzeit: `docs/measurements/results-linux-folder-search.md` |
| memmap2 0.9 | MIT oder Apache-2.0 | große Dateien einblenden statt in einen Puffer kopieren | winzig |
| toml 1.2 (nur `std` und `parse`, ohne serde) | MIT oder Apache-2.0; mit serde_spanned, toml_datetime, toml_parser, winnow (alle MIT oder Apache-2.0) | Einstellungen, Sitzung und Themes lesen, mit Byte-Positionen für Meldungen mit Zeile (`DeTable`). Geschrieben wird die Sitzung von Hand, dafür braucht es kein serde | Parser ohne serde-Ableitungen; eine Einstellungsdatei lesen kostet Mikrosekunden (Messung in M2-Notiz) |
| unicode-segmentation 1.x | MIT oder Apache-2.0 | Cursor springt über ganze Graphem-Cluster (Emoji, CRLF, kombinierende Zeichen) | steckt über cosmic-text ohnehin im Programm, kostet nichts extra |

Nur für Tests: tempfile (MIT oder Apache-2.0), strax-testdata (eigene Crate).

## strax-app (Oberfläche)

| Crate | Lizenz | Zweck | Größe / Startzeit |
| --- | --- | --- | --- |
| iced 0.14 | MIT | Fenster, Eingabe, Renderer (wgpu und tiny-skia) | der Löwenanteil der Programmgröße, siehe unten |
| iced_graphics 0.14 (gepatcht) | MIT | Teil von iced; liegt als Kopie in `patches/iced_graphics` und wird per `[patch.crates-io]` eingebunden. Die Schriftdatenbank beginnt ohne Systemschriften, `FontSystem::add_faces` fügt Schriften später hinzu. Begründung und Pflege: `patches/iced_graphics/STRAX-PATCH.md` | spart vor dem ersten Frame das Einlesen der Systemschriften: warm 21 ms, kalt 381 ms (Spike) |
| sys-locale 0.3 (über den Patch) | MIT oder Apache-2.0 | Sprache des Systems für cosmic-text, die das Original über `FontSystem::new` selbst ermittelt | steckt über cosmic-text ohnehin im Programm |
| log 0.4 | MIT oder Apache-2.0 | Ausgabe mit `--verbose` | winzig |
| libc 0.2 (nur Unix) | MIT oder Apache-2.0 | Startzeitmessung (Z5): Prozessstart und Arbeitsspeicher unter Linux (`sysconf`, `clock_gettime`) und macOS (`proc_pidinfo`) | steckt über winit, wgpu und memmap2 ohnehin im Programm; reine Funktionsdeklarationen, keine Startkosten |
| windows-sys 0.61 (nur Windows) | MIT oder Apache-2.0 | Startzeitmessung (Z5): `GetProcessTimes`, `GetSystemTimePreciseAsFileTime`, `GetProcessMemoryInfo` | dieselbe Version zieht softbuffer (über iced) ohnehin herein; nur Deklarationen, eingeschaltet sind vier Feature-Module |

iced läuft **ohne** Standard-Features. Eingeschaltet: `wgpu`, `tiny-skia`, `crisp`, `thread-pool`, `x11`, `wayland`, `advanced`. Bewusst weggelassen:

- `linux-theme-detection`: fragt beim Start über D-Bus das Systemthema ab (Crate mundy, Apache-2.0) – Startzeit und weitere Abhängigkeiten. Hell/Dunkel nach System kommt in Phase 1, dann nach dem ersten Bild.
- `web-colors`: andere Farbmischung im wgpu-Renderer; ohne sie zeichnen beide Renderer gleich.

## Schriften (im Programm)

| Schrift | Lizenz | Zweck | Größe / Startzeit |
| --- | --- | --- | --- |
| JetBrains Mono 2.304: Regular, Italic, Bold, Bold Italic | OFL-1.1 (`crates/strax-app/fonts/OFL.txt`, auch in `about.hbs` und damit in `THIRD-PARTY-LICENSES.html`) | Editorschrift auf allen Systemen gleich, ohne Suche nach installierten Schriften | +1 119 488 Bytes Programmgröße (10 582 264 → 11 701 752, Linux x86_64); Laden aus dem Speicher samt Oberflächenschrift 0,9 ms (Median, `fonts_ms` in `docs/measurements/results-linux-software.md`) |

Die Oberflächenschrift wird nicht mitgeliefert: Strax liest genau eine Datei der Systemschrift über feste Pfade (Segoe UI, SF Pro, unter Linux Adwaita Sans, Cantarell, Ubuntu, Noto Sans oder DejaVu Sans; `crates/strax-app/src/fonts.rs`). Fehlt sie, gilt JetBrains Mono.

## strax-testdata und xtask (nicht im Programm)

| Crate | Lizenz | Zweck |
| --- | --- | --- |
| encoding_rs | s. o. | Windows-1252-Fixture erzeugen |
| strax-testdata | MIT (eigene Crate) | `cargo xtask gen-testdata` schreibt dieselben Fixtures wie die Kern-Tests |

## Werkzeuge (nicht im Programm)

| Werkzeug | Lizenz | Zweck |
| --- | --- | --- |
| cargo-deny | MIT oder Apache-2.0 | Lizenzen, verbotene Crates und Quellen in der CI prüfen |
| cargo-about | MIT oder Apache-2.0 | `THIRD-PARTY-LICENSES.html` für Releases erzeugen (`cargo about generate about.hbs`) |

## Release-Profil

Einstellungen im Workspace-`Cargo.toml`: `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`.

Gemessen am 3. Dezember 2026 unter Linux (x86_64) mit dem Platzhalter-Fenster aus Z1 (iced-Fenster mit einem Text), Größe der Binary in Bytes:

| Profil | Größe |
| --- | --- |
| Cargo-Standard (`lto = false`, 16 Codegen-Units, `panic = "unwind"`, kein Strip) | 21 270 424 |
| getrimmt (wie oben) | 9 793 896 (−54 %) |

Die Wirkung auf die Startzeit misst Z6 mit dem echten Editor.
