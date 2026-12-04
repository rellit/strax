# Leistungsziele für Version 0.1: linux (M15)

Alle Leistungsziele aus `CLAUDE.md` und `docs/KONZEPT.md`, neu gemessen mit dem Stand nach M14 und M13 (`GOAL.md`, M15). Je Ziel ein Wert mit Software-Renderer und einer mit wgpu; die Rohdaten stehen in den verlinkten Ergebnisdateien.

| Angabe | Wert |
| --- | --- |
| Datum | 3. und 4. Dezember 2026 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | Xvfb `:79`, 1400 × 900 × 24, ohne Fenstermanager und ohne Compositor; Strax-Fenster in Standardgröße (1200 × 800), Skalierung 1 |
| Software-Renderer | tiny-skia über softbuffer (X11, MIT-SHM); unter Linux die Voreinstellung (`renderer = "auto"`) |
| GPU-Renderer | wgpu über OpenGL auf Mesa llvmpipe (LLVM 23.1.5, 256 bits), also eine **in Software nachgebildete GPU**: Xvfb hat kein DRI3, Vulkan findet dort keinen Adapter. Die GPU-Werte sagen nichts über eine echte Grafikkarte; sie zeigen nur, dass der wgpu-Pfad läuft. |
| Programm | Release-Build (`lto = "fat"`), 22 658 512 Bytes, Commit 5036dc6 |
| Last | keine anderen Builds oder Messungen (Load unter 1) |

## Ergebnis

Median, in Klammern p95, Zeiten in Millisekunden. Läufe: 20, beim 100-MB-Log 10.

| Ziel | Vorgabe | Software | GPU (llvmpipe) | Stand | Daten |
| --- | --- | ---: | ---: | --- | --- |
| Kaltstart bis editierbar, 100 KB | < 150 ms | kalt **39,5** (40,6), warm 28,1 (28,8) | kalt 181,0 (189,8), warm 119,5 (131,2) | Software erreicht; llvmpipe kalt verfehlt | [Software kalt](results-linux-software-v01-kalt.md), [warm](results-linux-software-v01.md), [GPU kalt](results-linux-gpu-v01-kalt.md), [warm](results-linux-gpu-v01.md) |
| Sitzung mit 50 Tabs, Start bis editierbar | < 150 ms | kalt **41,2** (42,5), warm 29,4 (29,6) | warm 113,8 (119,6) | erreicht | [Software kalt](results-linux-software-tabs50-v01-kalt.md), [warm](results-linux-software-tabs50-v01.md), [GPU](results-linux-gpu-tabs50-v01.md) |
| Datei öffnen bei laufender Instanz | < 50 ms | **16,0** (16,1) | 16,1 (17,7) | erreicht | [Software](results-linux-single-instance-software-v01.md), [GPU](results-linux-single-instance-gpu-v01.md) |
| Tastendruck bis Zeichen sichtbar, ein Cursor | < 16 ms (Software), < 8 ms (GPU) | **6,45–6,47** (p95 ≤ 7,31, Max. 11,0) | 6,08–6,30 (p95 ≤ 7,69, Max. 18,6) | erreicht (GPU: Median und p95) | [unten](#tastendruck-bis-bild) |
| Tastendruck an 10 000 Cursorn | < 16 ms (Software) | 12,5–13,0 (p95 ≤ 15,8) | – | erreicht | [`results-linux-m11.md`](results-linux-m11.md) |
| RAM im Leerlauf, eine Datei offen (MiB) | < 60 MB | Rust 100 KB **37,4**, ASCII-Log 25,8; Text mit vielen Schriften 111,3 | Rust 164,9, viele Schriften 235,4 | Software erreicht außer bei Text mit vielen Schriften; GPU verfehlt | [unten](#arbeitsspeicher-im-leerlauf) |
| 100-MB-Datei bis erste Ansicht | < 1 s | warm **223,0** (224,1), kalt 248,9 (251,6) | warm 231,0 (267,6) | erreicht | [Software warm](results-linux-software-log-100mb-v01.md), [kalt](results-linux-software-log-100mb-v01-kalt.md), [GPU](results-linux-gpu-log-100mb-v01.md) |
| Programmgröße | < 20 MB | 22 658 512 Bytes | (dasselbe Programm) | **verfehlt**, innerhalb der von Tim hingenommenen 23 MB | [`results-linux-syntax.md`](results-linux-syntax.md) |

Nicht neu gemessen, weil sich der Code seither nicht geändert hat: der Start eines Vergleichs (`strax --diff`, [`results-linux-m13.md`](results-linux-m13.md): Unterschiede 0 bzw. 23,5 ms nach dem ersten Bild) und die Zeitmessungen im Kern (Vergleich, Zeichensätze, Suche, Syntax).

## Methode

Start-Messungen mit `cargo xtask bench-startup` (Messmethode: `docs/spike/MESSMETHODE.md`): jeder Lauf startet das Programm neu mit eigenen leeren Konfigurations- und Datenordnern; gemessen wird vom Prozessstart bis zum ersten präsentierten Bild mit Text (`t_editable_ms`). „Kalt“ heißt: Vor jedem Lauf wirft `docs/spike/evict-cache.py` Programm, Datei, Schriften und Systembibliotheken aus dem Seitencache (ohne Root, über `posix_fadvise`). Die 100-KB-Datei ist `testdata/generated/utf8-100k.txt` (viele Schriftsysteme), das Log `testdata/generated/log-100mb.log` (`cargo xtask gen-testdata`).

```bash
export DISPLAY=:79; unset WAYLAND_DISPLAY WAYLAND_SOCKET
EVICT='python3 -I docs/spike/evict-cache.py "$1" "$2"'
cargo xtask bench-startup --no-build --renderer software --runs 20 --label v01
cargo xtask bench-startup --no-build --renderer software --runs 20 --label v01-kalt --before "$EVICT"
cargo xtask bench-startup --no-build --renderer software --runs 10 --file testdata/generated/log-100mb.log --label v01
cargo xtask bench-startup --no-build --renderer software --runs 20 --session-tabs 50 --label v01
cargo xtask bench-single-instance --no-build --renderer software --runs 20
# GPU: dieselben Befehle mit --renderer gpu und
export WGPU_BACKEND=gl XDG_RUNTIME_DIR=<leerer Ordner>
```

`XDG_RUNTIME_DIR` zeigt bei den GPU-Läufen auf einen leeren Ordner: wgpu wählt für OpenGL die Wayland-Plattform von EGL, sobald es dort einen Wayland-Socket findet, auch ohne `WAYLAND_DISPLAY`, und scheitert dann am X11-Fenster (siehe „Auffälligkeiten“).

### Tastendruck bis Bild

Frame-Messung des Programms (`STRAX_BENCH_FRAMES=cursors`, `crates/strax-app/src/app/frame_bench.rs`): Strax öffnet die Datei, setzt einen Cursor an jedes Vorkommen des Worts am Cursor (hier eines) und tippt 200-mal ein Zeichen. Gemessen wird je Schritt vom Anwenden des Zeichens bis zum Beginn des nächsten Bildes, das erst nach dem Präsentieren des vorigen beginnt. Enthalten sind Änderung im Kern, Aufbau der Oberfläche, Layout, Zeichnen und Präsentieren; nicht enthalten sind die Zustellung der Taste durch das System und die Bildwiederholung des Bildschirms. Die Datei: 100 KB Rust aus `crates/strax-core/src` (2888 Zeilen) mit dem eindeutigen Wort `zzunique` in der ersten Zeile, also mit Syntaxfarben; der Syntax-Thread parst nach jedem Zeichen neu. Drei Läufe je Renderer, Einstellungen `restore_session = false`, `single_instance = false`, `show_invisibles = "none"`.

```bash
STRAX_BENCH_FRAMES=cursors STRAX_BENCH_STEPS=200 target/release/strax --renderer software typing-100k.rs
```

| Renderer | Lauf | Median | p95 | Max. | Min. | bis Zeichnen (Median) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Software (tiny-skia) | 1 | 6,46 | 7,06 | 10,92 | 3,96 | 0,14 |
| Software (tiny-skia) | 2 | 6,45 | 7,07 | 10,94 | 3,98 | 0,14 |
| Software (tiny-skia) | 3 | 6,47 | 7,31 | 11,02 | 3,98 | 0,14 |
| GPU (wgpu, llvmpipe) | 1 | 6,30 | 7,69 | 18,24 | 5,58 | 0,22 |
| GPU (wgpu, llvmpipe) | 2 | 6,26 | 7,68 | 17,19 | 5,56 | 0,21 |
| GPU (wgpu, llvmpipe) | 3 | 6,08 | 7,07 | 18,57 | 5,50 | 0,21 |

### Arbeitsspeicher im Leerlauf

Strax startet mit der Datei (eigene leere Ordner, `restore_session = false`, `single_instance = false`); nach 6 s, wenn Systemschriften, Syntax-Thread und Grammatik geladen sind und nichts mehr geschieht, werden `VmRSS` aus `/proc/<pid>/status` und `Pss` aus `/proc/<pid>/smaps_rollup` gelesen. Drei Läufe je Zeile, Median; die Läufe unterscheiden sich um höchstens 1,3 MiB. Alle Werte in MiB (wie `rss_mb` der Startmessung).

| Renderer | Datei | RSS (MiB) | PSS (MiB) | Threads |
| --- | --- | ---: | ---: | ---: |
| Software | 100 KB Rust (Syntaxfarben) | 37,4 | 30,6 | 21 |
| Software | `utf8-100k.txt` (viele Schriftsysteme) | 111,3 | 103,0 | 21 |
| Software | `log-100k.log` (ASCII, ein Lauf) | 25,8 | – | – |
| GPU (llvmpipe) | 100 KB Rust | 164,9 | 123,5 | 54 |
| GPU (llvmpipe) | `utf8-100k.txt` | 235,4 | 192,4 | 54 |

RSS zählt auch Seiten von Dateien, die Strax nur lesend eingeblendet hat. Aufgeteilt (Software, ein Lauf, `RssAnon`/`RssFile`/`RssShmem`, MiB):

| Datei | eigener Speicher (anonym) | eingeblendete Dateien | davon Programm | davon Schriftdateien | Bildpuffer (Shmem) |
| --- | ---: | ---: | ---: | ---: | ---: |
| 100 KB Rust | 13,0 | 20,4 | 15,4 | – | 3,7 |
| `utf8-100k.txt` | 13,3 | 94,1 | 10,9 | 77,9 (747 Dateien) | 3,7 |
| `log-100k.log` | 6,4 | 15,8 | 10,9 | – | 3,7 |

Der eigene Speicher bleibt also bei allen drei Dateien unter 14 MiB. Beim Text mit vielen Schriftsystemen liest die Schriftersetzung (cosmic-text) in 747 Systemschriften hinein, um Zeichen zu finden, die JetBrains Mono fehlen; diese Seiten gehören zum Dateicache, das System kann sie jederzeit freigeben, sie zählen aber im RSS. Der Wert der Startmessung (`rss_mb` beim ersten Bild) liegt bei 23,7 MiB, weil die Systemschriften erst nach dem ersten Bild geladen werden. Mit llvmpipe kommen Mesa, LLVM und 33 Raster-Threads dazu; auf einer echten Grafikkarte waren es mit M1 82,6 MiB beim ersten Bild (`results-linux-gpu.md`, Vulkan auf RADV, echter Wayland-Bildschirm).

## Was diese Messung nicht zeigt

- **Echte GPU und echter Bildschirm:** Xvfb hat keine Bildwiederholung, keinen Compositor und kein DRI3. Die GPU-Spalte ist llvmpipe. Auf echter Hardware wurde zuletzt mit M1 gemessen (Vulkan, RX 480: warm 91,6 ms, kalt 120,3 ms; `results-linux-gpu.md`, `results-linux-gpu-cold.md`).
- **Windows und macOS:** nicht gemessen. Die Workflows in `.github/workflows/bench.yml` messen dort, es gibt aber noch kein GitHub-Repository, in dem sie laufen.
- **VM und Remote Desktop:** nicht gemessen; Prüfschritte in `docs/V01-REPORT.md`.
- **Tippen bis zur Anzeige:** die Zeit von der Taste bis zum Licht auf dem Bildschirm (Eingabe, Compositor, Bildwiederholung) misst nur eine Kamera oder ein Latenzmesser.

## Auffälligkeiten

- **GPU-Renderer stürzt auf X11 ab, wenn ein Wayland-Socket da ist (mit `WGPU_BACKEND=gl`):** wgpu-hal 27 prüft für OpenGL zuerst, ob sich `wl_display_connect` verbinden lässt; das gelingt über den Standard-Socket `wayland-0` in `XDG_RUNTIME_DIR` auch ohne `WAYLAND_DISPLAY`. Dann wählt es die Wayland-Plattform, kann das X11-Fenster nicht bedienen, und `Surface::configure` endet mit „Invalid surface“ in einem Panic statt im Rückfall auf Software. Unter Linux betrifft das nur, wer Strax mit `WGPU_BACKEND=gl` auf X11 neben einer Wayland-Sitzung startet; der Absturz statt eines Rückfalls ist aber allgemein: Jeder wgpu-Fehler beim Einrichten der Fläche beendet das Programm.
- **Oberste Zeile nach dem Wiederherstellen halb verdeckt:** Eine Sitzung mit `scroll_line = N` zeigt Zeile N etwa zur Hälfte unter dem oberen Rand (auf den Bildschirmfotos für die README gesehen, nicht untersucht).
- **Speicher bei vielen Schriftsystemen:** siehe oben; ob die Schriftersetzung mit weniger Dateien auskommt (z. B. eine feste Liste je Schriftsystem), ist offen.
