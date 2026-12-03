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
| Oberflächenschrift | Adwaita Sans |
| t0-Quelle | harness |
| Datei | `testdata/generated/log-100k.log` (102433 Bytes, 996 Zeilen) |
| Läufe | 20 |
| Programm | 11701752 Bytes, Commit 1256bbd (mit lokalen Änderungen) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.6 | 1.7 | 1.5 | 1.8 | 1.6 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.1 | 2.2 | 2.0 | 2.3 | 2.1 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.5 | 2.6 | 2.4 | 2.7 | 2.5 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 31.0 | 34.0 | 29.8 | 36.5 | 30.2 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 33.8 | 36.8 | 32.8 | 39.3 | 33.0 |
| `t_loaded_ms` | Dokument in der Oberfläche | 33.8 | 36.8 | 32.8 | 39.3 | 33.0 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 45.1 | 55.5 | 35.3 | 71.1 | 44.9 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 61.4 | 78.4 | 49.2 | 92.0 | 64.1 |
| `t_editable_ms` | editierbar | 61.4 | 78.4 | 49.2 | 92.0 | 64.1 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.8 | 0.9 | 0.8 | 0.9 | 0.8 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.3 | 0.4 | 0.3 | 0.5 | 0.5 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.7 | 24.8 | 24.3 | 24.8 | 24.7 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 61.4 ms – erreicht; p95 78.4 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.55,"t_window_ms":33.05,"t_first_redraw_ms":30.21,"t_fonts_ms":2.49,"fonts_ms":0.85,"t_document_ms":2.12,"open_ms":0.47,"t_loaded_ms":33.05,"t_first_draw_ms":44.87,"t_first_frame_ms":64.06,"t_editable_ms":64.06,"rss_mb":24.70,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.55,"t_window_ms":33.22,"t_first_redraw_ms":30.49,"t_fonts_ms":2.51,"fonts_ms":0.86,"t_document_ms":2.03,"open_ms":0.36,"t_loaded_ms":33.22,"t_first_draw_ms":52.62,"t_first_frame_ms":78.41,"t_editable_ms":78.41,"rss_mb":24.62,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.58,"t_window_ms":34.12,"t_first_redraw_ms":31.35,"t_fonts_ms":2.52,"fonts_ms":0.85,"t_document_ms":2.15,"open_ms":0.28,"t_loaded_ms":34.12,"t_first_draw_ms":50.12,"t_first_frame_ms":75.85,"t_editable_ms":75.85,"rss_mb":24.52,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.58,"t_window_ms":34.13,"t_first_redraw_ms":31.36,"t_fonts_ms":2.58,"fonts_ms":0.91,"t_document_ms":2.17,"open_ms":0.28,"t_loaded_ms":34.13,"t_first_draw_ms":47.75,"t_first_frame_ms":73.59,"t_editable_ms":73.59,"rss_mb":24.66,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.53,"t_window_ms":32.79,"t_first_redraw_ms":29.84,"t_fonts_ms":2.45,"fonts_ms":0.82,"t_document_ms":2.07,"open_ms":0.28,"t_loaded_ms":32.79,"t_first_draw_ms":51.53,"t_first_frame_ms":76.49,"t_editable_ms":76.49,"rss_mb":24.33,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.76,"t_window_ms":34.11,"t_first_redraw_ms":31.26,"t_fonts_ms":2.69,"fonts_ms":0.82,"t_document_ms":2.31,"open_ms":0.28,"t_loaded_ms":34.11,"t_first_draw_ms":45.19,"t_first_frame_ms":56.05,"t_editable_ms":56.05,"rss_mb":24.66,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.66,"t_window_ms":33.90,"t_first_redraw_ms":31.13,"t_fonts_ms":2.61,"fonts_ms":0.87,"t_document_ms":2.13,"open_ms":0.36,"t_loaded_ms":33.90,"t_first_draw_ms":45.07,"t_first_frame_ms":59.72,"t_editable_ms":59.72,"rss_mb":24.61,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.57,"t_window_ms":33.09,"t_first_redraw_ms":30.31,"t_fonts_ms":2.51,"fonts_ms":0.84,"t_document_ms":2.13,"open_ms":0.28,"t_loaded_ms":33.08,"t_first_draw_ms":35.83,"t_first_frame_ms":51.69,"t_editable_ms":51.69,"rss_mb":24.75,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.52,"t_window_ms":36.78,"t_first_redraw_ms":34.02,"t_fonts_ms":2.52,"fonts_ms":0.92,"t_document_ms":2.10,"open_ms":0.31,"t_loaded_ms":36.78,"t_first_draw_ms":47.36,"t_first_frame_ms":61.22,"t_editable_ms":61.22,"rss_mb":24.67,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.59,"t_window_ms":33.61,"t_first_redraw_ms":30.83,"t_fonts_ms":2.63,"fonts_ms":0.78,"t_document_ms":2.12,"open_ms":0.28,"t_loaded_ms":33.61,"t_first_draw_ms":37.51,"t_first_frame_ms":51.41,"t_editable_ms":51.41,"rss_mb":24.57,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.57,"t_window_ms":34.01,"t_first_redraw_ms":31.17,"t_fonts_ms":2.54,"fonts_ms":0.88,"t_document_ms":2.13,"open_ms":0.30,"t_loaded_ms":34.01,"t_first_draw_ms":44.50,"t_first_frame_ms":63.96,"t_editable_ms":63.96,"rss_mb":24.77,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.59,"t_window_ms":33.38,"t_first_redraw_ms":30.53,"t_fonts_ms":2.50,"fonts_ms":0.83,"t_document_ms":2.13,"open_ms":0.27,"t_loaded_ms":33.38,"t_first_draw_ms":44.59,"t_first_frame_ms":60.43,"t_editable_ms":60.43,"rss_mb":24.72,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.56,"t_window_ms":39.27,"t_first_redraw_ms":36.55,"t_fonts_ms":2.52,"fonts_ms":0.88,"t_document_ms":2.00,"open_ms":0.35,"t_loaded_ms":39.27,"t_first_draw_ms":55.47,"t_first_frame_ms":78.16,"t_editable_ms":78.16,"rss_mb":24.65,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.53,"t_window_ms":33.30,"t_first_redraw_ms":30.53,"t_fonts_ms":2.45,"fonts_ms":0.84,"t_document_ms":1.98,"open_ms":0.35,"t_loaded_ms":33.30,"t_first_draw_ms":37.43,"t_first_frame_ms":59.20,"t_editable_ms":59.20,"rss_mb":24.82,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.55,"t_window_ms":33.76,"t_first_redraw_ms":30.99,"t_fonts_ms":2.46,"fonts_ms":0.83,"t_document_ms":2.08,"open_ms":0.28,"t_loaded_ms":33.76,"t_first_draw_ms":44.99,"t_first_frame_ms":58.88,"t_editable_ms":58.88,"rss_mb":24.59,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.56,"t_window_ms":32.90,"t_first_redraw_ms":30.15,"t_fonts_ms":2.46,"fonts_ms":0.82,"t_document_ms":2.09,"open_ms":0.28,"t_loaded_ms":32.90,"t_first_draw_ms":44.39,"t_first_frame_ms":61.66,"t_editable_ms":61.66,"rss_mb":24.52,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.56,"t_window_ms":33.11,"t_first_redraw_ms":30.36,"t_fonts_ms":2.43,"fonts_ms":0.78,"t_document_ms":2.10,"open_ms":0.28,"t_loaded_ms":33.11,"t_first_draw_ms":35.33,"t_first_frame_ms":49.23,"t_editable_ms":49.23,"rss_mb":24.78,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.59,"t_window_ms":35.65,"t_first_redraw_ms":32.58,"t_fonts_ms":2.55,"fonts_ms":0.87,"t_document_ms":2.05,"open_ms":0.35,"t_loaded_ms":35.65,"t_first_draw_ms":71.12,"t_first_frame_ms":92.00,"t_editable_ms":92.00,"rss_mb":24.78,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.53,"t_window_ms":34.35,"t_first_redraw_ms":31.51,"t_fonts_ms":2.46,"fonts_ms":0.83,"t_document_ms":2.10,"open_ms":0.29,"t_loaded_ms":34.35,"t_first_draw_ms":51.36,"t_first_frame_ms":75.85,"t_editable_ms":75.85,"rss_mb":24.49,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.54,"t_window_ms":34.00,"t_first_redraw_ms":31.08,"t_fonts_ms":2.60,"fonts_ms":0.79,"t_document_ms":2.11,"open_ms":0.29,"t_loaded_ms":34.00,"t_first_draw_ms":45.49,"t_first_frame_ms":57.64,"t_editable_ms":57.64,"rss_mb":24.38,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
