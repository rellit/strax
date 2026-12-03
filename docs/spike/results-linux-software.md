# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 5`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-03 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über Wayland |
| Renderer | tiny-skia (angefordert: software) |
| wgpu-Backend | – |
| Adapter | – (Quelle: –) |
| Schrift | JetBrains Mono |
| t0-Quelle | harness |
| Datei | `testdata/generated/utf8-100k.txt` (102402 Bytes, 1475 Zeilen) |
| Läufe | 5 |
| Programm | 10582264 Bytes, Commit 44d1640 (mit lokalen Änderungen) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.6 | 1.6 | 1.6 | 1.6 | 1.6 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.2 | 2.2 | 2.2 | 2.2 | 2.2 |
| `t_fonts_ms` | Schriftdatenbank fertig (eigener Thread) | 23.0 | 23.5 | 22.5 | 23.5 | 22.5 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 30.1 | 33.3 | 29.4 | 33.3 | 33.3 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 33.0 | 36.1 | 32.2 | 36.1 | 36.1 |
| `t_loaded_ms` | Dokument in der Oberfläche | 33.0 | 36.1 | 32.2 | 36.1 | 36.1 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 168.4 | 170.4 | 167.6 | 170.4 | 168.4 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 188.7 | 191.5 | 187.7 | 191.5 | 188.7 |
| `t_editable_ms` | editierbar | 188.7 | 191.5 | 187.7 | 191.5 | 188.7 |
| `fonts_ms` | Dauer Schriftsuche (Systemschriften einlesen) | 21.3 | 21.8 | 20.8 | 21.8 | 20.8 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.3 | 0.3 | 0.3 | 0.3 | 0.3 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 109.0 | 109.5 | 108.5 | 109.5 | 108.5 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 188.7 ms – verfehlt; p95 191.5 ms – verfehlt. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.59,"t_window_ms":36.09,"t_first_redraw_ms":33.26,"t_fonts_ms":22.49,"fonts_ms":20.80,"t_document_ms":2.16,"open_ms":0.32,"t_loaded_ms":36.09,"t_first_draw_ms":168.44,"t_first_frame_ms":188.65,"t_editable_ms":188.65,"rss_mb":108.48,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.58,"t_window_ms":33.52,"t_first_redraw_ms":30.61,"t_fonts_ms":23.26,"fonts_ms":21.58,"t_document_ms":2.18,"open_ms":0.32,"t_loaded_ms":33.52,"t_first_draw_ms":170.45,"t_first_frame_ms":187.66,"t_editable_ms":187.66,"rss_mb":109.50,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.57,"t_window_ms":32.97,"t_first_redraw_ms":30.13,"t_fonts_ms":23.51,"fonts_ms":21.84,"t_document_ms":2.16,"open_ms":0.32,"t_loaded_ms":32.97,"t_first_draw_ms":169.63,"t_first_frame_ms":191.46,"t_editable_ms":191.46,"rss_mb":109.11,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.57,"t_window_ms":32.53,"t_first_redraw_ms":29.70,"t_fonts_ms":23.01,"fonts_ms":21.34,"t_document_ms":2.17,"open_ms":0.32,"t_loaded_ms":32.53,"t_first_draw_ms":167.62,"t_first_frame_ms":190.02,"t_editable_ms":190.02,"rss_mb":109.00,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.58,"t_window_ms":32.18,"t_first_redraw_ms":29.39,"t_fonts_ms":23.00,"fonts_ms":21.32,"t_document_ms":2.18,"open_ms":0.35,"t_loaded_ms":32.18,"t_first_draw_ms":168.41,"t_first_frame_ms":188.59,"t_editable_ms":188.59,"rss_mb":108.71,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
```

</details>
