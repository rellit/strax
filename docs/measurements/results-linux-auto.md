# Startzeit: linux / auto

Erzeugt mit `cargo xtask bench-startup --renderer auto --runs 20`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-03 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über Wayland |
| Renderer | tiny-skia (angefordert: auto) |
| wgpu-Backend | – |
| Adapter | – (Quelle: –) |
| Schrift | JetBrains Mono |
| Oberflächenschrift | Adwaita Sans |
| t0-Quelle | harness |
| Datei | `testdata/generated/utf8-100k.txt` (102402 Bytes, 1475 Zeilen) |
| Läufe | 20 |
| Programm | 11701752 Bytes, Commit 1256bbd (mit lokalen Änderungen) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.5 | 1.6 | 1.5 | 1.7 | 1.5 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.2 | 2.3 | 2.1 | 2.4 | 2.2 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.6 | 2.7 | 2.4 | 3.0 | 2.6 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 31.6 | 36.4 | 29.7 | 37.4 | 31.0 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 34.5 | 40.2 | 32.6 | 40.2 | 33.8 |
| `t_loaded_ms` | Dokument in der Oberfläche | 34.5 | 40.2 | 32.5 | 40.2 | 33.8 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 46.5 | 53.6 | 38.0 | 57.7 | 46.4 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 61.8 | 78.2 | 50.6 | 80.9 | 68.2 |
| `t_editable_ms` | editierbar | 61.8 | 78.2 | 50.6 | 80.9 | 68.2 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.8 | 0.8 | 0.8 | 1.2 | 0.8 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.4 | 0.4 | 0.4 | 0.6 | 0.4 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.6 | 24.7 | 24.4 | 24.7 | 24.6 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 61.8 ms – erreicht; p95 78.2 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"auto","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.54,"t_window_ms":33.80,"t_first_redraw_ms":30.99,"t_fonts_ms":2.60,"fonts_ms":0.82,"t_document_ms":2.19,"open_ms":0.40,"t_loaded_ms":33.79,"t_first_draw_ms":46.39,"t_first_frame_ms":68.25,"t_editable_ms":68.25,"rss_mb":24.56,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"auto","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.53,"t_window_ms":34.47,"t_first_redraw_ms":31.58,"t_fonts_ms":2.59,"fonts_ms":0.81,"t_document_ms":2.16,"open_ms":0.38,"t_loaded_ms":34.47,"t_first_draw_ms":46.77,"t_first_frame_ms":59.95,"t_editable_ms":59.95,"rss_mb":24.65,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"auto","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.55,"t_window_ms":34.74,"t_first_redraw_ms":31.94,"t_fonts_ms":2.64,"fonts_ms":0.84,"t_document_ms":2.20,"open_ms":0.40,"t_loaded_ms":34.74,"t_first_draw_ms":46.84,"t_first_frame_ms":61.36,"t_editable_ms":61.36,"rss_mb":24.60,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"auto","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.58,"t_window_ms":33.35,"t_first_redraw_ms":30.57,"t_fonts_ms":2.51,"fonts_ms":0.85,"t_document_ms":2.20,"open_ms":0.36,"t_loaded_ms":33.35,"t_first_draw_ms":45.09,"t_first_frame_ms":63.22,"t_editable_ms":63.22,"rss_mb":24.55,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"auto","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.52,"t_window_ms":33.45,"t_first_redraw_ms":30.65,"t_fonts_ms":2.46,"fonts_ms":0.85,"t_document_ms":2.18,"open_ms":0.40,"t_loaded_ms":33.45,"t_first_draw_ms":46.03,"t_first_frame_ms":59.28,"t_editable_ms":59.28,"rss_mb":24.43,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"auto","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.51,"t_window_ms":33.51,"t_first_redraw_ms":30.59,"t_fonts_ms":2.53,"fonts_ms":0.78,"t_document_ms":2.13,"open_ms":0.37,"t_loaded_ms":33.51,"t_first_draw_ms":45.44,"t_first_frame_ms":60.82,"t_editable_ms":60.82,"rss_mb":24.45,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"auto","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.52,"t_window_ms":33.63,"t_first_redraw_ms":30.71,"t_fonts_ms":2.55,"fonts_ms":0.81,"t_document_ms":2.14,"open_ms":0.38,"t_loaded_ms":33.63,"t_first_draw_ms":45.42,"t_first_frame_ms":62.20,"t_editable_ms":62.20,"rss_mb":24.61,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"auto","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.54,"t_window_ms":33.70,"t_first_redraw_ms":30.87,"t_fonts_ms":2.60,"fonts_ms":0.82,"t_document_ms":2.18,"open_ms":0.39,"t_loaded_ms":33.70,"t_first_draw_ms":48.43,"t_first_frame_ms":73.78,"t_editable_ms":73.78,"rss_mb":24.43,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"auto","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.57,"t_window_ms":34.82,"t_first_redraw_ms":32.03,"t_fonts_ms":2.50,"fonts_ms":0.84,"t_document_ms":2.21,"open_ms":0.36,"t_loaded_ms":34.82,"t_first_draw_ms":46.58,"t_first_frame_ms":59.88,"t_editable_ms":59.88,"rss_mb":24.67,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"auto","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.53,"t_window_ms":32.56,"t_first_redraw_ms":29.70,"t_fonts_ms":2.60,"fonts_ms":0.82,"t_document_ms":2.15,"open_ms":0.37,"t_loaded_ms":32.55,"t_first_draw_ms":53.60,"t_first_frame_ms":78.20,"t_editable_ms":78.20,"rss_mb":24.43,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"auto","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.62,"t_window_ms":35.26,"t_first_redraw_ms":32.45,"t_fonts_ms":2.56,"fonts_ms":0.85,"t_document_ms":2.26,"open_ms":0.38,"t_loaded_ms":35.26,"t_first_draw_ms":38.88,"t_first_frame_ms":51.96,"t_editable_ms":51.96,"rss_mb":24.62,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"auto","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.53,"t_window_ms":34.85,"t_first_redraw_ms":31.89,"t_fonts_ms":2.59,"fonts_ms":0.82,"t_document_ms":2.15,"open_ms":0.38,"t_loaded_ms":34.85,"t_first_draw_ms":46.93,"t_first_frame_ms":66.34,"t_editable_ms":66.34,"rss_mb":24.59,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"auto","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.47,"t_window_ms":34.87,"t_first_redraw_ms":32.04,"t_fonts_ms":2.52,"fonts_ms":0.79,"t_document_ms":2.11,"open_ms":0.38,"t_loaded_ms":34.87,"t_first_draw_ms":40.42,"t_first_frame_ms":55.79,"t_editable_ms":55.79,"rss_mb":24.64,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"auto","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.60,"t_window_ms":33.41,"t_first_redraw_ms":30.51,"t_fonts_ms":2.66,"fonts_ms":0.80,"t_document_ms":2.25,"open_ms":0.38,"t_loaded_ms":33.41,"t_first_draw_ms":47.41,"t_first_frame_ms":68.28,"t_editable_ms":68.28,"rss_mb":24.62,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"auto","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.52,"t_window_ms":34.98,"t_first_redraw_ms":32.21,"t_fonts_ms":2.43,"fonts_ms":0.83,"t_document_ms":2.17,"open_ms":0.38,"t_loaded_ms":34.98,"t_first_draw_ms":37.96,"t_first_frame_ms":50.57,"t_editable_ms":50.57,"rss_mb":24.50,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"auto","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.66,"t_window_ms":40.23,"t_first_redraw_ms":36.35,"t_fonts_ms":3.01,"fonts_ms":1.24,"t_document_ms":2.39,"open_ms":0.60,"t_loaded_ms":40.23,"t_first_draw_ms":57.71,"t_first_frame_ms":80.87,"t_editable_ms":80.87,"rss_mb":24.46,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"auto","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.58,"t_window_ms":35.70,"t_first_redraw_ms":32.89,"t_fonts_ms":2.61,"fonts_ms":0.79,"t_document_ms":2.20,"open_ms":0.37,"t_loaded_ms":35.70,"t_first_draw_ms":49.80,"t_first_frame_ms":74.66,"t_editable_ms":74.66,"rss_mb":24.68,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"auto","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.52,"t_window_ms":34.35,"t_first_redraw_ms":31.56,"t_fonts_ms":2.45,"fonts_ms":0.84,"t_document_ms":2.17,"open_ms":0.36,"t_loaded_ms":34.35,"t_first_draw_ms":47.29,"t_first_frame_ms":61.33,"t_editable_ms":61.33,"rss_mb":24.57,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"auto","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.56,"t_window_ms":34.47,"t_first_redraw_ms":31.72,"t_fonts_ms":2.49,"fonts_ms":0.83,"t_document_ms":2.19,"open_ms":0.36,"t_loaded_ms":34.47,"t_first_draw_ms":38.31,"t_first_frame_ms":51.43,"t_editable_ms":51.43,"rss_mb":24.52,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"auto","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.54,"t_window_ms":40.18,"t_first_redraw_ms":37.37,"t_fonts_ms":2.49,"fonts_ms":0.85,"t_document_ms":2.17,"open_ms":0.36,"t_loaded_ms":40.18,"t_first_draw_ms":44.31,"t_first_frame_ms":69.57,"t_editable_ms":69.57,"rss_mb":24.37,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
