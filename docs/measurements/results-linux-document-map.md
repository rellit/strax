# Dokumentkarte: Kosten je Bild beim Scrollen (linux / software)

Gemessen am 11. Dezember 2026 mit dem Bild-Benchmark der Anwendung (`crates/strax-app/src/app/frame_bench.rs`, Szenario `scroll`, Messmethode wie in [`results-linux-m11.md`](results-linux-m11.md#messmethode)): 200 Schritte zu je drei Zeilen ab Dateianfang, je Schritt die Zeit vom Anwenden bis zum Beginn des nächsten Bildes (Zeichnen und Präsentieren eingeschlossen). Alle Werte in Millisekunden.

| Angabe | Wert |
| --- | --- |
| System | Arch Linux, Kernel 7.3.7, AMD Ryzen 7 5800X (16 Threads) |
| Anzeige | Xvfb 1400 × 900, Fenster 1200 × 800 (Standardgröße) |
| Renderer | tiny-skia (`--renderer software`) |
| Programm | Release-Build, Stand nach Commit 0b964c2 mit der Dokumentkarte |
| Datei | die Quelltexte `crates/strax-app/src/app/*.rs` hintereinander (19 325 Zeilen, Rust, mit Syntaxfarben) |
| Einstellungen | `renderer = "software"`, `document_map = false` bzw. `true`; Konfigurations- und Datenordner je Lauf frisch |
| Reihenfolge | aus, an, aus, an |

| Karte | Lauf | Median | p95 | Min | Max |
| --- | --- | ---: | ---: | ---: | ---: |
| aus | 1 | 5,28 | 8,60 | 4,62 | 12,41 |
| an | 1 | 6,00 | 6,69 | 5,21 | 10,55 |
| aus | 2 | 5,26 | 8,59 | 4,60 | 12,35 |
| an | 2 | 6,03 | 6,82 | 5,24 | 10,64 |

Aufruf:

```bash
export DISPLAY=:98 STRAX_CONFIG_DIR=… STRAX_DATA_DIR=…
STRAX_BENCH_FRAMES=scroll STRAX_BENCH_STEPS=200 target/release/strax --renderer software big.rs
```

## Ergebnis

- Die Karte kostet im Median 0,75 ms je Bild (5,27 → 6,01 ms); das Ziel von 16 ms je Bild im Software-Renderer bleibt weit unterschritten.
- Der niedrigere p95 mit Karte ist nicht untersucht. Naheliegend: Mit Karte ist der Textbereich 100 px schmaler, lange Zeilen werden also kürzer gezeichnet.
- Die Karte liest nur die Zeilen, die in ihre Höhe passen (bei 520 px etwa 175), und von jeder nur so viele Zeichen, wie Spalten passen (`Document::line_start`). Die Kosten hängen daher nicht von der Größe der Datei ab, auch nicht von einer einzelnen Zeile mit Megabytes.
- Ausgeschaltet wird die Karte nicht gebaut; Start und Tippen ändern sich nicht.

## Was diese Messung nicht zeigt

- GPU-Renderer und echter Bildschirm: Auf Windows (DirectX 12) und mit echter Grafikkarte muss Tim selbst messen.
- Ob sich Klick und Ziehen auf der Karte flüssig anfühlen: Prüfschritt 26 in `docs/DESIGN.md`.
