# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 10 --label kalt --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Läufe | 10 |
| Programm | 10582264 Bytes, Commit b250f38 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 18.0 | 23.1 | 12.8 | 23.1 | 18.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 20.0 | 24.7 | 16.8 | 24.7 | 19.0 |
| `t_fonts_ms` | Schriftdatenbank fertig (eigener Thread) | 507.0 | 589.8 | 420.5 | 589.8 | 499.5 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 68.1 | 85.6 | 44.9 | 85.6 | 65.3 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 71.3 | 88.5 | 47.8 | 88.5 | 68.6 |
| `t_loaded_ms` | Dokument in der Oberfläche | 508.0 | 590.4 | 420.6 | 590.4 | 500.1 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 693.8 | 778.5 | 548.4 | 778.5 | 663.1 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 721.9 | 4406.7 | 565.5 | 4406.7 | 685.4 |
| `t_editable_ms` | editierbar | 721.9 | 4406.7 | 565.5 | 4406.7 | 685.4 |
| `fonts_ms` | Dauer Schriftsuche (Systemschriften einlesen) | 487.3 | 576.2 | 396.5 | 576.2 | 481.4 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.5 | 3.3 | 0.5 | 3.3 | 0.5 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 109.4 | 109.7 | 108.8 | 109.7 | 109.5 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 721.9 ms – verfehlt; p95 4406.7 ms – verfehlt. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":17.98,"t_window_ms":68.60,"t_first_redraw_ms":65.33,"t_fonts_ms":499.47,"fonts_ms":481.38,"t_document_ms":19.04,"open_ms":0.51,"t_loaded_ms":500.05,"t_first_draw_ms":663.14,"t_first_frame_ms":685.35,"t_editable_ms":685.35,"rss_mb":109.46,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":21.35,"t_window_ms":73.77,"t_first_redraw_ms":70.84,"t_fonts_ms":522.23,"fonts_ms":500.77,"t_document_ms":22.40,"open_ms":0.51,"t_loaded_ms":523.88,"t_first_draw_ms":705.03,"t_first_frame_ms":727.59,"t_editable_ms":727.59,"rss_mb":109.70,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":18.47,"t_window_ms":77.24,"t_first_redraw_ms":73.57,"t_fonts_ms":514.58,"fonts_ms":495.46,"t_document_ms":22.32,"open_ms":3.29,"t_loaded_ms":517.51,"t_first_draw_ms":709.83,"t_first_frame_ms":733.79,"t_editable_ms":733.79,"rss_mb":109.35,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":23.06,"t_window_ms":81.49,"t_first_redraw_ms":78.52,"t_fonts_ms":515.84,"fonts_ms":492.29,"t_document_ms":24.07,"open_ms":0.51,"t_loaded_ms":515.93,"t_first_draw_ms":707.34,"t_first_frame_ms":728.27,"t_editable_ms":728.27,"rss_mb":109.55,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":15.92,"t_window_ms":51.36,"t_first_redraw_ms":48.05,"t_fonts_ms":484.97,"fonts_ms":468.95,"t_document_ms":16.90,"open_ms":0.50,"t_loaded_ms":487.25,"t_first_draw_ms":678.36,"t_first_frame_ms":702.68,"t_editable_ms":702.68,"rss_mb":109.06,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.84,"t_window_ms":88.49,"t_first_redraw_ms":85.56,"t_fonts_ms":420.52,"fonts_ms":396.52,"t_document_ms":24.71,"open_ms":0.71,"t_loaded_ms":420.61,"t_first_draw_ms":548.37,"t_first_frame_ms":565.45,"t_editable_ms":565.45,"rss_mb":109.70,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":15.82,"t_window_ms":54.23,"t_first_redraw_ms":51.31,"t_fonts_ms":492.83,"fonts_ms":476.92,"t_document_ms":16.82,"open_ms":0.53,"t_loaded_ms":492.91,"t_first_draw_ms":681.53,"t_first_frame_ms":4406.71,"t_editable_ms":4406.71,"rss_mb":108.84,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":15.83,"t_window_ms":47.82,"t_first_redraw_ms":44.94,"t_fonts_ms":498.16,"fonts_ms":482.24,"t_document_ms":16.82,"open_ms":0.50,"t_loaded_ms":499.93,"t_first_draw_ms":684.00,"t_first_frame_ms":716.12,"t_editable_ms":716.12,"rss_mb":109.55,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":17.98,"t_window_ms":68.78,"t_first_redraw_ms":64.66,"t_fonts_ms":542.65,"fonts_ms":524.03,"t_document_ms":21.01,"open_ms":0.63,"t_loaded_ms":543.42,"t_first_draw_ms":703.65,"t_first_frame_ms":715.05,"t_editable_ms":715.05,"rss_mb":109.08,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.77,"t_window_ms":88.23,"t_first_redraw_ms":79.75,"t_fonts_ms":589.83,"fonts_ms":576.22,"t_document_ms":17.37,"open_ms":3.21,"t_loaded_ms":590.37,"t_first_draw_ms":778.52,"t_first_frame_ms":802.02,"t_editable_ms":802.02,"rss_mb":109.11,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
```

</details>
