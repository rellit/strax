# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label cold --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| `t_main_ms` | Prozessstart → `main` | 16.3 | 16.8 | 7.6 | 16.9 | 11.4 |
| `t_document_ms` | Datei geladen (eigener Thread) | 17.3 | 17.9 | 8.6 | 17.9 | 12.1 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 17.6 | 18.1 | 8.6 | 18.2 | 12.4 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 47.6 | 50.6 | 39.3 | 55.9 | 42.7 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 50.5 | 53.4 | 42.2 | 58.7 | 45.5 |
| `t_loaded_ms` | Dokument in der Oberfläche | 50.5 | 53.4 | 42.2 | 58.7 | 45.5 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 64.4 | 70.2 | 56.0 | 75.3 | 59.5 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 80.8 | 92.0 | 72.6 | 101.3 | 75.3 |
| `t_editable_ms` | editierbar | 80.8 | 92.0 | 72.6 | 101.3 | 75.3 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 1.0 | 0.9 | 1.1 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.6 | 0.6 | 0.5 | 1.2 | 0.6 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.5 | 24.6 | 24.3 | 24.7 | 24.4 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 80.8 ms – erreicht; p95 92.0 ms – erreicht. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.40,"t_window_ms":45.47,"t_first_redraw_ms":42.70,"t_fonts_ms":12.44,"fonts_ms":0.94,"t_document_ms":12.09,"open_ms":0.58,"t_loaded_ms":45.47,"t_first_draw_ms":59.52,"t_first_frame_ms":75.34,"t_editable_ms":75.34,"rss_mb":24.45,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.78,"t_window_ms":50.75,"t_first_redraw_ms":47.85,"t_fonts_ms":18.25,"fonts_ms":1.03,"t_document_ms":17.80,"open_ms":0.57,"t_loaded_ms":50.75,"t_first_draw_ms":64.86,"t_first_frame_ms":80.63,"t_editable_ms":80.63,"rss_mb":24.58,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.58,"t_window_ms":53.36,"t_first_redraw_ms":50.61,"t_fonts_ms":17.93,"fonts_ms":0.89,"t_document_ms":17.59,"open_ms":0.54,"t_loaded_ms":53.36,"t_first_draw_ms":70.18,"t_first_frame_ms":80.97,"t_editable_ms":80.97,"rss_mb":24.41,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.07,"t_window_ms":49.68,"t_first_redraw_ms":46.89,"t_fonts_ms":17.40,"fonts_ms":0.89,"t_document_ms":17.09,"open_ms":0.57,"t_loaded_ms":49.68,"t_first_draw_ms":67.54,"t_first_frame_ms":92.03,"t_editable_ms":92.03,"rss_mb":24.50,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.73,"t_window_ms":50.64,"t_first_redraw_ms":47.72,"t_fonts_ms":17.75,"fonts_ms":0.93,"t_document_ms":17.78,"open_ms":0.56,"t_loaded_ms":50.64,"t_first_draw_ms":65.17,"t_first_frame_ms":86.99,"t_editable_ms":86.99,"rss_mb":24.48,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.74,"t_window_ms":51.23,"t_first_redraw_ms":48.36,"t_fonts_ms":18.08,"fonts_ms":0.88,"t_document_ms":17.75,"open_ms":0.54,"t_loaded_ms":51.22,"t_first_draw_ms":65.38,"t_first_frame_ms":83.02,"t_editable_ms":83.02,"rss_mb":24.54,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.75,"t_window_ms":50.51,"t_first_redraw_ms":47.64,"t_fonts_ms":18.12,"fonts_ms":0.90,"t_document_ms":17.76,"open_ms":0.54,"t_loaded_ms":50.51,"t_first_draw_ms":64.96,"t_first_frame_ms":88.17,"t_editable_ms":88.17,"rss_mb":24.52,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.82,"t_window_ms":51.77,"t_first_redraw_ms":48.76,"t_fonts_ms":17.83,"fonts_ms":0.91,"t_document_ms":17.91,"open_ms":0.57,"t_loaded_ms":51.77,"t_first_draw_ms":66.15,"t_first_frame_ms":80.30,"t_editable_ms":80.30,"rss_mb":24.46,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.71,"t_window_ms":51.53,"t_first_redraw_ms":48.62,"t_fonts_ms":17.72,"fonts_ms":0.92,"t_document_ms":17.77,"open_ms":0.56,"t_loaded_ms":51.53,"t_first_draw_ms":66.28,"t_first_frame_ms":88.00,"t_editable_ms":88.00,"rss_mb":24.64,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.31,"t_window_ms":42.68,"t_first_redraw_ms":39.84,"t_fonts_ms":9.68,"fonts_ms":0.90,"t_document_ms":9.33,"open_ms":0.55,"t_loaded_ms":42.68,"t_first_draw_ms":57.05,"t_first_frame_ms":76.40,"t_editable_ms":76.40,"rss_mb":24.46,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.74,"t_window_ms":51.64,"t_first_redraw_ms":48.20,"t_fonts_ms":17.80,"fonts_ms":0.96,"t_document_ms":17.84,"open_ms":0.60,"t_loaded_ms":51.64,"t_first_draw_ms":64.18,"t_first_frame_ms":76.19,"t_editable_ms":76.19,"rss_mb":24.59,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.07,"t_window_ms":46.77,"t_first_redraw_ms":43.96,"t_fonts_ms":10.11,"fonts_ms":0.93,"t_document_ms":10.23,"open_ms":0.55,"t_loaded_ms":46.77,"t_first_draw_ms":59.36,"t_first_frame_ms":72.63,"t_editable_ms":72.63,"rss_mb":24.59,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.50,"t_window_ms":45.22,"t_first_redraw_ms":41.93,"t_fonts_ms":9.89,"fonts_ms":0.91,"t_document_ms":9.56,"open_ms":0.58,"t_loaded_ms":45.22,"t_first_draw_ms":63.95,"t_first_frame_ms":76.10,"t_editable_ms":76.10,"rss_mb":24.62,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.35,"t_window_ms":42.20,"t_first_redraw_ms":39.26,"t_fonts_ms":9.38,"fonts_ms":0.92,"t_document_ms":9.43,"open_ms":0.57,"t_loaded_ms":42.20,"t_first_draw_ms":56.39,"t_first_frame_ms":81.63,"t_editable_ms":81.63,"rss_mb":24.67,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.83,"t_window_ms":51.15,"t_first_redraw_ms":48.24,"t_fonts_ms":17.84,"fonts_ms":0.91,"t_document_ms":17.84,"open_ms":0.51,"t_loaded_ms":51.15,"t_first_draw_ms":64.66,"t_first_frame_ms":81.55,"t_editable_ms":81.55,"rss_mb":24.34,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.87,"t_window_ms":50.59,"t_first_redraw_ms":47.63,"t_fonts_ms":17.86,"fonts_ms":0.90,"t_document_ms":17.89,"open_ms":0.53,"t_loaded_ms":50.59,"t_first_draw_ms":63.31,"t_first_frame_ms":84.13,"t_editable_ms":84.13,"rss_mb":24.58,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.60,"t_window_ms":42.59,"t_first_redraw_ms":39.62,"t_fonts_ms":8.60,"fonts_ms":0.92,"t_document_ms":8.63,"open_ms":0.54,"t_loaded_ms":42.59,"t_first_draw_ms":56.00,"t_first_frame_ms":78.56,"t_editable_ms":78.56,"rss_mb":24.56,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.11,"t_window_ms":43.24,"t_first_redraw_ms":40.46,"t_fonts_ms":9.47,"fonts_ms":0.91,"t_document_ms":9.10,"open_ms":0.54,"t_loaded_ms":43.24,"t_first_draw_ms":56.01,"t_first_frame_ms":79.44,"t_editable_ms":79.44,"rss_mb":24.38,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.34,"t_window_ms":58.68,"t_first_redraw_ms":55.85,"t_fonts_ms":10.53,"fonts_ms":1.09,"t_document_ms":10.74,"open_ms":1.25,"t_loaded_ms":58.68,"t_first_draw_ms":75.30,"t_first_frame_ms":101.26,"t_editable_ms":101.26,"rss_mb":24.53,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":15.37,"t_window_ms":49.53,"t_first_redraw_ms":46.68,"t_fonts_ms":16.73,"fonts_ms":0.91,"t_document_ms":16.41,"open_ms":0.58,"t_loaded_ms":49.53,"t_first_draw_ms":62.34,"t_first_frame_ms":78.41,"t_editable_ms":78.41,"rss_mb":24.52,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
