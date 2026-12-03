# GOAL: Phase 0 – Durchstich (Spike)

## Ziel

Beweisen oder widerlegen, dass Strax mit Rust + iced die Startzeit von **unter 150 ms bis zur editierbaren Datei** erreicht, mit GPU- und Software-Renderer, auf Windows, macOS und Linux.

Am Ende steht ein minimaler, aber echter Editor (öffnen, anzeigen, tippen, speichern) plus ein Messwerkzeug plus ein Bericht mit Zahlen und einer klaren Empfehlung.

Es geht **nicht** um Features. Alles außerhalb der Zwischenziele unten ist Scope-Erweiterung und wird nicht gebaut.

## Rahmen

- Regeln und Nicht-Ziele: `CLAUDE.md`. Hintergrund: `docs/KONZEPT.md`.
- Die Must-haves für v0.1 (`docs/KONZEPT-LANG.md`, Abschnitt „Must-have-Funktionen für Version 0.1“) werden im Spike **nicht** gebaut. Die Vorkehrungen, damit sie später keinen Umbau erzwingen, stehen als Kriterien in Z2–Z4.
- Die Zwischenziele werden **in Reihenfolge** abgearbeitet. Ein Zwischenziel gilt erst als erledigt, wenn alle Kriterien erfüllt und die Prüfbefehle grün sind.
- Nach jedem Zwischenziel: Checkbox hier abhaken, Abschnitt „Fortschritt“ unten ergänzen (2–3 Zeilen: was, Auffälligkeiten), committen.
- Bei einem Blocker (Bibliothek kann etwas nicht, Messung nicht möglich): maximal zwei Lösungsansätze probieren, dann im Abschnitt „Blocker“ dokumentieren und mit dem nächsten Zwischenziel weitermachen, sofern es nicht davon abhängt.

---

## Zwischenziele

### Z1 – Grundgerüst und CI

- [x] Cargo-Workspace mit `crates/strax-core` (Bibliothek) und `crates/strax-app` (Binary `strax`) sowie `xtask` (Hilfswerkzeuge, siehe Z5).
- [x] `strax-core` hat keine Abhängigkeit auf iced, winit oder wgpu (per Test oder CI-Check mit `cargo tree -p strax-core` absichern).
- [x] `.gitignore` (inkl. `target/`, `testdata/generated/`), `LICENSE` (MIT), `README.md` nur als Platzhalter (Name, ein Satz, Status, Lizenz). Die erste richtige Fassung folgt nach dem Spike, Anforderungen in `docs/KONZEPT-LANG.md`, Abschnitt „README und Auftritt auf GitHub“.
- [x] `docs/DEPENDENCIES.md` angelegt.
- [x] Lizenzprüfung mit `cargo-deny` in der CI; erlaubte Lizenzen wie in `CLAUDE.md` bzw. `docs/KONZEPT-LANG.md`, Abschnitt „Lizenzen der Abhängigkeiten“; `cargo-about` erzeugt die Lizenztexte für Releases.
- [x] GitHub-Actions-Workflow: Build, `fmt --check`, `clippy -D warnings`, Tests auf `windows-latest`, `macos-latest`, `ubuntu-latest`.
- [x] Release-Profil auf Startzeit und Größe getrimmt (z. B. `lto`, `codegen-units = 1`, `panic = "abort"`, `strip`), Wirkung kurz in `docs/DEPENDENCIES.md` notieren.

**Prüfen:** `cargo build --release && cargo test --all && cargo clippy --all-targets -- -D warnings`

### Z2 – Editor-Kern (`strax-core`)

- [x] `Document` auf Basis von `ropey`: laden, speichern, einfügen, löschen, Zeilenzugriff für einen sichtbaren Ausschnitt (`lines(start, count)`).
- [x] ropey mit `default-features = false, features = ["cr_lines", "simd"]`: Nur LF, CR und CRLF trennen Zeilen, nicht U+2028, U+0085 oder Seitenvorschub (Test).
- [x] Auswahlen als Liste (Anker, Cursor), auch wenn der Spike nur einen Cursor nutzt. Bearbeitungen sind Transaktionen über alle Auswahlen.
- [x] Encoding-Erkennung: UTF-8 (mit/ohne BOM), UTF-16 LE/BE mit BOM; Fallback Windows-1252. Gespeichert wird im ursprünglichen Encoding inkl. BOM. Das `Document` speichert die Herkunft (BOM, gültiges UTF-8, Rückfall).
- [x] Zeilenenden: LF, CRLF, CR erkennen; gemischte Zeilenenden bleiben beim Speichern **unverändert**, wenn nicht editiert.
- [x] Binärdatei-Erkennung (z. B. NUL-Bytes in den ersten 8 KB) mit eigenem Ergebnis statt Fehler/Absturz. UTF-16 ohne BOM (Null-Bytes nur an jeder zweiten Stelle) gilt nicht als binär.
- [x] Atomares Speichern: in temporäre Datei schreiben, dann umbenennen.
- [x] Große Dateien: Laden über `memmap2`, 100 MB in < 1 s bis `Document` bereit (Test mit generierter Datei, siehe Z5; darf vorerst als `#[ignore]`-Test laufen).
- [x] Undo/Redo für Einfügen/Löschen (einfacher Stack genügt); ein Eintrag speichert Transaktion und Auswahlen.

**Prüfen:** `cargo test -p strax-core` – Tests decken jeden Punkt oben ab, inklusive Round-Trip (laden → speichern → Bytes identisch) für jede Fixture.

### Z3 – Fenster und Anzeige (`strax-app`)

- [x] `strax <datei>` öffnet ein Fenster mit dem Dateiinhalt; ohne Argument ein leeres Dokument.
- [x] Eigenes Editor-Widget (nicht iceds `text_editor`), das **nur sichtbare Zeilen** layoutet und zeichnet. Monospace-Schrift, Zeilennummern.
- [x] Schriftgröße, Zeilenhöhe und Farben sind Laufzeitwerte aus einer Theme-Struktur, keine Konstanten (Vorbereitung für Zoom und Themes).
- [x] Vertikales Scrollen (Mausrad, Bild auf/ab), flüssig auch bei der 100-MB-Datei.
- [x] Ruhiges, modernes Standard-Theme (dunkel), keine Toolbar, keine Menüleiste im Spike.
- [x] Fenstertitel: Dateiname, `●` bei ungespeicherten Änderungen.

**Prüfen:** manuell starten mit den Fixtures aus Z5; Screenshot unter `docs/spike/` ablegen.

### Z4 – Bearbeiten

- [x] Cursor mit Pfeiltasten, Pos1/Ende, Strg+Pos1/Ende, Mausklick.
- [x] Zeichen eingeben (inkl. Umlaute und Emoji), Enter, Backspace, Entf, Tab.
- [x] Strg+S speichert (atomar, Encoding und Zeilenenden erhalten), Strg+Z/Strg+Y.
- [x] Cursor bleibt beim Tippen sichtbar (scrollt mit).
- [x] Das Widget schickt Befehle an den Kern (`insert_char`, `newline`, `backspace` …) und ändert den Text nicht selbst (Vorbereitung für Mehrfachcursor und automatisches Schließen).

**Prüfen:** Integrationstests für Tastatursequenz → erwarteter Dokumentinhalt, soweit ohne Fenster testbar (Eingabe-Logik von iced trennen). Manuell: Datei öffnen, ändern, speichern, mit Hex-Vergleich prüfen.

### Z5 – Renderer-Wahl und Messwerkzeug

- [x] Renderer wählbar: `--renderer auto|gpu|software` (Standard `auto`). Umsetzung über iceds Renderer-Mechanismus; vorher in der Doku/Quelle der verwendeten iced-Version prüfen, wie die Wahl zur Laufzeit erfolgt (z. B. Umgebungsvariable oder Compositor-Einstellung).
- [x] Unter Windows ist das wgpu-Backend fest auf DirectX 12 beschränkt (kein Vulkan, kein OpenGL). macOS: Metal. Linux: Vulkan, sonst OpenGL.
- [x] Beim Start wird geloggt (nur mit `--verbose`): aktiver Renderer, wgpu-Backend, Adaptername.
- [x] `strax --bench-startup <datei>`: misst intern und gibt eine Zeile JSON auf stdout aus, dann Programmende. Felder mindestens: `renderer`, `backend`, `t_main_ms` (Prozessstart → `main`), `t_window_ms`, `t_first_frame_ms` (erster präsentierter Frame mit Text), `t_editable_ms`, `rss_mb`. Prozessstartzeit über OS-API ermitteln (Windows `GetProcessTimes`, Linux `/proc/self/stat`, macOS `proc_pidinfo`), nicht erst ab `main`.
- [x] Messmethode für „erster Frame“ in `docs/spike/MESSMETHODE.md` beschreiben, inkl. Grenzen.
- [x] `cargo xtask gen-testdata`: erzeugt Fixtures unter `testdata/generated/`: 100 KB UTF-8, UTF-8 mit BOM, UTF-16 LE mit BOM, Windows-1252, gemischte Zeilenenden, Binärdatei, 100-MB-Logdatei, Datei mit sehr langer Zeile (1 MB).
- [x] `cargo xtask bench-startup [--renderer …] [--runs 20]`: startet die Release-Binary N-mal mit der 100-KB-Datei, sammelt die JSON-Zeilen, schreibt Median und p95 je Messgröße als Markdown-Tabelle nach `docs/spike/results-<os>-<renderer>.md`.

**Prüfen:** `cargo xtask gen-testdata && cargo xtask bench-startup --renderer software --runs 5` läuft lokal durch und erzeugt eine Ergebnisdatei.

### Z6 – Messen und Bericht

- [ ] Lokal (Windows-Entwicklungsrechner): `bench-startup` mit `gpu` und `software`, je 20 Läufe. Zusätzlich die 100-MB-Datei.
- [x] CI-Job `bench` (manuell auslösbar, `workflow_dispatch`) auf allen drei Betriebssystemen mit `software` (die Runner haben keine echte GPU); Ergebnisse als Artefakt.
- [ ] Größe der Release-Binary je Plattform notieren.
- [x] `docs/SPIKE-REPORT.md` mit:
  - Tabelle aller Messwerte gegen die Leistungsziele (erreicht / verfehlt / nicht gemessen)
  - Wo die Zeit hingeht (Aufschlüsselung der Startphasen)
  - Antwort auf: **Trägt iced?** **Braucht es den Start „erstes Bild per CPU, GPU übernimmt später“?** **Wie teuer ist DX12-Init unter Windows?** **Was kostet die Schriftsuche über das System vor dem ersten Bild?**
  - Empfehlung für Phase 1 und eine Liste offener Risiken
  - Konkrete Prüfanleitung für Tim: Messung auf macOS/Linux-Hardware, in einer VM (Hyper-V/VirtualBox) und über RDP, jeweils mit genauen Befehlen

**Prüfen:** Bericht existiert, jede Zahl darin stammt aus einer Ergebnisdatei unter `docs/spike/`.

---

## Ausdrücklich nicht im Spike

Tabs, mehrere Fenster, Single-Instance, Statusleiste, Syntaxhervorhebung, Suchen/Ersetzen, Mehrfachcursor, automatisches Schließen von Klammern und Tags, unsichtbare Zeichen, Umwandeln von Zeilenenden und Zeichensatz, Dateivergleich, Schrift-Zoom, Dateibaum, Einstellungsdatei, Themes-Auswahl, Extensions, Git, Hex, SSH, Installer, Icons, CPU→GPU-Übergabe zur Laufzeit (erst entscheiden, wenn Z6 sagt, dass sie nötig ist).

## Fertig, wenn

Alle Checkboxen Z1–Z6 abgehakt (oder als Blocker dokumentiert), CI grün, `docs/SPIKE-REPORT.md` vorhanden.

---

## Fortschritt

**Z1 (3. Dezember 2026):** Workspace mit `strax-core`, `strax-app` (Binary `strax`), `xtask` und zusätzlich `strax-testdata` (gemeinsame Fixtures für Kern-Tests und `gen-testdata`). `cargo xtask check-core-deps` prüft, dass der Kern weder iced noch winit, wgpu, tiny-skia, softbuffer oder cosmic-text kennt. CI-Workflow `.github/workflows/ci.yml` (fmt, clippy, Tests, Release-Build, Binärgröße) und Lizenzprüfung mit `cargo-deny` (`deny.toml`, lokal: „licenses ok, bans ok, sources ok“); `about.toml`/`about.hbs` erzeugen `THIRD-PARTY-LICENSES.html`. Release-Profil: 21,3 MB → 9,8 MB (Platzhalter-Fenster). Auffällig: Der Programmname steht in `crates/strax-app/Cargo.toml` (`[[bin]]`), weil Cargo `[[bin]]` im virtuellen Workspace-Manifest nicht erlaubt. Die CI ist geschrieben, aber noch nie auf GitHub gelaufen (noch kein Repository).

**Z2 (3. Dezember 2026):** `strax-core` mit `Document` (ropey ohne `unicode_lines`), Zeichensatz-Erkennung mit Herkunft (BOM, gültiges UTF-8, UTF-16-Muster, Rückfall Windows-1252), Binärerkennung, Zeilenende-Statistik, Auswahlliste mit Transaktionen über alle Auswahlen, Undo/Redo (gruppiert Tippen wortweise und Löschen), atomares Speichern (Rechte und Symlinks bleiben erhalten, nicht darstellbare Zeichen werden abgelehnt statt ersetzt). 35 Tests, darunter Round-Trip aller Fixtures. 100-MB-Logdatei: 203 ms bis `Document` bereit (Release, Linux, `cargo test --release -p strax-core -- --ignored`). Auffällig: Cursorbewegung läuft über Graphem-Cluster (unicode-segmentation, steckt über cosmic-text ohnehin im Programm).

**Z3 (3. Dezember 2026):** `strax [datei]` öffnet ein Fenster; Datei und Schriftsuche laufen in eigenen Threads, während der Hauptthread Fenster und Renderer anlegt. Eigenes Widget (`crates/strax-app/src/editor.rs`) holt nur die sichtbaren Zeilen, formt davon nur ein Fenster von Zellen (eine 1-MB-Zeile kostet so viel wie eine kurze) und hält geformte Zeilen zwischen Frames vor. Tabs werden zu Leerzeichen bis zum Tab-Stopp, Steuerzeichen als Symbole (`display.rs`, 6 Tests). Theme-Struktur mit den dunklen Farben und Maßen aus `docs/DESIGN.md` (15,5 px / 29 px, Zeilennummern rechtsbündig, aktuelle Zeile, 2-px-Cursor). Nicht vorhandene Datei: leeres Dokument mit diesem Pfad (`Document::new_file`, Test). Binärdatei oder Lesefehler: Hinweiszeile statt Absturz. Messung Scrollen in der 100-MB-Datei (1 023 828 Zeilen, Release, Linux, `cargo test --release -p strax-app --bin strax -- --ignored --nocapture`): CPU-Arbeit je Frame beim zeilenweisen Scrollen Median 41 µs, p95 45 µs; beim Springen (alle Zeilen neu geformt) Median 0,54 ms, p95 0,57 ms; Präsentieren nicht enthalten. Screenshots: `docs/spike/z3-fenster.png`, `docs/spike/z3-log-100mb.png` (Linux, XWayland). Auffällig: Japanisch/Koreanisch erscheinen hier als Kästchen, weil auf diesem Rechner keine CJK-Schrift installiert ist (`fc-list :lang=ja` leer). GNOME lässt synthetische Eingaben nicht ans Fenster; das Scrollgefühl muss Tim von Hand prüfen. Schrift: erste installierte aus JetBrains Mono, dann Systemschrift je Plattform (nichts mitgeliefert).

**Z4 (3. Dezember 2026):** Tastenbelegung ohne iced in `crates/strax-app/src/keymap.rs` (Taste → `Action`: Befehl an den Kern oder Speichern); das Widget übersetzt nur iced-Ereignisse und ändert den Text nie selbst. Kürzel über den lateinischen Buchstaben der Taste (funktioniert auch mit kyrillischer Belegung), AltGr tippt weiter, Strg+Z/Y und Strg+Umschalt+Z, Eingabemethode (IME-Commit und Vorschau). Mausklick und Ziehen setzen bzw. erweitern die Auswahl, Auswahlen werden gezeichnet, die Ansicht folgt dem Cursor auch seitwärts (1-MB-Zeile). 10 Integrationstests Tastenfolge → Dokument (`crates/strax-app/tests/keys.rs`). Ende-zu-Ende im echten Programm (Software-Renderer auf Xvfb, `docs/spike/e2e-xvfb.py`): Umlaute, Emoji, Enter, Rücktaste, Entf, Strg+Ende, Undo/Redo, Mausklick, Ende in der 1-MB-Zeile, Strg+S; gespeicherte Bytes stimmen in allen 5 Fällen genau (UTF-8, Windows-1252 mit CRLF, UTF-16 LE mit BOM), Titel zeigt `●` und nach dem Speichern nicht mehr. Auffällig: iced 0.14 vergleicht Absätze ohne ihren Text, deshalb hat tiny-skias Schadensverfolgung nach dem Scrollen Zeilen gleicher Breite nicht neu gezeichnet (Zeilennummern 98 → 100). Umgangen mit einer eindeutigen Begrenzungshöhe je Absatz (`unique_height` in `editor.rs`); sollte an iced gemeldet werden. Speichern läuft im Spike synchron im UI-Thread; ein neues Dokument ohne Pfad kann mangels Dialog nicht gespeichert werden (Hinweiszeile).

**Z5 (3. Dezember 2026):** `--renderer auto|gpu|software` setzt iceds `ICED_BACKEND` (in iced 0.14 geprüft: `wgpu` streng, `tiny-skia` Software, nicht gesetzt = wgpu, sonst tiny-skia); welcher Renderer wirklich zeichnet, liest das Widget aus dem Renderer-Typ. wgpu-Backend: Windows fest DirectX 12, macOS Metal, Linux **nur Vulkan**. Abweichung vom Ziel „sonst OpenGL“: Mit `vulkan,gl` legt wgpu bei jedem Start beide Instanzen an, auch wenn Vulkan läuft. Gemessen (Linux, RX 480, `log-100k.log`, je 20 Läufe, in Z6 wiederholt): Fenster Median 66,5 statt 131,8 ms, erster Frame 88,6 statt 168,8 ms, RSS 82,1 statt 108,4 MiB (`docs/spike/results-linux-gpu-log-100k.md`, `…-vulkan-gl.md`). Ohne Vulkan weicht `auto` auf Software aus, OpenGL gibt es mit `WGPU_BACKEND=gl`. `WGPU_POWER_PREF=low` als Vorgabe. `--verbose` nennt Renderer, Backend und Adapter (aus iceds Log-Meldung) und die Startzeiten. `--bench-startup` misst ab Prozessstart über die OS-APIs (Linux mit Zeitstempel von xtask, weil `/proc` nur 10 ms auflöst); „präsentiert“ = nächstes `RedrawRequested` nach dem ersten Frame mit Text, Methode und Grenzen in `docs/spike/MESSMETHODE.md`. `bench-startup` kann zusätzlich `--file`, `--label`, `--no-build`; `gen-testdata` schreibt außerdem `log-100k.log` (reines ASCII). Windows- und macOS-Code nur per `cargo clippy --target x86_64-pc-windows-gnu` bzw. `aarch64-apple-darwin` geprüft, nicht ausgeführt. Prüfung `cargo xtask gen-testdata && cargo xtask bench-startup --renderer software --runs 5`: läuft durch, `docs/spike/results-linux-software.md`. Auffällig: Mit der Standard-Datei `utf8-100k.txt` (viele Schriften, darunter CJK ohne installierte Schrift) braucht der erste Frame mit Text Median 188,7 ms, das Ziel 150 ms ist verfehlt; die Zeit geht zwischen „Dokument da“ (33 ms) und „erster Frame gezeichnet“ (168 ms) ins Formen der sichtbaren Zeilen mit vielen Schriftsystemen samt Suche nach Ersatzschriften (bei reinem ASCII sind es 10–15 ms). Außerdem wartet das längst geladene Dokument, bis Fenster und Renderer fertig sind (`t_loaded_ms` = `t_window_ms`). Beides untersucht Z6.

**Z6 (3. Dezember 2026):** Gemessen auf dem Linux-Rechner statt auf Windows (kein Windows-Rechner in dieser Sitzung), alles wiederholbar mit `sh docs/spike/bench-linux.sh`: `gpu` und `software` mit je 20 Läufen auf `utf8-100k.txt`, `log-100k.log` (ASCII) und der 100-MB-Datei, dazu je Schriftsystem (`scripts-*.txt`), Kaltstart-Näherung (`--before` mit `docs/spike/evict-cache.py`) und ein Versuch nur mit der Editorschrift (`FONTCONFIG_FILE`, `docs/spike/only-editor-font.sh`); 18 Ergebnisdateien plus `results-linux-scroll.md`. Workflow `.github/workflows/bench.yml` (manuell, Software auf allen drei Systemen, GPU-Versuch auf Windows/macOS, Ergebnisse als Artefakt), nie gelaufen. Binärgröße Linux 10 582 264 Bytes. Bericht `docs/SPIKE-REPORT.md`. Wichtigste Ergebnisse: ASCII warm editierbar nach 69,1 ms (Software) bzw. 88,6 ms (Vulkan); iced liest beim Start alle Systemschriften ein (warm 21 ms, kalt 381 ms) und cosmic-text sucht Ersatzschriften je Zeile neu (~30 ms je Zeile mit CJK ohne CJK-Schrift), deshalb kalt 411 ms und mit `utf8-100k.txt` 192 ms. Nur mit der Editorschrift: 43,5 ms warm, 65,5 ms kalt (Software). Vulkan braucht 58 MB mehr Speicher und verfehlt das RAM-Ziel. Empfehlung: Editorschrift mitliefern, iced_graphics patchen (keine Systemschriften vor dem ersten Frame), Software als Standard unter Linux, keine CPU→GPU-Übergabe. Offen: Windows (DX12), macOS, CI – siehe Blocker.

## Blocker

- **Windows-Messung fehlt** (Z6, „Lokal (Windows-Entwicklungsrechner)“): In dieser Sitzung gab es nur einen Linux-Rechner. Ersatzweise ist dort alles gemessen; die Frage „Wie teuer ist DX12-Init?“ bleibt offen. Lösung: Tim misst nach `docs/SPIKE-REPORT.md`, Prüfanleitung A.
- **CI nie gelaufen** (Z1, Z6, „Fertig, wenn … CI grün“): Es gibt noch kein GitHub-Repository. Die Workflows `ci.yml` und `bench.yml` sind geschrieben, Windows- und macOS-Code nur per `cargo clippy --target …` geprüft. Lösung: Repository anlegen, pushen, „Bench“ von Hand starten (Prüfanleitung F).
- **Binärgröße nur für Linux** (Z6): Windows und macOS folgen aus dem CI-Lauf bzw. Tims Messung (Zeile „Programm“ in jeder Ergebnisdatei).
