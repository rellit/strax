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
| etcetera 0.11 | MIT oder Apache-2.0; zieht cfg-if (MIT oder Apache-2.0) und unter Windows windows-sys nach, beide ohnehin im Programm | Ordner für Einstellungen (`settings.toml`) und Daten (Sitzung, Wiederherstellungskopien, Instanzdatei) nach den Regeln des Systems: XDG unter Linux, `~/Library/…` unter macOS, `%APPDATA%` unter Windows. `STRAX_CONFIG_DIR` und `STRAX_DATA_DIR` ersetzen sie (Tests, Messungen, portable Nutzung) | im Release-Programm vollständig eingebettet, keine eigenen Symbole, darum nicht getrennt messbar. Vor dem ersten Frame werden nur Umgebungsvariablen gelesen, kein Dateizugriff |
| notify 9.0 | CC0-1.0; mit notify-types (MIT oder Apache-2.0), walkdir und same-file (Unlicense oder MIT), xxhash-rust (BSL-1.0); unter Linux inotify und inotify-sys (ISC) und mio (MIT), unter macOS objc2-core-services (Zlib, Apache-2.0 oder MIT), unter BSD kqueue und kqueue-sys (MIT) | `settings.toml` ohne Neustart übernehmen (M9): beobachtet den Konfigurationsordner, nicht rekursiv; nach 150 ms Ruhe wird die Datei neu gelesen | +288 856 Bytes (14 006 352 → 14 295 208, Linux x86_64, Release; gemessen durch Bauen derselben Quellen ohne notify). Keine Startkosten: der Beobachter (ein inotify-Thread) startet erst nach dem ersten Frame und nur, wenn der Konfigurationsordner existiert |
| rfd 0.18 (ohne Standard-Features, mit `xdg-portal` und `wayland`) | MIT; zieht pollster (MIT oder Apache-2.0) nach, unter macOS block2 und objc2-app-kit (MIT bzw. Zlib, Apache-2.0 oder MIT) | Dialoge Öffnen, Speichern unter und Ordner öffnen (M9), asynchron, die Oberfläche bleibt bedienbar. Unter Linux über das xdg-desktop-portal statt GTK: kein GTK im Programm, libdbus wird erst beim ersten Dialog per `dlopen` geladen; unter Windows `IFileDialog`, unter macOS `NSOpenPanel` | +126 696 Bytes (14 168 512 → 14 295 208, Linux x86_64, Release; gemessen durch Bauen ohne rfd). Keine Startkosten: vor dem ersten Dialog wird nichts geladen oder verbunden |

M9 (Tabs, Fenster, Sitzung, eine Instanz, Dialoge) vergrößert das Programm insgesamt um 884 560 Bytes (13 410 776 → 14 295 336, Linux x86_64, Release, Commit a600b22 gegen 6534db4). Davon sind 288 856 Bytes notify und 126 696 Bytes rfd; der Rest ist der neue Code selbst samt den Teilen von iced und der Standardbibliothek, die er zusätzlich benutzt. Die Vergleichsbauten ohne notify und ohne rfd stammen aus einem Stand kurz davor, dessen volles Programm 14 295 208 Bytes hatte (128 Bytes weniger; danach wurde nur `main` in kleinere Funktionen aufgeteilt).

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
