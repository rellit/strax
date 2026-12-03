# CLAUDE.md – Suni (Arbeitstitel)

Suni ist ein schlanker, extrem schnell startender Texteditor für Windows, macOS und Linux.
Er ist der Bildbetrachter unter den Editoren, kein Photoshop. Lizenz: MIT.
Der Name ist ein Arbeitstitel und kann sich ändern: Projekt- und Binärname nur an einer Stelle pflegen: `[[bin]] name` in `crates/suni-app/Cargo.toml` (Cargo erlaubt `[[bin]]` nicht im virtuellen Workspace-Manifest); alles andere leitet den Namen daraus ab.

Konzept: `docs/KONZEPT.md` (Kurzfassung), `docs/KONZEPT-LANG.md` (ausführlich). Aktuelles Arbeitsziel: `GOAL.md`.

## Das Kernversprechen

Doppelklick auf eine Datei, und nach unter 150 ms kann man tippen. Jede Entscheidung wird daran gemessen.

## Nicht-Ziele (hart, nicht verhandelbar)

Suni wird nie:

- eine IDE: kein Debugger, keine Build-Systeme, keine Projekt-Konfiguration
- ein KI-Editor: keine Agenten, kein Chat, keine KI-Vervollständigung
- ein Sprachserver-Host (LSP)
- eine Plattform mit Extension-Marktplatz
- ein Terminal- oder Browser-Ersatz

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
| Programmgröße (ohne Extensions) | < 20 MB |

Zahlen werden gemessen, nicht geschätzt. Behauptungen über Performance immer mit Messwert und Messmethode.

## Architektur-Regeln

- Cargo-Workspace. `crates/suni-core` ist reines Rust ohne GUI-, Fenster- oder Grafik-Abhängigkeiten. Es darf iced, winit, wgpu nicht kennen.
- `crates/suni-app` enthält Oberfläche (iced), Renderer-Wahl und Plattform-Code.
- Die Oberfläche fragt den Kern nur nach dem sichtbaren Ausschnitt. Nie den ganzen Text pro Frame anfassen.
- Rendering: GPU über wgpu, Software über tiny-skia (beides über iced). Unter Windows **nie Vulkan**, nur DirectX 12 (Vulkan-Instanz kostet dort mehrere hundert ms).
- Nichts Teures vor dem ersten Frame: kein Netzwerk, keine Plugins, kein Scannen von Ordnern, keine Fonts außer dem einen benötigten.

## Technik

Rust stable, Edition 2024. Bausteine (aktuelle Versionen beim Hinzufügen per `cargo search` prüfen):
iced, ropey, encoding_rs, memmap2. Später: tree-sitter, notify, regex.

Jede neue Abhängigkeit wird in `docs/DEPENDENCIES.md` mit Zweck und Größen-/Startzeit-Einfluss begründet. Im Zweifel keine Abhängigkeit.

Lizenzen: Suni selbst ist MIT. Abhängigkeiten nur mit freizügiger Lizenz (MIT, Apache-2.0, BSD-2/3-Clause, ISC, Zlib, BSL-1.0, Unicode-3.0, CC0-1.0, Unlicense; Schriften OFL-1.1), nie Copyleft (GPL, LGPL, AGPL, MPL, EUPL, CDDL) und nie ohne Lizenzangabe. Bei Wahlmöglichkeit gilt MIT. `cargo-deny` in der CI setzt das durch. Begründung: `docs/KONZEPT-LANG.md`, Abschnitt „Lizenzen der Abhängigkeiten“.

## Arbeitsweise

- Code, Bezeichner, Kommentare und Commit-Messages auf Englisch. Dokumentation unter `docs/` auf Deutsch.
- Vor jedem Commit: `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all`.
- Kern-Logik testgetrieben: erst Test, dann Implementierung.
- Kein `unsafe` ohne Kommentar, der die Notwendigkeit begründet.
- Kleine, thematische Commits. Nach jedem abgeschlossenen Zwischenziel aus `GOAL.md`: Checkbox dort abhaken und committen.
- Nicht raten bei APIs von iced/wgpu: Dokumentation bzw. Quellcode der verwendeten Version prüfen, die Versionen ändern sich häufig.
- Plattformen: entwickelt wird auf Windows. macOS und Linux werden über GitHub Actions geprüft.

## Was nur Tim prüfen kann

Gefühl beim Tippen und Scrollen, Optik, Verhalten in einer VM und über Remote Desktop. Dafür im Bericht konkrete Prüfschritte notieren statt Annahmen zu treffen.
