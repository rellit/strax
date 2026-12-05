# CLAUDE.md – Strax

Strax ist ein schlanker, extrem schnell startender Texteditor für Windows, macOS und Linux.
Er ist der Bildbetrachter unter den Editoren, kein Photoshop. Lizenz: MIT.
Der Name steht fest (Tim, 3. Dezember 2026). Der Binärname wird nur an einer Stelle gepflegt: `[[bin]] name` in `crates/strax-app/Cargo.toml` (Cargo erlaubt `[[bin]]` nicht im virtuellen Workspace-Manifest); Werkzeuge wie xtask leiten ihn daraus ab.

Konzept: `docs/KONZEPT.md` (Kurzfassung), `docs/KONZEPT-LANG.md` (ausführlich). Aktuelles Arbeitsziel: `GOAL.md`.

## Das Kernversprechen

Doppelklick auf eine Datei, und nach unter 150 ms kann man tippen. Jede Entscheidung wird daran gemessen.

## Nicht-Ziele (hart, nicht verhandelbar)

Strax wird nie:

- eine IDE: kein Debugger, keine Build-Systeme, keine Projekt-Konfiguration
- ein KI-Editor: keine Agenten, kein Chat, keine KI-Vervollständigung
- ein Sprachserver-Host (LSP)
- eine Plattform mit Extension-Marktplatz

Prüffrage für jede Änderung: Macht sie den Start langsamer oder die Oberfläche voller? Wenn ja, gehört sie nicht in den Kern.
Wenn eine Aufgabe nur durch Verletzen eines Nicht-Ziels lösbar scheint: nicht umsetzen, sondern im Bericht dokumentieren.

## Leistungsziele

| Messgröße | Ziel |
| --- | --- |
| Kaltstart bis Datei editierbar (100 KB) | < 150 ms |
| Datei öffnen bei laufender Instanz | < 50 ms |
| Tastendruck bis Zeichen sichtbar | < 8 ms (GPU), < 16 ms (Software) |
| RAM im Leerlauf, eine Datei offen | < 60 MB |
| 100-MB-Datei bis erste Ansicht | < 1 s |
| Programmgröße (ohne Extensions) | < 30 MB |

Programmgröße: Bis zum 5. Dezember 2026 lag das Ziel bei < 20 MB; mit der WebAssembly-Laufzeit für die Grammatiken wurde es verfehlt, Tim hatte etwa 23 MB hingenommen. Seitdem gilt < 30 MB (Tim: auf allen aktuellen Plattformen angemessen). Der CI-Job „Binary size“ scheitert über 30 000 000 Bytes.

Zahlen werden gemessen, nicht geschätzt. Behauptungen über Performance immer mit Messwert und Messmethode.

## Architektur-Regeln

- Cargo-Workspace. `crates/strax-core` ist reines Rust ohne GUI-, Fenster- oder Grafik-Abhängigkeiten. Es darf iced, winit, wgpu nicht kennen.
- `crates/strax-app` enthält Oberfläche (iced), Renderer-Wahl und Plattform-Code.
- Die Oberfläche fragt den Kern nur nach dem sichtbaren Ausschnitt. Nie den ganzen Text pro Frame anfassen.
- Rendering: GPU über wgpu, Software über tiny-skia (beides über iced). Unter Windows **nie Vulkan**, nur DirectX 12 (Vulkan-Instanz kostet dort mehrere hundert ms).
- Nichts Teures vor dem ersten Frame: kein Netzwerk, keine Plugins, kein Scannen von Ordnern, keine Fonts außer dem einen benötigten.

## Technik

Rust stable, Edition 2024.

Jede neue Abhängigkeit wird in `docs/DEPENDENCIES.md` mit Zweck und Größen-/Startzeit-Einfluss begründet; ihre aktuelle Version beim Hinzufügen per `cargo search` prüfen. Im Zweifel keine Abhängigkeit.

Lizenzen: Strax selbst ist MIT. Abhängigkeiten nur mit freizügiger Lizenz (MIT, Apache-2.0, BSD-2/3-Clause, ISC, Zlib, BSL-1.0, Unicode-3.0, CC0-1.0, Unlicense; Schriften OFL-1.1), nie Copyleft (GPL, LGPL, AGPL, MPL, EUPL, CDDL) und nie ohne Lizenzangabe. Bei Wahlmöglichkeit gilt MIT. `cargo-deny` in der CI setzt das durch. Begründung: `docs/KONZEPT-LANG.md`, Abschnitt „Lizenzen der Abhängigkeiten“.
Ausnahme (Tim, 5. Dezember 2026): Werkzeuge, die nur die Website in `site/` bauen, dürfen andere Lizenzen haben, weil nichts davon in den Editor oder in die ausgelieferte Seite kommt; sie stehen in `docs/DEPENDENCIES.md`, Abschnitt „Website“.

## Arbeitsweise

- Code, Bezeichner, Kommentare und Commit-Messages auf Englisch. Dokumentation unter `docs/` auf Deutsch.
- Vor jedem Commit: `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all`.
- Kern-Logik testgetrieben: erst Test, dann Implementierung.
- Kein `unsafe` ohne Kommentar, der die Notwendigkeit begründet.
- Nicht raten bei APIs von iced/wgpu: Dokumentation bzw. Quellcode der verwendeten Version prüfen, die Versionen ändern sich häufig.
- Plattformen: entwickelt wird auf Windows. macOS und Linux werden über GitHub Actions geprüft.

## Code-Stil

- Formatierung: `rustfmt` mit Standardeinstellungen, keine eigenen Ausnahmen. Clippy ohne Warnungen; ein `#[allow(…)]` nur mit Kommentar, warum.
- Namen sagen, was etwas ist: keine Abkürzungen außer etablierten (`len`, `eol`, `utf8`). Typen im Singular, Module nach ihrem Inhalt (`encoding`, `diff`), nicht nach Schichten (`utils`, `helpers`).
- Kleine Funktionen mit einer Aufgabe; mehr als ~60 Zeilen oder mehr als drei Verschachtelungsebenen sind ein Grund zum Aufteilen.
- Jedes öffentliche Element hat einen Doc-Kommentar (`///`), der das Verhalten beschreibt, nicht die Implementierung. Kommentare im Code erklären das Warum.
- Fehler: im Kern eigene Fehlertypen mit `Display`, keine Panics. `unwrap`/`expect` nur in Tests oder mit Kommentar, warum der Fall nicht eintreten kann. Die Oberfläche zeigt Fehler als Meldung, sie stürzt nicht ab.
- Tests heißen nach dem erwarteten Verhalten (`mixed_line_endings_survive_a_save`), nicht nach der Funktion (`test_save`). Ein Test prüft eine Sache.
- Keine toten Codepfade, keine auskommentierten Blöcke, keine `TODO` ohne Verweis auf `GOAL.md` oder ein Issue.
- `use` gruppiert nach `std`, externe Crates, eigene Module.

## Commits

Format:

```
[Teil] Kurzbeschreibung

Lange Beschreibung: was sich ändert und warum, in ganzen Sätzen,
umbrochen nach 72 Zeichen. Aufzählungen mit "- " sind erlaubt.

Co-Authored-By: …
```

- **Teil** ist der betroffene Bereich, klein geschrieben: der Crate oder ein fester Bereich, bei Bedarf mit Unterbereich, z. B. `[core]`, `[core/diff]`, `[app/ribbon]`, `[xtask]`, `[ci]`, `[docs]`, `[deps]`. Betrifft ein Commit mehrere Bereiche, gilt der wichtigste; sind es gleichwertig mehrere, mit Komma: `[core, app]`.
- **Kurzbeschreibung:** Englisch, Imperativ, höchstens 60 Zeichen, kein Punkt am Ende („Detect encodings with chardetng“).
- **Lange Beschreibung:** Englisch, Pflicht außer bei trivialen Änderungen (Tippfehler). Sagt, warum die Änderung nötig ist und was sie bewirkt, nicht Zeile für Zeile, was geändert wurde. Messwerte mit Methode.
- Kleine Commits, ein Commit = ein Thema. Formatierung, Umbenennungen und Verhaltensänderungen nicht mischen.
- Zwischenziel aus `GOAL.md` erreicht: Checkbox und Fortschrittsnotiz im selben Commit.

## Was nur Tim prüfen kann

Gefühl beim Tippen und Scrollen, Optik, Verhalten in einer VM und über Remote Desktop. Dafür im Bericht konkrete Prüfschritte notieren statt Annahmen zu treffen.
