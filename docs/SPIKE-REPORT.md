# Spike-Bericht

Stand: 3. Dezember 2026. Ziel und Aufgaben: `docs/spike/GOAL-SPIKE.md`. Messmethode: `docs/spike/MESSMETHODE.md`. Jede Zahl unten stammt aus einer Ergebnisdatei unter `docs/spike/` (Dateiname jeweils in der Quelle-Spalte, ohne den Vorsatz `results-linux-`). Alle Zeiten sind Mediane in Millisekunden ab Prozessstart, p95 dahinter, wenn angegeben.

## Kurzfassung

- **Gemessen wurde nur unter Linux.** In dieser Sitzung stand kein Windows-Rechner zur Verfügung, und die CI ist mangels GitHub-Repository nie gelaufen. Die Windows-Fragen (DirectX 12) sind deshalb offen (siehe „Blocker“ in `docs/spike/GOAL-SPIKE.md`).
- **iced trägt**, wenn Phase 1 zwei Dinge ändert: Vor dem ersten Bild darf nur die Editorschrift geladen werden, und Ersatzschriften für fehlende Zeichen müssen anders gefunden werden. Ohne Schriftsuche ist eine reine ASCII-Datei nach 43,5 ms (warm) bzw. 65,5 ms (kalt) editierbar (Software-Renderer).
- **Die Schriftsuche ist der größte Posten.** iced liest beim Start alle Systemschriften ein: warm 21 ms, kalt 381 ms. Dazu kommt beim ersten Zeichnen die Suche nach Ersatzschriften, wenn die Editorschrift Zeichen nicht hat: hier rund 30 ms je sichtbarer Zeile (Japanisch/Koreanisch ohne installierte CJK-Schrift).
- **Software ist unter Linux schneller am Start und viel sparsamer** als Vulkan: erster Frame 43,5 statt 88,0 ms (warm, nur Editorschrift), Arbeitsspeicher 24 statt 82 MB. Mit Vulkan ist das RAM-Ziel von 60 MB verfehlt.
- **100-MB-Datei:** erste Ansicht nach 278 ms (Ziel < 1 s), Scrollen kostet je Frame 41 µs CPU-Arbeit im Widget.

## Messumgebung

| Angabe | Wert |
| --- | --- |
| Rechner | AMD Ryzen 7 5800X (16 Threads), AMD Radeon RX 480 (Mesa RADV, Vulkan), NVMe-SSD |
| System | Arch Linux, Kernel 7.3.6, GNOME auf Wayland |
| Schriften | JetBrains Mono installiert, keine CJK-Schrift; 2888 Schriftdateien (`find /usr/share/fonts ~/.local/share/fonts` nach Endung) |
| Programm | Release-Build, Commit b250f38, 10 582 264 Bytes |
| Läufe | 20 je Messung (Schriftsystem-Vergleich und Kaltstarts: 10) |
| Warm / kalt | warm: alles im Dateicache; kalt: vor jedem Lauf Programm, Datei, Schriften und Bibliotheken aus dem Seitencache geworfen (`docs/spike/evict-cache.py`, Näherung ohne Neustart) |

Alle Messungen wiederholt `sh docs/spike/bench-linux.sh`.

## Leistungsziele

| Ziel | Vorgabe | Gemessen (Linux) | Bewertung | Quelle |
| --- | --- | --- | --- | --- |
| Kaltstart bis editierbar, 100 KB | < 150 ms | **ASCII, warm:** Software 69,1 (p95 76,5), GPU 88,6 (p95 149,1) | erreicht | `software-log-100k`, `gpu-log-100k` |
| | | **viele Schriftsysteme (`utf8-100k.txt`), warm:** Software 191,9 (p95 285,4), GPU 217,6 (p95 221,7) | verfehlt (Ersatzschriften) | `software`, `gpu` |
| | | **ASCII, kalt:** Software 411,4 (p95 621,4), GPU 405,2 (p95 423,5) | verfehlt (Schriftsuche) | `software-log-100k-kalt`, `gpu-log-100k-kalt` |
| | | **viele Schriftsysteme, kalt:** Software 721,9 | verfehlt | `software-kalt` |
| | | **Versuch nur Editorschrift, ASCII:** warm Software 43,5 (p95 58,8), GPU 88,0 (p95 107,2); kalt Software 65,5 (p95 78,3), GPU 145,6 (p95 172,0) | erreichbar; GPU kalt nur knapp, p95 verfehlt | `…-nur-editorschrift`, `…-kalt-nur-editorschrift` |
| Datei öffnen bei laufender Instanz | < 50 ms | – | nicht gemessen (keine Single-Instance im Spike) | – |
| Tastendruck bis Zeichen sichtbar | < 8 ms (GPU), < 16 ms (Software) | – | nicht gemessen; gemessen ist nur die CPU-Arbeit des Widgets beim Scrollen (41,2 µs je Zeile, p95 46,2 µs) | `scroll` |
| RAM, eine Datei offen | < 60 MB | Software 24,1 (ASCII) bzw. 109,4 (viele Schriftsysteme); GPU 82,1 bzw. 167,2 | Software erreicht, solange keine Ersatzschriften nötig sind; GPU verfehlt | `software-log-100k`, `software`, `gpu-log-100k`, `gpu` |
| 100-MB-Datei bis erste Ansicht | < 1 s | Software 278,4 (p95 291,4), GPU 277,2 (p95 299,0) | erreicht | `software-log-100mb`, `gpu-log-100mb` |
| Programmgröße | < 30 MB | Linux x86_64: 10 582 264 Bytes | erreicht (Linux); Windows und macOS nicht gemessen | Kopf jeder Ergebnisdatei |

RAM ist der Wert direkt nach dem ersten Frame, nicht nach längerem Leerlauf.

## Wo die Zeit hingeht

Startphasen für die ASCII-Datei mit 100 KB (`log-100k.log`). Datei und Schriften laufen in eigenen Threads, der Hauptthread legt währenddessen Fenster und Renderer an.

| Phase | Software warm | GPU warm | Software kalt | GPU kalt |
| --- | ---: | ---: | ---: | ---: |
| Prozessstart → `main` (`t_main_ms`) | 1,5 | 1,5 | 15,5 | 15,8 |
| Datei geladen (Thread, `t_document_ms`) | 2,0 | 2,0 | 16,5 | 16,7 |
| Schriftdatenbank fertig (Thread, `t_fonts_ms`) | 23,1 | 22,9 | 395,6 | 395,5 |
| Fenster und Renderer, erstes Neuzeichnen (`t_first_redraw_ms`) | 29,4 | 64,7 | 45,0 | 92,9 |
| Dokument in der Oberfläche (`t_loaded_ms`) | 32,3 | 66,5 | 395,6 | 395,5 |
| erster Frame mit Text gezeichnet (`t_first_draw_ms`) | 43,0 | 76,3 | 396,8 | 396,7 |
| erster Frame präsentiert = editierbar (`t_first_frame_ms`) | 69,1 | 88,6 | 411,4 | 405,2 |

Quellen: `software-log-100k`, `gpu-log-100k`, `software-log-100k-kalt`, `gpu-log-100k-kalt`.

Beobachtungen:

1. **Warm** bestimmt der Renderer den Takt: Software braucht bis zum ersten Neuzeichnen 29,4 ms, Vulkan 64,7 ms. Die Schriftsuche (21,4 ms Dauer) läuft parallel und ist fertig, bevor das Fenster steht.
2. **Kalt** bestimmt die Schriftsuche den Takt: Sie dauert 381,2 ms (Software-Lauf), alles andere wartet darauf. Der Renderer ist längst fertig.
3. Iced legt den Renderer blockierend im Hauptthread an (`runtime.block_on(create_compositor)` in iced_winit 0.14.1). Nachrichten der Threads verarbeitet es erst danach, deshalb ist `t_loaded_ms` warm gleich dem Fenster-Zeitpunkt, obwohl die Datei nach 2 ms bereit liegt.
4. Vom ersten gezeichneten bis zum präsentierten Frame vergehen unter GNOME/Wayland 12,3 ms (GPU) bzw. 26,1 ms (Software). Dazu gehört das Warten auf den Compositor.
5. Bei der 100-MB-Datei bestimmt das Laden den Takt (`open_ms` 255,7, Software), das Fenster ist nach 54,6 ms da. Der Hauptthread zeichnet den ersten Frame 1,5 ms nach Ankunft des Dokuments.

## Antworten auf die Spike-Fragen

### Trägt iced?

Ja, unter Bedingungen. Positiv:

- Der Rahmen ist schnell genug: Prozessstart bis `main` 1,5 ms, Fenster mit Software-Renderer nach 29,4 ms (warm). Ohne Schriftsuche ist der erste Frame nach 43,5 ms (warm) bzw. 65,5 ms (kalt) präsentiert, weit unter 150 ms (`software-log-100k-nur-editorschrift`, `software-log-100k-kalt-nur-editorschrift`).
- Ein eigenes Widget, das nur sichtbare Zeilen holt und formt, funktioniert mit iceds `advanced`-Schnittstelle: 1 023 828 Zeilen, zeilenweises Scrollen 41,2 µs, Sprünge 544 µs CPU-Arbeit je Frame (`scroll`).
- Beide Renderer laufen aus einer Binary, die Wahl zur Laufzeit geht über `ICED_BACKEND`.

Bedingungen und Probleme:

1. **Systemschriften fest eingebaut:** `iced_graphics::text::font_system()` erzeugt cosmic-texts `FontSystem::new_with_fonts`, und das ruft immer `load_system_fonts()` auf (geprüft in iced_graphics 0.14.0 und cosmic-text 0.15.0). Es gibt keine Einstellung dafür. Abhilfe braucht einen kleinen Patch an iced_graphics (`[patch.crates-io]`) oder eine neue Schnittstelle upstream.
2. **Ersatzschriften teuer:** Fehlt der Editorschrift ein Zeichen, sucht cosmic-text für jedes Wort neu über die Schriften der Datenbank. Gemessen: Japanisch/Koreanisch auf jeder sichtbaren Zeile 877,2 ms bis zum ersten gezeichneten Frame, Latein 71,0 ms (`software-scripts-cjk`, `software-scripts-latin`); die Datei `utf8-100k.txt` mit CJK nur auf jeder siebten Zeile 171,3 ms (`software`). Pro betroffener Zeile sind das rund 30 ms, ohne Zwischenspeicher über Zeilen hinweg: Bei 27 sichtbaren Zeilen (800 px Fensterhöhe) kostet die CJK-Datei 810,6 ms mehr als die lateinische (Abstand „Dokument da“ → „gezeichnet“: 827,1 gegen 16,5 ms); `utf8-100k.txt` mit 4 solchen Zeilen im Bild 127,8 ms mehr als ASCII (138,5 gegen 10,7 ms, `software-log-100k`). Griechisch, Kyrillisch und Emoji sind in der Editorschrift bzw. schnell gefunden und kosten kaum etwas (`software-scripts-greek-cyrillic`, `software-scripts-emoji`). Die Suche lädt außerdem Schriften in den Speicher: 108,6 statt 24,5 MB.
3. **Fehler in iced:** Absätze werden ohne ihren Text verglichen (`PartialEq` des Paragraphen). Dadurch hat tiny-skias Schadensverfolgung nach dem Scrollen Zeilen gleicher Breite nicht neu gezeichnet. Umgangen mit einer eindeutigen Höhe je Absatz (`unique_height` in `crates/strax-app/src/editor.rs`); sollte an iced gemeldet werden.
4. **Kein Wechsel des Renderers zur Laufzeit:** iced_winit legt den Compositor einmal beim ersten Fenster an (`if compositor.is_none()` in `run_instance`).

### Braucht es den Start „erstes Bild per CPU, GPU übernimmt später“?

Unter Linux spricht alles für den Software-Renderer am Start, aber nicht für eine Übergabe:

| ASCII, 100 KB, nur Editorschrift | Software | GPU (Vulkan) | Quelle |
| --- | ---: | ---: | --- |
| erster Frame, warm | 43,5 (p95 58,8) | 88,0 (p95 107,2) | `…-log-100k-nur-editorschrift` |
| erster Frame, kalt | 65,5 (p95 78,3) | 145,6 (p95 172,0) | `…-log-100k-kalt-nur-editorschrift` |
| RAM | 23,1 MB | 81,1 MB | `…-log-100k-nur-editorschrift` |

Vulkan kostet am Start warm rund 45 ms, kalt rund 80 ms mehr und dauerhaft rund 58 MB Speicher. Kalt liegt das p95 mit GPU über 150 ms. Eine Übergabe CPU → GPU zur Laufzeit kann iced nicht (siehe oben); sie bräuchte einen Umbau in iced_winit.

Empfehlung: **keine Übergabe in Phase 1.** Unter Linux sollte `auto` künftig mit Software starten. GPU gibt es mit `--renderer gpu` bzw. als Einstellung. Diese Entscheidung kippt nur, wenn die noch nicht gemessene Tipp-Latenz mit Software die 16 ms verfehlt (z. B. bei 4K) oder Tim das Scrollen mit Software als ruckelig empfindet. Für Windows und macOS entscheidet die DX12- bzw. Metal-Messung.

### Wie teuer ist DX12-Init unter Windows?

**Nicht gemessen.** Es gab keinen Windows-Rechner, und der CI-Job ist nie gelaufen. Der Code ist dafür vorbereitet: Unter Windows ist das wgpu-Backend fest auf DirectX 12 gesetzt, und der Windows-Code (Prozessstart über `GetProcessTimes`, RAM über `GetProcessMemoryInfo`) besteht `cargo clippy --target x86_64-pc-windows-gnu -- -D warnings`. Ausgeführt wurde er nie. Zum Vergleich unter Linux: Fenster und Renderer brauchen mit Vulkan 35,3 ms (warm) bzw. 47,9 ms (kalt) länger als mit Software (erstes Neuzeichnen 64,7 gegen 29,4 bzw. 92,9 gegen 45,0; `…-log-100k`, `…-log-100k-kalt`).

Messung: siehe „Prüfanleitung“, Abschnitt A. DX12-Init ≈ `t_first_redraw_ms` (gpu) − `t_first_redraw_ms` (software).

### Was kostet die Schriftsuche über das System vor dem ersten Bild?

| | warm | kalt | Quelle |
| --- | ---: | ---: | --- |
| Dauer Schriftsuche (`fonts_ms`, Software, ASCII) | 21,4 | 381,2 | `software-log-100k`, `software-log-100k-kalt` |
| erster Frame mit Schriftsuche | 69,1 | 411,4 | ebenda |
| erster Frame nur mit Editorschrift | 43,5 | 65,5 | `software-log-100k-nur-editorschrift`, `…-kalt-nur-editorschrift` |
| Unterschied | 25,6 | 345,9 | |

Warm läuft die Suche parallel zum Fensteraufbau und kostet trotzdem 25,6 ms bis zum ersten Frame. Kalt ist sie mit 346 ms der mit Abstand größte Posten und allein schon über dem Ziel. Hinzu kommt die Suche nach Ersatzschriften beim ersten Zeichnen (siehe „Trägt iced?“, Punkt 2). Die Zahlen gelten für diesen Rechner mit 2888 Schriftdateien; ein Windows mit den mitgelieferten Schriften hat weniger, aber auch dort werden alle gelesen.

## Empfehlung für Phase 1

1. **Editorschrift mitliefern** (JetBrains Mono, OFL-1.1) und vor dem ersten Bild nur sie laden. Damit ist der offene Punkt „Schrift mitliefern oder nur Systemschriften“ aus `docs/KONZEPT.md` beantwortet. iced_graphics so patchen, dass `font_system()` mit einer leeren Datenbank beginnt; die Systemschriften lädt ein Hintergrund-Thread nach dem ersten Frame in dieselbe Datenbank. iceds `FontSystem` zählt beim Nachladen einer Schrift (`load_font`) bereits eine Versionsnummer hoch; daran knüpft der Patch an. Den Patch upstream anbieten.
2. **Ersatzschriften gezielt finden:** je Schriftsystem über das Betriebssystem fragen (fontconfig, DirectWrite-Fallback, CoreText), nur die gefundene Datei laden und Fehlschläge merken. Zeilen mit fehlenden Zeichen dürfen im ersten Frame Platzhalter zeigen und werden neu geformt, sobald die Ersatzschrift da ist. Lizenz der jeweiligen Anbindung vorher prüfen.
3. **Renderer:** Linux `auto` = Software (siehe oben). Windows und macOS nach der DX12- bzw. Metal-Messung. Keine Übergabe CPU → GPU.
4. **Sichtbare Zeilen früh formen:** Die Datei liegt nach 2 ms bereit, das Fenster erst nach 25,1–66,5 ms. Die ersten Zeilen lassen sich in dieser Zeit im Hintergrund formen; das spart die 5,9–10,7 ms zwischen „Dokument in der Oberfläche“ und „erster Frame gezeichnet“ (`…-log-100k`, `…-log-100k-nur-editorschrift`).
5. **Tipp-Latenz messen:** Tastendruck → präsentierter Frame als weitere Messgröße in `--bench-startup` bzw. einem eigenen Modus, für beide Renderer und bei 4K.
6. **iced-Fehler melden** (Absatz-Vergleich ohne Text) und den Workaround bis zur Korrektur behalten.
7. **Speichern in den Hintergrund:** Im Spike läuft es synchron im UI-Thread; bei großen Dateien friert das Fenster dann ein.

## Offene Risiken

| Risiko | Folge | Gegenmaßnahme |
| --- | --- | --- |
| DX12-Init unter Windows unbekannt | Kernversprechen unter Windows offen | Messung durch Tim (Prüfanleitung A), vor Phase 1 |
| Schriftsuche fest in iced eingebaut | ohne Patch kalt ~400 ms | Patch an iced_graphics, upstream anbieten; sonst Fork pflegen |
| Ersatzschriften ~30 ms je Zeile, +84 MB | CJK-, Arabisch-, Indisch-Dateien starten langsam | Empfehlung 2 |
| GPU-Speicher: Vulkan 81–82 MB | RAM-Ziel 60 MB mit GPU verfehlt | Software als Standard unter Linux; Ziel für GPU neu bewerten |
| iced vergleicht Absätze ohne Text | Darstellungsfehler, wenn der Workaround bricht | Fehler melden, Test für die Darstellung nach dem Scrollen |
| Kein Renderer-Wechsel zur Laufzeit | CPU→GPU-Übergabe nur mit Umbau von iced_winit | in Phase 1 nicht nötig (siehe oben) |
| Windows und macOS nie ausgeführt | unbekannte Fehler in Fenster, Eingabe, Messung | CI (Prüfanleitung F), Tim auf Hardware |
| macOS: `block 0.1.6` (über wgpu-hal/metal) wird von künftigem Rust abgelehnt | Build bricht mit einer späteren Rust-Version | wgpu-Updates beobachten |
| Wayland wartet auf den Frame-Callback | 12–26 ms zwischen Zeichnen und Präsentieren | hinnehmen; unter X11/Windows prüfen |
| Messungen nur auf einem Rechner, Kaltstart nur genähert | Zahlen auf Laptops mit langsamer SSD schlechter | Messungen auf Tims Hardware, echter Kaltstart nach Neustart |
| Speichern synchron | Fenster friert bei großen Dateien kurz ein | Empfehlung 7 |

## Prüfanleitung für Tim

Alle Befehle im Projektordner. Ergebnisdateien landen in `docs/spike/results-<os>-<renderer>[-<datei>][-<label>].md`; bitte committen, dann fließen sie in den Bericht ein.

### A. Windows (Entwicklungsrechner, echte GPU)

```powershell
cargo xtask gen-testdata
cargo xtask bench-startup --renderer gpu
cargo xtask bench-startup --no-build --renderer software
cargo xtask bench-startup --no-build --renderer gpu --file testdata/generated/log-100k.log
cargo xtask bench-startup --no-build --renderer software --file testdata/generated/log-100k.log
cargo xtask bench-startup --no-build --renderer gpu --file testdata/generated/log-100mb.log
cargo xtask bench-startup --no-build --renderer software --file testdata/generated/log-100mb.log
target\release\strax.exe --verbose testdata\generated\utf8-100k.txt
```

- DX12-Init: `t_first_redraw_ms` aus `results-windows-gpu-log-100k.md` minus dem aus `results-windows-software-log-100k.md`.
- `--verbose` muss `renderer: wgpu`, `backend: dx12` und den Namen der echten Grafikkarte zeigen (nicht „Microsoft Basic Render Driver“).
- Kaltstart: Windows neu starten, ohne andere Programme zu öffnen ein Terminal starten und `cargo xtask bench-startup --no-build --renderer gpu --runs 1 --label kalt` ausführen, nach erneutem Neustart dasselbe mit `--renderer software`. Defender prüft eine neu gebaute Binary beim ersten Start; der erste Lauf nach dem Bauen steht in der Spalte „1. Lauf“.

### B. macOS

Dieselben Befehle wie unter A, Pfade mit `/` und `target/release/strax`. `--verbose` muss `backend: metal` zeigen.

### C. Linux auf anderer Hardware (z. B. Laptop)

```bash
sh docs/spike/bench-linux.sh
```

Öffnet rund 300 Fenster in 5–10 Minuten; währenddessen den Rechner nicht benutzen.

### D. VM (Hyper-V oder VirtualBox, Windows als Gast)

Im Gast wie unter A, aber mit Label, damit die Ergebnisse nicht überschrieben werden:

```powershell
cargo xtask bench-startup --renderer auto --label vm
cargo xtask bench-startup --no-build --renderer software --label vm
target\release\strax.exe --verbose testdata\generated\utf8-100k.txt
```

Notieren: Welchen Renderer und Adapter nennt `--verbose` mit `auto` (erwartet: WARP „Microsoft Basic Render Driver“ oder Ausweichen auf tiny-skia)? Startet `--renderer gpu` überhaupt? Wie fühlen sich Tippen und Scrollen an?

### E. Remote Desktop (RDP auf den Windows-Rechner)

Von einem zweiten Rechner per RDP verbinden, dann wie unter A mit `--label rdp`. Notieren: Adapter laut `--verbose`, Startzeiten im Vergleich zu A, Gefühl beim Tippen und Scrollen mit beiden Renderern.

### F. CI

GitHub-Repository anlegen und pushen. Der Workflow „CI“ muss grün werden. Dann unter Actions → „Bench“ → „Run workflow“ starten; die Ergebnisse liegen als Artefakte `bench-windows-latest`, `bench-macos-latest`, `bench-ubuntu-latest` bereit, die Binärgrößen in der Zeile „Programm“.

### G. Gefühl und Optik (alle Systeme)

1. `strax testdata/generated/utf8-100k.txt` mit `--renderer gpu` und `--renderer software` öffnen.
2. Schnell tippen, Pfeiltasten gedrückt halten, Bild ab gedrückt halten, mit Mausrad und Touchpad scrollen.
3. `testdata/generated/log-100mb.log` öffnen, Strg+Ende, zurück mit Strg+Pos1, Bildlaufleiste gibt es im Spike nicht.
4. Notieren: Ruckeln oder Verzögerung mit einem der Renderer? Schrift scharf, Cursor und Auswahl gut sichtbar? Unterschiede zwischen den Renderern?
