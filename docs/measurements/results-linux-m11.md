# Bildzeiten des Editor-Widgets (M11): linux

Gemessen mit dem Bild-Benchmark der Anwendung (`crates/strax-app/src/app/frame_bench.rs`). Alle Werte in Millisekunden.

| Angabe | Wert |
| --- | --- |
| Datum | 2026-12-03 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | Xvfb `:78`, 1600 × 1000 × 24, ohne Fenstermanager; Strax-Fenster 1200 × 800 Pixel (Standardgröße), Skalierung 1 |
| Software-Renderer | tiny-skia über softbuffer (X11, MIT-SHM) |
| GPU-Renderer | wgpu über OpenGL auf Mesa llvmpipe (LLVM 23.1.5, 256 bits), also eine **in Software nachgebildete GPU**. Xvfb hat kein DRI3, Vulkan findet deshalb keinen Adapter; `WGPU_BACKEND=gl` erzwingt OpenGL. Die Werte sagen nichts über eine echte Grafikkarte. |
| Programm | Release-Build (`lto = "fat"`), 14 554 936 Bytes, Commit 6a7027e |
| Schrift | JetBrains Mono, Zoom 100 %, `zoom_step = 10` |
| Einstellungen | frische Konfiguration: `restore_session = false`, `single_instance = false`, `show_invisibles` wie angegeben, sonst Standard |
| Last | Auf dem Rechner liefen gleichzeitig Builds anderer Sitzungen (Load 3–6). Lauf 2 der GPU-Messung ist davon sichtbar gestört. |

## Ergebnis

Ziel aus `GOAL.md`: unter 16 ms je Schritt im Software-Renderer.

Je Szenario drei Läufe mit je 200 Schritten; angegeben sind die Werte der drei Läufe.

| Szenario | Renderer | Median | p95 | Maximum | davon bis Zeichnen (Median) |
| --- | --- | ---: | ---: | ---: | ---: |
| ein Zoomschritt, 100-KB-Log | Software | 6,85 / 6,85 / 6,93 | 6,91 / 6,98 / 7,21 | 11,2 / 11,3 / 11,3 | 0,5–0,6 |
| Scrollen 100-MB-Log, `show_invisibles = "all"` | Software | 6,10 / 6,13 / 6,55 | 6,37 / 6,38 / 7,37 | 6,8 / 6,8 / 11,5 | 0,1–0,3 |
| Tippen an 10 000 Cursorn | Software | 12,51 / 12,71 / 13,01 | 14,98 / 15,04 / 15,77 | 15,2 / 15,3 / 16,3 | 5,5–6,0 |
| ein Zoomschritt, 100-KB-Log | GPU (llvmpipe) | 3,54 / 3,57 / 3,86 | 3,80 / 4,01 / 4,49 | 8,0 / 8,1 / 8,7 | 0,6 |
| Scrollen 100-MB-Log, `show_invisibles = "all"` | GPU (llvmpipe) | 3,33 / *17,60* / 3,61 | 3,60 / *25,42* / 4,26 | 4,0 / *31,6* / 5,0 | 0,1–0,3 |
| Tippen an 10 000 Cursorn | GPU (llvmpipe) | 8,97 / *18,04* / 9,75 | 9,80 / *27,77* / 10,67 | 11,6 / *42,9* / 17,2 | 5,7–10,1 |

Kursiv: Lauf unter Last durch parallele Builds (llvmpipe rechnet mit mehreren Threads und reagiert darauf stärker als tiny-skia mit einem).

Bewertung für den Software-Renderer:

- Zoomschritt und Scrollen: Median 6–7 ms, p95 unter 7,4 ms – Ziel erreicht. Die Maxima um 11 ms sind die ersten Schritte, in denen die Glyphen der neuen Größe erstmals gerastert werden und im Hintergrund die Systemschriften nachgeladen werden.
- Tippen an 10 000 Cursorn: Median 12,5–13,0 ms, p95 15,0–15,8 ms – Ziel erreicht. Einzelne Schritte erreichen 15,2–16,3 ms; der eine Wert über 16 ms fiel im Lauf unter der höchsten Last an. Etwa 5,5 ms davon sind die Änderung im Kern (vgl. `results-linux-multicursor.md`: 6,2 ms), der Rest Zeichnen und Präsentieren. Die Zeilen werden mit jedem Schritt ein Zeichen länger, die späten Schritte zeichnen also mehr Glyphen; daher der Abstand zwischen Median und p95.

## Vorher: Software-Renderer ohne Zusammenfassen der Schadensbereiche

Vor Commit 79b9e39 (`[deps] Merge many damage regions in the software renderer`) dauerte ein Bild beim Scrollen und Zoomen ein Vielfaches. Ursache: iced_tiny_skia zeichnet jede Ebene einmal pro Schadensbereich, leert dabei jedes Mal eine fenstergroße Clip-Maske und füllt große Flächen (Hintergründe) mit Maske vollständig. Ändert sich jede sichtbare Zeile, ergab die Gruppierung von iced_graphics Dutzende Bereiche. Gefunden mit Stichproben des Hauptthreads (`gdb`, 40 Stichproben während des Scrollens): 33 von 40 in `iced_tiny_skia::Renderer::draw`, davon 24 in `tiny_skia::pipeline::lowp::mask_u8`; das Zeichnen des Editors selbst (`draw_editor`) brauchte 0,1 ms pro Bild. Der Patch in `patches/iced_graphics/src/damage.rs` fasst mehr als drei Bereiche zu einem zusammen (`patches/iced_graphics/STRAX-PATCH.md`, Punkt 6).

Gleicher Aufbau, Software-Renderer, ein Lauf mit 100 Schritten:

| Szenario | vorher Median | vorher p95 | nachher Median | nachher p95 |
| --- | ---: | ---: | ---: | ---: |
| ein Zoomschritt, 100-KB-Log | 81,22 | 81,79 | 6,85 | 6,91 |
| Scrollen 100-MB-Log, alle unsichtbaren Zeichen | 95,90 | 108,35 | 6,10 | 6,37 |
| Tippen an 10 000 Cursorn | 10,31 / 11,42 / 11,03 | 12,41 / 13,61 / 12,62 | 11,32 / 11,27 | 13,00 / 13,04 |

Beim Tippen an 10 000 Cursorn war es schon vorher ein Bereich; der Unterschied liegt im Rauschen. (Die Werte mit 100 Schritten liegen unter denen mit 200 Schritten oben, weil die Zeilen dort kürzer bleiben.)

## Vorbereitung der Zeilen ohne Zeichnen (CPU)

Abholen, Ausschmücken (unsichtbare Zeichen, Kästchen) und Formen der sichtbaren Zeilen im 100-MB-Log, 1200 × 800 Pixel, ohne Rastern und Präsentieren. Erzeugt mit `cargo test --release -p strax-app --bin strax scrolling_the_100_mb -- --ignored --nocapture` (Tests in `crates/strax-app/src/editor/tests.rs`; 2000 Schritte zeilenweise, 200 Sprünge an zufällige Stellen).

| `show_invisibles` | zeilenweise Median | zeilenweise p95 | Sprung Median | Sprung p95 |
| --- | ---: | ---: | ---: | ---: |
| `none` | 0,037 | 0,043 | 1,13 | 1,24 |
| `all` | 0,038 | 0,043 | 1,13 | 1,38 |

## Messmethode

Der Benchmark läuft, wenn `STRAX_BENCH_FRAMES` gesetzt ist (`zoom`, `scroll` oder `cursors`); `STRAX_BENCH_STEPS` setzt die Zahl der Schritte. Nach dem ersten präsentierten Bild mit Text wiederholt das erste Fenster einen Schritt:

- `zoom`: abwechselnd eine Stufe größer und kleiner (wie Strg+Plus / Strg+Minus).
- `scroll`: drei Zeilen nach unten (eine Raste des Mausrads), ab Dateianfang.
- `cursors`: einmalig, nicht gemessen, alle Vorkommen des Worts am Cursor auswählen (Strg+Umschalt+L, 10 000 Cursor); dann tippt jeder Schritt ein `x` an allen Cursorn.

Gemessen wird je Schritt die Zeit vom Anwenden in `update` der Anwendung (die Uhr startet vor der Änderung, die Änderung im Kern zählt also mit) bis zum Beginn des nächsten Bildes. Dieses beginnt erst, wenn das Bild mit dem Schritt gezeichnet und präsentiert ist (softbuffer: `XShmPutImage`; wgpu: `present` der Swapchain). Enthalten sind also Änderung im Kern, Aufbau der Oberfläche, Layout, Zeichnen des Editors, Rastern bzw. GPU-Befehle und Präsentieren. Nicht enthalten sind die Zustellung des Tastendrucks durch das Betriebssystem und die Zeit bis zur Anzeige auf dem Bildschirm (Compositor, Bildwiederholung). „Bis Zeichnen“ ist die Zeit vom Anwenden bis zum Beginn von `draw` des Editors.

Dateien:

- `testdata/generated/log-100k.log` (102 433 Bytes, 996 Zeilen) und `testdata/generated/log-100mb.log` (104 857 644 Bytes, 1 023 828 Zeilen) aus `cargo xtask gen-testdata`.
- 10 000 Zeilen `word line <n>`: `python3 -c "print('\n'.join(f'word line {n}' for n in range(10000)))" > cursors-10k.txt`.

Aufruf (Konfigurations- und Datenordner jeweils frisch, mit der oben genannten `settings.toml`):

```bash
export DISPLAY=:78 STRAX_CONFIG_DIR=… STRAX_DATA_DIR=…
STRAX_BENCH_FRAMES=zoom    STRAX_BENCH_STEPS=200 target/release/strax --renderer software testdata/generated/log-100k.log
STRAX_BENCH_FRAMES=scroll  STRAX_BENCH_STEPS=200 target/release/strax --renderer software testdata/generated/log-100mb.log   # show_invisibles = "all"
STRAX_BENCH_FRAMES=cursors STRAX_BENCH_STEPS=200 target/release/strax --renderer software cursors-10k.txt
# GPU auf Xvfb: WGPU_BACKEND=gl … --renderer gpu …
```

Jeder Lauf gibt eine JSON-Zeile aus, z. B.:

```json
{"scenario":"cursors","renderer":"tiny-skia","steps":200.00,"median_ms":12.51,"p95_ms":14.98,"max_ms":15.24,"min_ms":7.78,"to_draw_median_ms":5.46,"cursors":10000.00,"lines":10001.00}
```

## Was diese Messung nicht zeigt

- Echte GPU und echter Bildschirm: Xvfb hat keine Bildwiederholung und kein DRI3. Auf Windows (DirectX 12) und mit echter Grafikkarte muss Tim selbst messen.
- Gefühl beim Tippen und Scrollen, Verhalten über Remote Desktop und in einer VM: Prüfschritte stehen im Bericht zu M11.
