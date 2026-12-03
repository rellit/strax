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

### Syntaxhervorhebung (M7)

Alle Grammatiken müssen gegen dieselbe tree-sitter-Laufzeit linken; die Versionen sind zusammen gewählt (Grammatik-ABI 14 oder 15, tree-sitter 0.27 lädt 13–15). Messwerte und Größenaufteilung: `docs/measurements/results-linux-syntax.md`.

| Crate | Lizenz | Zweck | Größe / Startzeit |
| --- | --- | --- | --- |
| tree-sitter 0.27.2 | MIT | Parser-Laufzeit, Abfragen (Highlights, Injections), inkrementelles Parsen | Laufzeit ≈ 0,25 MB; nichts vor dem ersten Frame: Abfragen einer Sprache werden beim ersten Öffnen übersetzt (3–45 ms, im Hintergrund-Thread) |
| tree-sitter-bash 0.25.1 | MIT | Shell | 1,3 MB |
| tree-sitter-c 0.24.2 | MIT | C (Abfragen auch als Grundlage für C++) | 0,6 MB |
| tree-sitter-cpp 0.23.4 | MIT | C++ | 3,4 MB |
| tree-sitter-c-sharp 0.24.0 | MIT | C# | 7,2 MB |
| tree-sitter-css 0.25.0 | MIT | CSS, auch in HTML-`<style>` | 0,1 MB |
| tree-sitter-go 0.25.0 | MIT | Go | 0,2 MB |
| tree-sitter-html 0.23.2 | MIT | HTML, auch um PHP-Code | 0,02 MB |
| tree-sitter-java 0.23.5 | MIT | Java | 0,4 MB |
| tree-sitter-javascript 0.25.0 | MIT | JavaScript mit JSX, auch in HTML-`<script>`; Abfragen auch für TypeScript | 0,4 MB |
| tree-sitter-json 0.24.8 | MIT | JSON | 0,01 MB |
| tree-sitter-md 0.5.4 | MIT | Markdown (Block- und Inline-Grammatik), Codeblöcke als eingebettete Sprachen | 0,7 MB |
| tree-sitter-php 0.25.2 | MIT | PHP (Variante mit HTML drumherum) | 1,1 MB |
| tree-sitter-python 0.25.0 | MIT | Python | 0,5 MB |
| tree-sitter-ruby 0.23.1 | MIT | Ruby | 2,1 MB |
| tree-sitter-rust 0.24.2 | MIT | Rust | 1,1 MB |
| tree-sitter-sequel 0.3.13 | MIT | SQL (Grammatik DerekStride/tree-sitter-sql; die Crate `tree-sitter-sql` ist veraltet) | 13,4 MB |
| tree-sitter-toml-ng 0.7.0 | MIT | TOML (Grammatik tree-sitter-grammars/tree-sitter-toml; `tree-sitter-toml` ist veraltet) | 0,03 MB |
| tree-sitter-typescript 0.23.2 | MIT | TypeScript und TSX | 2,9 MB |
| tree-sitter-xml 0.7.0 | MIT | XML | 0,05 MB |
| tree-sitter-yaml 0.7.2 | MIT | YAML; hebt nur die ersten 32 767 Zeilen hervor (Zeilennummern im Scanner als `int16_t`) | 0,2 MB |
| tree-sitter-language 0.1.9 | MIT | über tree-sitter und alle Grammatiken: gemeinsamer Typ für die Grammatik-Funktion | winzig |
| streaming-iterator 0.1.9 | MIT oder Apache-2.0 | über tree-sitter: Iterator über Abfrage-Treffer | winzig |
| regex 1.13, regex-automata 0.4, regex-syntax 0.8, aho-corasick 1.1 | MIT oder Apache-2.0 (aho-corasick: Unlicense oder MIT) | über tree-sitter: Prädikate `#match?` in Abfragen | zusammen mit den Abfragetexten ≈ 1,7 MB „Rest“; Übersetzen der Muster gehört zum ersten Öffnen einer Sprache |

Nur beim Bauen: cc (über die Grammatiken, übersetzt die C-Parser; war schon da), serde_json 1.0, itoa 1.0 (MIT oder Apache-2.0) und zmij 1.0 (MIT) über das Build-Skript von tree-sitter. Nicht im Programm.

Eigene Kopie: die Abfrage `queries/injections-text.scm` von tree-sitter-php (MIT, steht in `crates/strax-core/src/syntax/grammar.rs`), weil die Crate sie nicht exportiert; sie bindet das HTML um den PHP-Code ein.

**Größe insgesamt:** +37 684 216 Bytes, sobald die Oberfläche `Syntax` benutzt (Messung über die Beispiele `syntax_size` und `syntax_size_baseline`). Das Programm läge dann bei rund 49 MB, das Ziel „< 20 MB“ ist damit überschritten. Vorschlag, welche Grammatiken wegfallen oder getrennt geladen werden: `docs/measurements/results-linux-syntax.md`, Abschnitt „Vorschlag“. Solange `Syntax` nicht aufgerufen wird, linkt der Linker keine Grammatik, das Programm bleibt gleich groß.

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
| notify 9.0 | CC0-1.0; mit notify-types (MIT oder Apache-2.0), walkdir und same-file (Unlicense oder MIT), xxhash-rust (BSL-1.0); unter Linux inotify und inotify-sys (ISC) und mio (MIT), unter macOS objc2-core-services (Zlib, Apache-2.0 oder MIT), unter BSD kqueue und kqueue-sys (MIT) | `settings.toml` ohne Neustart übernehmen (M9): beobachtet den Konfigurationsordner, nicht rekursiv; nach 150 ms Ruhe wird die Datei neu gelesen. Seit M12 beobachtet ein zweiter Beobachter den Ordner `themes` darin, ebenfalls nicht rekursiv und nur, wenn es ihn gibt: Theme-Dateien wirken ohne Neustart | +288 856 Bytes (14 006 352 → 14 295 208, Linux x86_64, Release; gemessen durch Bauen derselben Quellen ohne notify). Keine Startkosten: der Beobachter (ein inotify-Thread) startet erst nach dem ersten Frame und nur, wenn der Konfigurationsordner existiert |
| rfd 0.18 (ohne Standard-Features, mit `xdg-portal` und `wayland`) | MIT; zieht pollster (MIT oder Apache-2.0) nach, unter macOS block2 und objc2-app-kit (MIT bzw. Zlib, Apache-2.0 oder MIT) | Dialoge Öffnen, Speichern unter und Ordner öffnen (M9), asynchron, die Oberfläche bleibt bedienbar. Unter Linux über das xdg-desktop-portal statt GTK: kein GTK im Programm, libdbus wird erst beim ersten Dialog per `dlopen` geladen; unter Windows `IFileDialog`, unter macOS `NSOpenPanel` | +126 696 Bytes (14 168 512 → 14 295 208, Linux x86_64, Release; gemessen durch Bauen ohne rfd). Keine Startkosten: vor dem ersten Dialog wird nichts geladen oder verbunden |
| lyon 1.0 (über iced, Feature `canvas`) | MIT oder Apache-2.0; mit lyon_algorithms, lyon_geom, lyon_path und lyon_tessellation (MIT oder Apache-2.0) und float_next_after (MIT) | Zeichnet die Icons des Menübands, der Kopfzeile und der Tabs (M10) als Striche aus den Pfaddaten in `crates/strax-app/src/icons.rs`: scharf in jeder Skalierung, in der Textfarbe und ohne Dateien. Die Striche werden je Icon, Farbe und Größe einmal zerlegt und dann aus dem Cache gezeichnet. Verworfen: iced's `svg` (resvg/usvg, liest zur Laufzeit XML und ist deutlich größer) und fertige Bitmaps (`image`, unscharf bei 150 % und je Farbe eine Datei) | +81 136 Bytes (14 590 408 → 14 671 544, Linux x86_64, Release; gemessen durch Bauen derselben Quellen, Stand 403b539, ohne `canvas` und mit den Icons als leerer Fläche). Startzeit: Die Icons des sichtbaren Reiters werden im ersten Frame zerlegt und gezeichnet, etwa 1,0 ms bis zum ersten Bild (Software-Renderer, warm; `docs/measurements/results-linux-m10.md`) |

M9 (Tabs, Fenster, Sitzung, eine Instanz, Dialoge) vergrößert das Programm insgesamt um 884 560 Bytes (13 410 776 → 14 295 336, Linux x86_64, Release, Commit a600b22 gegen 6534db4). Davon sind 288 856 Bytes notify und 126 696 Bytes rfd; der Rest ist der neue Code selbst samt den Teilen von iced und der Standardbibliothek, die er zusätzlich benutzt. Die Vergleichsbauten ohne notify und ohne rfd stammen aus einem Stand kurz davor, dessen volles Programm 14 295 208 Bytes hatte (128 Bytes weniger; danach wurde nur `main` in kleinere Funktionen aufgeteilt).

M10 und M12 (Kopfzeile, Menüband, Menüs, Tabs, Statusleiste, Dialoge, Themes) vergrößern das Programm um 341 664 Bytes (14 332 488 → 14 674 152, +2,4 %, Linux x86_64, Release, Commit cbb3a57 gegen 3517ff7). Davon sind 81 136 Bytes iced's `canvas` mit lyon für die Icons; der Rest ist der neue Code samt den Teilen von iced, die er zusätzlich benutzt. Weitere Abhängigkeiten kommen nicht dazu: Hell/Dunkel nach System liest unter Linux das Programm `gdbus`, Theme-Dateien beobachtet das schon vorhandene notify.

iced läuft **ohne** Standard-Features. Eingeschaltet: `wgpu`, `tiny-skia`, `crisp`, `thread-pool`, `x11`, `wayland`, `advanced`, `canvas` (Icons, siehe lyon oben). Bewusst weggelassen:

- `linux-theme-detection`: fragt beim Start über D-Bus das Systemthema ab (Crate mundy, Apache-2.0) und wartet dafür bis zu 200 ms – Startzeit und weitere Abhängigkeiten. Hell/Dunkel nach System (M12, `theme_light`/`theme_dark`) kommt ohne sie aus: Unter Windows und macOS meldet winit das Erscheinungsbild (`iced::system::theme`, `theme_changes`), unter Linux fragt Strax erst nach dem ersten Frame das xdg-desktop-portal über das Programm `gdbus` (ein Aufruf, für Änderungen `gdbus monitor`; `crates/strax-app/src/appearance.rs`). Ohne `gdbus` oder Portal bleibt `theme` maßgeblich.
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
