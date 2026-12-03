# Scrollen in der 100-MB-Datei: linux

Erzeugt mit `cargo test --release -p strax-app --bin strax -- --ignored --nocapture` (Test `scrolling_the_100_mb_log_prepares_frames_quickly` in `crates/strax-app/src/editor.rs`), nach `cargo xtask gen-testdata`.

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-03 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Datei | `testdata/generated/log-100mb.log` (104 857 600 Bytes, 1 023 828 Zeilen) |
| Ansicht | 1200 × 800 px, Theme „dunkel“ (15,5 px / 29 px), Schrift `Font::MONOSPACE` |
| Commit | b250f38 |

Gemessen wird die CPU-Arbeit, die das Editor-Widget je Frame vor dem Zeichnen leistet: sichtbare Zeilen beim Kern holen, neue Zeilen formen (cosmic-text), Zwischenspeicher pflegen. Zeichnen, Rasterisieren und Präsentieren sind **nicht** enthalten; dafür gibt es keine Messung im Spike.

| Fall | Schritte | Median | p95 |
| --- | ---: | ---: | ---: |
| zeilenweise scrollen (eine neue Zeile je Frame, wie Mausrad) | 2000 | 41,2 µs | 46,2 µs |
| springen (alle sichtbaren Zeilen neu, z. B. Bild ab, Bildlaufleiste) | 200 | 544,4 µs | 572,0 µs |

Ausgabe des Tests:

```text
1023828 lines; scrolling by one line: median 41.211µs, p95 46.201µs; jumping: median 544.403µs, p95 572.013µs
```
