# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --file testdata/generated/log-100k.log`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Datei | `testdata/generated/log-100k.log` (102433 Bytes, 996 Zeilen) |
| Läufe | 20 |
| Programm | 10582264 Bytes, Commit b250f38 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.5 | 1.6 | 1.5 | 1.7 | 1.6 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.0 | 2.1 | 1.9 | 2.2 | 2.1 |
| `t_fonts_ms` | Schriftdatenbank fertig (eigener Thread) | 23.1 | 23.7 | 22.1 | 23.9 | 23.0 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 29.4 | 33.5 | 28.6 | 34.5 | 30.1 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 32.3 | 36.5 | 31.5 | 37.3 | 33.2 |
| `t_loaded_ms` | Dokument in der Oberfläche | 32.3 | 36.5 | 31.5 | 37.3 | 33.2 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 43.0 | 51.4 | 35.8 | 51.6 | 37.6 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 69.1 | 76.5 | 48.8 | 76.9 | 50.2 |
| `t_editable_ms` | editierbar | 69.1 | 76.5 | 48.8 | 76.9 | 50.2 |
| `fonts_ms` | Dauer Schriftsuche (Systemschriften einlesen) | 21.4 | 22.1 | 20.5 | 22.1 | 21.3 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.2 | 0.3 | 0.2 | 0.3 | 0.2 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.1 | 24.1 | 23.7 | 24.3 | 23.9 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 69.1 ms – erreicht; p95 76.5 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.59,"t_window_ms":33.25,"t_first_redraw_ms":30.09,"t_fonts_ms":22.97,"fonts_ms":21.29,"t_document_ms":2.09,"open_ms":0.25,"t_loaded_ms":33.25,"t_first_draw_ms":37.59,"t_first_frame_ms":50.25,"t_editable_ms":50.25,"rss_mb":23.92,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.52,"t_window_ms":31.46,"t_first_redraw_ms":28.58,"t_fonts_ms":22.74,"fonts_ms":21.11,"t_document_ms":2.10,"open_ms":0.28,"t_loaded_ms":31.46,"t_first_draw_ms":43.04,"t_first_frame_ms":68.99,"t_editable_ms":68.99,"rss_mb":23.86,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.56,"t_window_ms":32.03,"t_first_redraw_ms":29.07,"t_fonts_ms":23.50,"fonts_ms":21.84,"t_document_ms":2.06,"open_ms":0.24,"t_loaded_ms":32.03,"t_first_draw_ms":51.35,"t_first_frame_ms":76.93,"t_editable_ms":76.93,"rss_mb":24.05,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.52,"t_window_ms":31.96,"t_first_redraw_ms":29.07,"t_fonts_ms":22.28,"fonts_ms":20.66,"t_document_ms":2.02,"open_ms":0.25,"t_loaded_ms":31.96,"t_first_draw_ms":35.81,"t_first_frame_ms":48.79,"t_editable_ms":48.79,"rss_mb":24.13,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.51,"t_window_ms":32.04,"t_first_redraw_ms":29.23,"t_fonts_ms":22.10,"fonts_ms":20.50,"t_document_ms":2.01,"open_ms":0.24,"t_loaded_ms":32.04,"t_first_draw_ms":42.87,"t_first_frame_ms":69.15,"t_editable_ms":69.15,"rss_mb":23.84,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.52,"t_window_ms":31.73,"t_first_redraw_ms":28.89,"t_fonts_ms":23.22,"fonts_ms":21.60,"t_document_ms":2.05,"open_ms":0.27,"t_loaded_ms":31.73,"t_first_draw_ms":37.60,"t_first_frame_ms":51.32,"t_editable_ms":51.32,"rss_mb":24.13,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.55,"t_window_ms":31.70,"t_first_redraw_ms":28.79,"t_fonts_ms":22.55,"fonts_ms":20.90,"t_document_ms":2.05,"open_ms":0.23,"t_loaded_ms":31.70,"t_first_draw_ms":41.84,"t_first_frame_ms":62.00,"t_editable_ms":62.00,"rss_mb":24.27,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.53,"t_window_ms":32.32,"t_first_redraw_ms":29.50,"t_fonts_ms":22.60,"fonts_ms":20.97,"t_document_ms":1.92,"open_ms":0.28,"t_loaded_ms":32.32,"t_first_draw_ms":42.85,"t_first_frame_ms":58.34,"t_editable_ms":58.34,"rss_mb":24.03,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.54,"t_window_ms":31.98,"t_first_redraw_ms":29.13,"t_fonts_ms":22.35,"fonts_ms":20.72,"t_document_ms":2.03,"open_ms":0.24,"t_loaded_ms":31.98,"t_first_draw_ms":42.59,"t_first_frame_ms":60.29,"t_editable_ms":60.29,"rss_mb":24.06,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.53,"t_window_ms":31.74,"t_first_redraw_ms":28.85,"t_fonts_ms":22.92,"fonts_ms":21.30,"t_document_ms":2.03,"open_ms":0.24,"t_loaded_ms":31.74,"t_first_draw_ms":41.59,"t_first_frame_ms":60.91,"t_editable_ms":60.91,"rss_mb":23.87,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.68,"t_window_ms":34.40,"t_first_redraw_ms":31.46,"t_fonts_ms":23.56,"fonts_ms":21.79,"t_document_ms":2.21,"open_ms":0.26,"t_loaded_ms":34.40,"t_first_draw_ms":38.78,"t_first_frame_ms":50.02,"t_editable_ms":50.02,"rss_mb":23.88,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.59,"t_window_ms":32.37,"t_first_redraw_ms":29.40,"t_fonts_ms":23.35,"fonts_ms":21.51,"t_document_ms":2.09,"open_ms":0.25,"t_loaded_ms":32.37,"t_first_draw_ms":42.81,"t_first_frame_ms":68.66,"t_editable_ms":68.66,"rss_mb":24.12,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.53,"t_window_ms":33.43,"t_first_redraw_ms":30.62,"t_fonts_ms":23.68,"fonts_ms":22.05,"t_document_ms":2.03,"open_ms":0.24,"t_loaded_ms":33.43,"t_first_draw_ms":50.98,"t_first_frame_ms":76.41,"t_editable_ms":76.41,"rss_mb":23.99,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.56,"t_window_ms":36.45,"t_first_redraw_ms":33.46,"t_fonts_ms":23.30,"fonts_ms":21.65,"t_document_ms":2.06,"open_ms":0.24,"t_loaded_ms":36.45,"t_first_draw_ms":50.14,"t_first_frame_ms":73.76,"t_editable_ms":73.76,"rss_mb":24.02,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.54,"t_window_ms":32.92,"t_first_redraw_ms":30.13,"t_fonts_ms":23.20,"fonts_ms":21.41,"t_document_ms":2.04,"open_ms":0.26,"t_loaded_ms":32.92,"t_first_draw_ms":50.44,"t_first_frame_ms":76.55,"t_editable_ms":76.55,"rss_mb":24.08,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.52,"t_window_ms":37.33,"t_first_redraw_ms":34.54,"t_fonts_ms":23.38,"fonts_ms":21.76,"t_document_ms":2.05,"open_ms":0.26,"t_loaded_ms":37.32,"t_first_draw_ms":48.02,"t_first_frame_ms":74.18,"t_editable_ms":74.18,"rss_mb":24.07,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.54,"t_window_ms":33.34,"t_first_redraw_ms":30.55,"t_fonts_ms":22.77,"fonts_ms":21.14,"t_document_ms":2.03,"open_ms":0.24,"t_loaded_ms":33.34,"t_first_draw_ms":51.59,"t_first_frame_ms":76.29,"t_editable_ms":76.29,"rss_mb":23.70,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.53,"t_window_ms":32.75,"t_first_redraw_ms":29.90,"t_fonts_ms":23.24,"fonts_ms":21.47,"t_document_ms":2.05,"open_ms":0.27,"t_loaded_ms":32.75,"t_first_draw_ms":47.79,"t_first_frame_ms":73.72,"t_editable_ms":73.72,"rss_mb":24.09,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.55,"t_window_ms":34.57,"t_first_redraw_ms":31.82,"t_fonts_ms":23.00,"fonts_ms":21.35,"t_document_ms":2.05,"open_ms":0.24,"t_loaded_ms":34.57,"t_first_draw_ms":50.83,"t_first_frame_ms":76.25,"t_editable_ms":76.25,"rss_mb":24.12,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.55,"t_window_ms":31.80,"t_first_redraw_ms":28.99,"t_fonts_ms":23.86,"fonts_ms":22.07,"t_document_ms":2.04,"open_ms":0.24,"t_loaded_ms":31.80,"t_first_draw_ms":47.94,"t_first_frame_ms":74.00,"t_editable_ms":74.00,"rss_mb":24.10,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
```

</details>
