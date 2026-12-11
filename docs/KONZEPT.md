# Strax – Konzept (Kurzfassung)

Stand: 5. Dezember 2026. Ausführliche Fassung: `docs/KONZEPT-LANG.md`.

## Vision

Ein Texteditor, der beim Öffnen einer Datei sofort da ist, modern aussieht und auf Windows, macOS und Linux läuft. Schlank wie Notepad++, aber zeitgemäß. Open Source (MIT), kostenlos.

**Strax ist:** ein Werkzeug zum schnellen Ansehen und Bearbeiten einzelner Dateien und kleiner Ordner; schlicht und ruhig in der Optik, bedient über ein Menüband (Design: `docs/DESIGN.md`); erweiterbar durch wenige, eng begrenzte Extensions (Hex). Git und SSH sind eingebaut und nutzen `git` und `sftp` des Systems (9. Dezember 2026).

**Strax wird nie:** IDE, KI-Editor, LSP-Host, Plattform mit Marktplatz.

## Leistungsziele

| Messgröße | Ziel | Gemessen auf |
| --- | --- | --- |
| Kaltstart bis Datei editierbar | < 150 ms | aktueller Laptop, SSD, Datei 100 KB |
| Datei öffnen bei laufender Instanz | < 50 ms | wie oben |
| Tastendruck bis Zeichen sichtbar | < 8 ms (GPU), < 16 ms (Software) | 60-Hz-Bildschirm |
| RAM im Leerlauf | < 60 MB | eine Datei offen |
| 100-MB-Datei öffnen | < 1 s bis erste Ansicht | Logdatei |
| 1-GB-Datei | öffnet, scrollt flüssig, stufenweises Laden | Logdatei |
| Programmgröße | < 30 MB | ohne Extensions |

**Windows:** erreichbar, wenn das erste Bild nicht auf langsame Grafik-Initialisierung wartet. In einem iced-Issue kostete allein die Vulkan-Instanz unter Windows rund 500–600 ms. Deshalb unter Windows nur DirectX 12. Defender/SmartScreen bremsen unsignierte Programme beim ersten Start; vor 1.0 Code-Signierung klären.

**Linux:** Ziele gelten für native Pakete. AppImage (FUSE-Mount) und Flatpak (Sandbox-Aufbau bei jedem Aufruf) kosten zusätzlich und werden separat gemessen. Snap wird nicht angeboten.

## Rendering: CPU oder GPU

- **Software (CPU, tiny-skia):** funktioniert überall, kein Treiber, keine Startverzögerung. Gut für VMs, Remote Desktop, alte Treiber, kurze Blicke in eine Datei.
- **GPU (wgpu):** Glyphen-Atlas auf der Grafikkarte, Tippen und Scrollen fast kostenlos, auch bei 4K/120 Hz. Kostet beim Start Treiber- und Shader-Initialisierung (unter Linux mit Vulkan gemessen: warm rund 45 ms, kalt rund 80 ms mehr als Software).
- **Ergebnis des Spikes:** keine Übergabe von CPU zu GPU während des Laufs, iced kann das nicht. `auto` startet unter Linux mit Software, unter Windows und macOS mit DirectX 12 bzw. Metal und fällt sonst auf Software zurück. Für Windows und macOS entscheidet die noch ausstehende Messung (`docs/SPIKE-REPORT.md`).
- **Einstellung:** `renderer = auto | gpu | software`, Standard `auto`.

## Remote und VMs

1. **Strax läuft in VM / über RDP/VNC:** Erkennung emulierter GPUs (llvmpipe, WARP) und Remote-Sitzungen → Software-Renderer; nur geänderte Bereiche neu zeichnen (Damage Tracking); Remote-Modus ohne Animationen, ohne weiches Scrollen, ohne Cursor-Blinken.
2. **Dateien auf einem Server:** optional über SSH/SFTP (`strax ssh://server/pfad`), nutzt `~/.ssh/config`; gebaut mit dem `sftp` von OpenSSH statt als Extension. Kein Server-Agent wie bei VS Code/Zed. WSL-Pfade sind normale Pfade.

## Technik-Stack

| Baustein | Wahl |
| --- | --- |
| Sprache | Rust |
| Fenster/Eingabe | winit (über iced) |
| Oberfläche | iced (wgpu + tiny-skia) |
| Textlayout/Fonts | cosmic-text (über iced) |
| Textspeicher | ropey |
| Große Dateien | memmap2 |
| Syntax | tree-sitter |
| Suche | regex, grep-searcher |
| Encodings | encoding_rs |
| Zeichensatz-Erkennung | chardetng |
| Dateivergleich | eigene Implementierung (Myers) |
| Einstellungen, Themes | toml + serde |
| Konfigordner | etcetera (nicht `dirs`: bringt MPL-2.0 mit) |
| Dateibeobachtung | notify |
| Git | `git` des Systems (geplant war gix als Extension) |
| SSH | `sftp` von OpenSSH (geplant war russh als Extension) |
| Extensions | WebAssembly mit wasmtime und Winch |

Verworfen: Java/JavaFX (JVM-Start), Electron/Tauri (Browser im Hintergrund), GPUI (kein Software-Fallback). Risiko: iced vor 1.0 → Kern kennt iced nicht.

## Lizenzen

Strax selbst: MIT, ohne Ausnahme. Abhängigkeiten (geprüft am 3. Dezember 2026, `cargo metadata` über den Phase-1-Stack): 289 Crates im Programm, 259 davon MIT oder MIT wählbar, 30 nicht. Die 30 sind alle freizügig (Apache-2.0, BSD, ISC, Zlib, BSL-1.0, CC0), keine ist Copyleft. Unvermeidbar mit iced: winit (Apache-2.0), tiny-skia (BSD-3-Clause). Diff-Bibliotheken (imara-diff, similar) nur Apache-2.0 → Diff selbst bauen.

**Entschieden (3. Dezember 2026):** Strax MIT, Abhängigkeiten nur freizügig, kein Copyleft, bei Wahl immer MIT; `cargo-deny` in der CI setzt das durch, `cargo-about` legt jedem Release die Lizenztexte bei. Details: `docs/KONZEPT-LANG.md`, Abschnitt „Lizenzen der Abhängigkeiten“.

## Must-haves für v0.1

Verhalten und Akzeptanzkriterien je Funktion: `docs/KONZEPT-LANG.md`, Abschnitt „Must-have-Funktionen für Version 0.1“. Keine davon kostet Startzeit, keine braucht einen Sprachserver.

- **Unsichtbare Zeichen:** Leerraum und Zeilenenden (`LF`/`CRLF`/`CR`) per Umschalter; Steuerzeichen, Nullbreite- und Bidi-Zeichen immer sichtbar.
- **Zeilenenden:** Anzeige in der Statusleiste (auch „Gemischt“), Umwandeln als ein Undo-Schritt, eingefügter Text wird angepasst.
- **Zeichensatz:** Erkennung BOM → UTF-8 → UTF-16 ohne BOM → chardetng; geratene Ergebnisse gekennzeichnet; getrennt „Neu öffnen mit …“ und „Speichern mit …“; nichts wird still ersetzt.
- **Zwei Dateien vergleichen:** nebeneinander, synchron, live editierbar, zeichengenau, Blöcke übernehmen; Zeilenenden und Zeichensatz zählen nicht als Textunterschied.
- **Tabs:** wahlweise oben, links oder rechts; Sitzung bleibt erhalten, beim Start wird nur der aktive Tab geladen.
- **Schrift-Zoom:** Strg+Plus/Minus/0 und Strg+Mausrad, für alle Tabs.
- **Themes:** TOML-Dateien mit Farben, Schriften, Cursor; `extends`; live neu geladen; drei eingebaut (Farbwerte in `docs/DESIGN.md`).
- **Mehrfachcursor wie VS Code:** Alt+Klick, Strg+D, Strg+Umschalt+L, Spaltenauswahl; Kopieren/Einfügen verteilt auf die Cursor.
- **Automatisches Schließen:** Klammern und Anführungszeichen mit Überschreiben; XML/HTML: `<` → `<|>`, `<head>` → `<head>|</head>`, `</` vervollständigt, verknüpftes Umbenennen; Regeln je Format als Daten.

Vorkehrungen schon im Spike: Auswahlliste statt Einzelcursor, Eingabe als Befehle an den Kern, ropey nur mit LF/CR/CRLF als Zeilenumbruch, Zeichensatz mit Herkunft, UTF-16 ohne BOM ist nicht binär, Schriftgröße und Farben als Laufzeitwerte.

## README

Anforderungen stehen in `docs/KONZEPT-LANG.md`, Abschnitt „README und Auftritt auf GitHub“: englisch, professioneller Auftritt, nur gemessene Zahlen, Nicht-Ziele offen genannt.

## Architektur

Vier Schichten:

1. **Oberfläche (iced):** Fenster, Menüband, Tabs, Dateibaum, Editor-Widget, Themes, Eingabe.
2. **Renderer:** auto-Wahl beim Start, GPU (wgpu) oder Software (tiny-skia), zeichnet nur Änderungen.
3. **Editor-Kern:** Textspeicher, Undo/Redo, Mehrfachcursor, Syntax, Suche, Encodings. Ohne GUI-Abhängigkeiten, einzeln testbar.
   **Extension-Host:** WebAssembly, abgeschottet, lädt erst bei Bedarf, nur über enge API.
4. **Plattform:** Dateisystem, memmap, Dateibeobachtung, Single-Instance, Einstellungen.

Die Oberfläche fragt den Kern nur nach dem sichtbaren Ausschnitt.

**Single-Instance:** Ein zweiter Aufruf schickt nur den Pfad an die laufende Instanz (Ziel < 50 ms).

**Extensions dürfen:** Seitenpanel anlegen, Randmarkierungen setzen, alternative Ansicht liefern (Hex), Dateiquelle anmelden (`ssh://`).
**Extensions dürfen nicht:** beim Start laufen, das Tippen blockieren, selbst zeichnen, ohne Freigabe auf Netzwerk/Dateien zugreifen.

**Warum WebAssembly:** eine Datei für alle Plattformen und Architekturen, Abschottung, Absturzsicherheit, technisch erzwungene API-Grenze, freie Sprachwahl. Preis: etwas langsamer, größere Laufzeit. wasmi (Interpreter, klein) vs. wasmtime (JIT, schnell, groß).

## Roadmap

- **Phase 0 – Spike:** Fenster, Datei laden, anzeigen, tippen, speichern; beide Renderer; Startzeit auf allen Systemen und in VM messen. → `docs/spike/GOAL-SPIKE.md`, Bericht `docs/SPIKE-REPORT.md`
- **Phase 1 – v0.1 (täglich nutzbar):** die Must-haves oben; Oberfläche nach `docs/DESIGN.md` (Menüband, Datei-Menü, Tabs oben/links/rechts); dazu mehrere Fenster, Single-Instance; tree-sitter für 20 Sprachen; Suchen/Ersetzen mit Regex; Undo/Redo, Absturz-Wiederherstellung; Ordner öffnen, Dateibaum, Schnellöffnen; Einstellungen als TOML; erste Fassung der README.
- **Phase 2 – v0.2:** Extension-API; Git (Diff nutzt die Vergleichsansicht); Hex-Ansicht/-Bearbeitung; SSH/SFTP.
- **Phase 3 – v1.0:** Dateien > 1 GB, lange Zeilen; IME; Barrierefreiheit; Installer (winget, Homebrew, Flatpak, AUR); Updates (abschaltbar).

## Entscheidungen

- Lizenz: MIT; Abhängigkeiten nur freizügig, kein Copyleft (siehe „Lizenzen“)
- Hosting: GitHub
- Design (Themes, Icons, Logo): Claude Design
- Design-Richtung (3. Dezember 2026): Entwurf D „Fokus + Menüband“ – ruhige Optik, Menüband statt Menüleiste, Tabs oben/links/rechts, keine Dateiliste neben den Tabs. Festgelegt in `docs/DESIGN.md`
- Name: Strax (3. Dezember 2026; vorher Arbeitstitel „Suni“)
- Umfang des nächsten Ziels (3. Dezember 2026): Phase 1 (v0.1) komplett, Plan in `GOAL.md`
- Dateibaum (3. Dezember 2026): eigene Spalte, standardmäßig geschlossen, getrennt von der Tab-Spalte
- Menüband-Kandidaten (3. Dezember 2026): alle freigegeben (Zeilen, Kommentare, Text-Werkzeuge, Umwandeln, In Dateien suchen, Makros)
- Zeilenumbruch und abschaltbare Zeilennummern (3. Dezember 2026): nicht freigegeben, entfallen; den Zeilenumbruch hat Tim am 11. Dezember 2026 doch beauftragt (M27)
- Schrift (3. Dezember 2026): JetBrains Mono (OFL-1.1) wird mitgeliefert; vor dem ersten Bild werden keine Systemschriften durchsucht (Patch an iced_graphics), Begründung in `docs/SPIKE-REPORT.md`
- Terminal (5. Dezember 2026): kein Nicht-Ziel mehr; für Entwickler sinnvoll, darf keine Startzeit kosten. Umgesetzt mit M17 als Terminal je Tab, nativ (Begründung in `GOAL.md`)
- Wasm-Laufzeit (5. Dezember 2026): wasmtime mit Winch, wie für die Grammatiken
- Git und SSH (9. Dezember 2026): in der App mit `git` und `sftp` des Systems statt als Extensions mit gix und russh: null Bytes, die ganze SSH-Konfiguration des Nutzers, Sicherheitsupdates mit dem System. Begründung in `GOAL.md` (M21, M22) und `docs/KONZEPT-LANG.md`
- Titelleiste (4. Dezember 2026): eigene; die Kopfzeile mit den Menüband-Reitern ist die Titelleiste, unter macOS mit der Ampel des Systems. Grenzen in `docs/DESIGN.md`, „Eigene Titelleiste“

## Offen

- Startzeit und GPU-Start (DirectX 12, Metal) unter Windows und macOS: noch nicht gemessen, Anleitung in `docs/SPIKE-REPORT.md`, „Prüfanleitung für Tim“

Beantwortet hat der Spike (`docs/SPIKE-REPORT.md`): iced trägt die 150 ms unter Linux, eine Übergabe von CPU zu GPU entfällt, vor dem ersten Bild wird nur die Editorschrift geladen.
