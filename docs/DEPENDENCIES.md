# Abhängigkeiten

Jede Abhängigkeit steht hier mit Zweck, Lizenz und Einfluss auf Größe und Startzeit. Regel aus `CLAUDE.md`: Im Zweifel keine Abhängigkeit. Erlaubte Lizenzen: siehe `CLAUDE.md` und `deny.toml`; geprüft mit `cargo deny check licenses bans sources` (CI-Job „Licenses and sources“).

Rust: stable, mindestens 1.100 (`rust-version` im Workspace).

## strax-core (Editor-Kern, ohne GUI)

| Crate | Lizenz | Zweck | Größe / Startzeit |
| --- | --- | --- | --- |
| ropey 1.6 | MIT | Textspeicher (Rope). Ohne Standard-Feature `unicode_lines`: nur LF, CR, CRLF trennen Zeilen | klein; Laden einer Datei kostet einmal das Kopieren in die Rope-Blöcke |
| encoding_rs 0.8 | (MIT oder Apache-2.0) und BSD-3-Clause | Zeichensätze lesen und schreiben (Windows-1252 usw.) | Tabellen für alle WHATWG-Zeichensätze, einige hundert KB; keine Startkosten |
| memmap2 0.9 | MIT oder Apache-2.0 | große Dateien einblenden statt in einen Puffer kopieren | winzig |
| unicode-segmentation 1.x | MIT oder Apache-2.0 | Cursor springt über ganze Graphem-Cluster (Emoji, CRLF, kombinierende Zeichen) | steckt über cosmic-text ohnehin im Programm, kostet nichts extra |

Nur für Tests: tempfile (MIT oder Apache-2.0), strax-testdata (eigene Crate).

## strax-app (Oberfläche)

| Crate | Lizenz | Zweck | Größe / Startzeit |
| --- | --- | --- | --- |
| iced 0.14 | MIT | Fenster, Eingabe, Renderer (wgpu und tiny-skia) | der Löwenanteil der Programmgröße, siehe unten |
| log 0.4 | MIT oder Apache-2.0 | Ausgabe mit `--verbose` | winzig |
| libc 0.2 (nur Unix) | MIT oder Apache-2.0 | Startzeitmessung (Z5): Prozessstart und Arbeitsspeicher unter Linux (`sysconf`, `clock_gettime`) und macOS (`proc_pidinfo`) | steckt über winit, wgpu und memmap2 ohnehin im Programm; reine Funktionsdeklarationen, keine Startkosten |
| windows-sys 0.61 (nur Windows) | MIT oder Apache-2.0 | Startzeitmessung (Z5): `GetProcessTimes`, `GetSystemTimePreciseAsFileTime`, `GetProcessMemoryInfo` | dieselbe Version zieht softbuffer (über iced) ohnehin herein; nur Deklarationen, eingeschaltet sind vier Feature-Module |

iced läuft **ohne** Standard-Features. Eingeschaltet: `wgpu`, `tiny-skia`, `crisp`, `thread-pool`, `x11`, `wayland`, `advanced`. Bewusst weggelassen:

- `linux-theme-detection`: fragt beim Start über D-Bus das Systemthema ab (Crate mundy, Apache-2.0) – Startzeit und weitere Abhängigkeiten. Hell/Dunkel nach System kommt in Phase 1, dann nach dem ersten Bild.
- `web-colors`: andere Farbmischung im wgpu-Renderer; ohne sie zeichnen beide Renderer gleich.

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
