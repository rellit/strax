# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Datei | `testdata/generated/utf8-100k.txt` (102402 Bytes, 1475 Zeilen) |
| Läufe | 20 |
| Programm | 11701752 Bytes, Commit 1256bbd (mit lokalen Änderungen) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.6 | 1.7 | 1.6 | 2.8 | 1.6 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.2 | 2.3 | 2.1 | 3.5 | 2.2 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.6 | 2.7 | 2.5 | 4.1 | 2.5 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 30.4 | 32.8 | 29.1 | 34.0 | 29.6 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 33.3 | 35.6 | 32.0 | 37.1 | 32.5 |
| `t_loaded_ms` | Dokument in der Oberfläche | 33.3 | 35.6 | 32.0 | 37.1 | 32.5 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 45.4 | 53.5 | 36.9 | 54.1 | 44.9 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 58.8 | 73.5 | 49.5 | 76.4 | 64.6 |
| `t_editable_ms` | editierbar | 58.8 | 73.5 | 49.5 | 76.4 | 64.6 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.8 | 1.2 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.4 | 0.5 | 0.4 | 0.5 | 0.4 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.4 | 24.5 | 24.2 | 24.5 | 24.3 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 58.8 ms – erreicht; p95 73.5 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.58,"t_window_ms":32.54,"t_first_redraw_ms":29.61,"t_fonts_ms":2.52,"fonts_ms":0.86,"t_document_ms":2.21,"open_ms":0.38,"t_loaded_ms":32.54,"t_first_draw_ms":44.94,"t_first_frame_ms":64.58,"t_editable_ms":64.58,"rss_mb":24.30,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.58,"t_window_ms":33.39,"t_first_redraw_ms":30.48,"t_fonts_ms":2.54,"fonts_ms":0.87,"t_document_ms":2.14,"open_ms":0.47,"t_loaded_ms":33.39,"t_first_draw_ms":45.69,"t_first_frame_ms":60.75,"t_editable_ms":60.75,"rss_mb":24.38,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.60,"t_window_ms":33.40,"t_first_redraw_ms":30.56,"t_fonts_ms":2.54,"fonts_ms":0.84,"t_document_ms":2.23,"open_ms":0.36,"t_loaded_ms":33.40,"t_first_draw_ms":37.62,"t_first_frame_ms":50.28,"t_editable_ms":50.28,"rss_mb":24.40,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.58,"t_window_ms":33.04,"t_first_redraw_ms":30.16,"t_fonts_ms":2.66,"fonts_ms":0.82,"t_document_ms":2.21,"open_ms":0.38,"t_loaded_ms":33.04,"t_first_draw_ms":44.40,"t_first_frame_ms":63.36,"t_editable_ms":63.36,"rss_mb":24.43,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.63,"t_window_ms":33.08,"t_first_redraw_ms":30.30,"t_fonts_ms":2.59,"fonts_ms":0.88,"t_document_ms":2.16,"open_ms":0.42,"t_loaded_ms":33.08,"t_first_draw_ms":39.53,"t_first_frame_ms":52.00,"t_editable_ms":52.00,"rss_mb":24.39,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.58,"t_window_ms":32.62,"t_first_redraw_ms":29.76,"t_fonts_ms":2.63,"fonts_ms":0.81,"t_document_ms":2.19,"open_ms":0.37,"t_loaded_ms":32.62,"t_first_draw_ms":44.30,"t_first_frame_ms":66.20,"t_editable_ms":66.20,"rss_mb":24.30,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.61,"t_window_ms":33.59,"t_first_redraw_ms":30.68,"t_fonts_ms":2.55,"fonts_ms":0.86,"t_document_ms":2.12,"open_ms":0.40,"t_loaded_ms":33.59,"t_first_draw_ms":46.49,"t_first_frame_ms":62.35,"t_editable_ms":62.35,"rss_mb":24.30,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.63,"t_window_ms":32.40,"t_first_redraw_ms":29.51,"t_fonts_ms":2.60,"fonts_ms":0.87,"t_document_ms":2.32,"open_ms":0.37,"t_loaded_ms":32.40,"t_first_draw_ms":37.01,"t_first_frame_ms":58.11,"t_editable_ms":58.11,"rss_mb":24.34,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.59,"t_window_ms":31.96,"t_first_redraw_ms":29.13,"t_fonts_ms":2.53,"fonts_ms":0.85,"t_document_ms":2.24,"open_ms":0.37,"t_loaded_ms":31.96,"t_first_draw_ms":50.74,"t_first_frame_ms":76.36,"t_editable_ms":76.36,"rss_mb":24.41,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.58,"t_window_ms":32.97,"t_first_redraw_ms":30.08,"t_fonts_ms":2.56,"fonts_ms":0.88,"t_document_ms":2.12,"open_ms":0.43,"t_loaded_ms":32.97,"t_first_draw_ms":45.06,"t_first_frame_ms":62.34,"t_editable_ms":62.34,"rss_mb":24.41,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"t_window_ms":33.70,"t_first_redraw_ms":30.88,"t_fonts_ms":2.62,"fonts_ms":0.86,"t_document_ms":2.17,"open_ms":0.40,"t_loaded_ms":33.70,"t_first_draw_ms":36.89,"t_first_frame_ms":49.55,"t_editable_ms":49.55,"rss_mb":24.47,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.61,"t_window_ms":32.87,"t_first_redraw_ms":29.93,"t_fonts_ms":2.55,"fonts_ms":0.84,"t_document_ms":2.25,"open_ms":0.37,"t_loaded_ms":32.87,"t_first_draw_ms":44.54,"t_first_frame_ms":55.21,"t_editable_ms":55.21,"rss_mb":24.43,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.64,"t_window_ms":34.59,"t_first_redraw_ms":31.72,"t_fonts_ms":2.61,"fonts_ms":0.87,"t_document_ms":2.17,"open_ms":0.41,"t_loaded_ms":34.59,"t_first_draw_ms":46.66,"t_first_frame_ms":59.25,"t_editable_ms":59.25,"rss_mb":24.51,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.65,"t_window_ms":32.86,"t_first_redraw_ms":30.04,"t_fonts_ms":2.63,"fonts_ms":0.87,"t_document_ms":2.32,"open_ms":0.37,"t_loaded_ms":32.86,"t_first_draw_ms":37.33,"t_first_frame_ms":50.98,"t_editable_ms":50.98,"rss_mb":24.19,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.59,"t_window_ms":33.65,"t_first_redraw_ms":30.81,"t_fonts_ms":2.53,"fonts_ms":0.84,"t_document_ms":2.22,"open_ms":0.36,"t_loaded_ms":33.65,"t_first_draw_ms":54.15,"t_first_frame_ms":73.49,"t_editable_ms":73.49,"rss_mb":24.41,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.61,"t_window_ms":34.05,"t_first_redraw_ms":31.08,"t_fonts_ms":2.58,"fonts_ms":0.87,"t_document_ms":2.25,"open_ms":0.37,"t_loaded_ms":34.05,"t_first_draw_ms":46.35,"t_first_frame_ms":58.40,"t_editable_ms":58.40,"rss_mb":24.27,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.63,"t_window_ms":33.28,"t_first_redraw_ms":30.37,"t_fonts_ms":2.61,"fonts_ms":0.85,"t_document_ms":2.30,"open_ms":0.38,"t_loaded_ms":33.28,"t_first_draw_ms":45.83,"t_first_frame_ms":56.54,"t_editable_ms":56.54,"rss_mb":24.44,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.62,"t_window_ms":34.13,"t_first_redraw_ms":31.34,"t_fonts_ms":2.63,"fonts_ms":0.92,"t_document_ms":2.18,"open_ms":0.45,"t_loaded_ms":34.12,"t_first_draw_ms":46.52,"t_first_frame_ms":57.34,"t_editable_ms":57.34,"rss_mb":24.33,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.77,"t_window_ms":35.58,"t_first_redraw_ms":32.83,"t_fonts_ms":4.12,"fonts_ms":1.21,"t_document_ms":3.46,"open_ms":0.51,"t_loaded_ms":35.58,"t_first_draw_ms":47.46,"t_first_frame_ms":58.21,"t_editable_ms":58.21,"rss_mb":24.30,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.58,"t_window_ms":37.09,"t_first_redraw_ms":33.97,"t_fonts_ms":2.68,"fonts_ms":0.82,"t_document_ms":2.10,"open_ms":0.42,"t_loaded_ms":37.09,"t_first_draw_ms":53.51,"t_first_frame_ms":70.04,"t_editable_ms":70.04,"rss_mb":24.36,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
