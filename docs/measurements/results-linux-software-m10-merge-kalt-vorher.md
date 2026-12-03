# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m10-merge-kalt-vorher --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-03 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über X11 (`DISPLAY=:77`) |
| Renderer | tiny-skia (angefordert: software) |
| wgpu-Backend | – |
| Adapter | – (Quelle: –) |
| Schrift | JetBrains Mono |
| Oberflächenschrift | Adwaita Sans |
| t0-Quelle | harness |
| Datei | `testdata/generated/utf8-100k.txt` (102402 Bytes, 1475 Zeilen) |
| Sitzung | keine (eigener leerer Datenordner) |
| Einstellungen | settings.toml aus der Vorlage, unverändert (eigener Ordner unter `target/`) |
| Läufe | 20 |
| Programm | 14332488 Bytes, Commit 3517ff7 (vor der neuen Oberfläche und vor M11) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 16.4 | 16.5 | 8.0 | 16.6 | 16.3 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 17.8 | 17.9 | 9.5 | 18.0 | 17.8 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 17.5 | 17.6 | 9.2 | 17.7 | 17.5 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 29.2 | 29.4 | 20.8 | 29.5 | 29.3 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 39.8 | 40.1 | 31.2 | 40.1 | 39.9 |
| `t_loaded_ms` | Dokument in der Oberfläche | 29.0 | 29.2 | 20.6 | 29.3 | 29.1 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 30.8 | 31.0 | 22.4 | 31.1 | 30.9 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 39.8 | 40.1 | 31.2 | 40.1 | 39.9 |
| `t_editable_ms` | editierbar | 39.8 | 40.1 | 31.2 | 40.1 | 39.9 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.0 | 1.0 | 0.9 | 1.0 | 1.0 |
| `open_ms` | Dauer Datei laden und dekodieren | 1.3 | 1.3 | 1.2 | 1.3 | 1.3 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 21.2 | 21.4 | 20.8 | 21.5 | 21.3 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 39.8 ms – erreicht; p95 40.1 ms – erreicht. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.29,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":39.88,"t_first_redraw_ms":29.27,"t_fonts_ms":17.46,"fonts_ms":0.96,"t_document_ms":17.79,"open_ms":1.28,"t_loaded_ms":29.09,"t_first_draw_ms":30.85,"t_first_frame_ms":39.91,"t_editable_ms":39.91,"rss_mb":21.30,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.29,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":39.75,"t_first_redraw_ms":29.15,"t_fonts_ms":17.45,"fonts_ms":0.98,"t_document_ms":17.78,"open_ms":1.30,"t_loaded_ms":28.97,"t_first_draw_ms":30.78,"t_first_frame_ms":39.78,"t_editable_ms":39.78,"rss_mb":21.21,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.28,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":39.80,"t_first_redraw_ms":29.10,"t_fonts_ms":17.41,"fonts_ms":0.95,"t_document_ms":17.73,"open_ms":1.25,"t_loaded_ms":28.91,"t_first_draw_ms":30.71,"t_first_frame_ms":39.83,"t_editable_ms":39.83,"rss_mb":20.99,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.38,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":39.63,"t_first_redraw_ms":29.21,"t_fonts_ms":17.52,"fonts_ms":0.97,"t_document_ms":17.85,"open_ms":1.28,"t_loaded_ms":29.01,"t_first_draw_ms":30.79,"t_first_frame_ms":39.66,"t_editable_ms":39.66,"rss_mb":21.14,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.46,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":39.96,"t_first_redraw_ms":29.40,"t_fonts_ms":17.60,"fonts_ms":0.96,"t_document_ms":17.92,"open_ms":1.26,"t_loaded_ms":29.22,"t_first_draw_ms":31.03,"t_first_frame_ms":39.99,"t_editable_ms":39.99,"rss_mb":21.29,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.14,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":31.42,"t_first_redraw_ms":20.90,"t_fonts_ms":9.26,"fonts_ms":0.95,"t_document_ms":9.58,"open_ms":1.25,"t_loaded_ms":20.70,"t_first_draw_ms":22.51,"t_first_frame_ms":31.45,"t_editable_ms":31.45,"rss_mb":20.82,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.03,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":31.21,"t_first_redraw_ms":20.78,"t_fonts_ms":9.20,"fonts_ms":0.99,"t_document_ms":9.53,"open_ms":1.30,"t_loaded_ms":20.58,"t_first_draw_ms":22.36,"t_first_frame_ms":31.23,"t_editable_ms":31.23,"rss_mb":21.21,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.40,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":40.11,"t_first_redraw_ms":29.54,"t_fonts_ms":17.54,"fonts_ms":0.96,"t_document_ms":17.86,"open_ms":1.27,"t_loaded_ms":29.33,"t_first_draw_ms":31.15,"t_first_frame_ms":40.14,"t_editable_ms":40.14,"rss_mb":21.22,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.43,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":39.80,"t_first_redraw_ms":29.25,"t_fonts_ms":17.58,"fonts_ms":0.97,"t_document_ms":17.92,"open_ms":1.28,"t_loaded_ms":29.05,"t_first_draw_ms":30.84,"t_first_frame_ms":39.82,"t_editable_ms":39.82,"rss_mb":21.32,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.27,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":39.67,"t_first_redraw_ms":29.09,"t_fonts_ms":17.43,"fonts_ms":0.98,"t_document_ms":17.79,"open_ms":1.31,"t_loaded_ms":28.90,"t_first_draw_ms":30.70,"t_first_frame_ms":39.69,"t_editable_ms":39.69,"rss_mb":21.18,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":15.61,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":39.11,"t_first_redraw_ms":28.63,"t_fonts_ms":16.76,"fonts_ms":0.97,"t_document_ms":17.08,"open_ms":1.27,"t_loaded_ms":28.43,"t_first_draw_ms":30.21,"t_first_frame_ms":39.14,"t_editable_ms":39.14,"rss_mb":21.01,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.38,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":39.64,"t_first_redraw_ms":29.16,"t_fonts_ms":17.52,"fonts_ms":0.95,"t_document_ms":17.84,"open_ms":1.25,"t_loaded_ms":28.97,"t_first_draw_ms":30.77,"t_first_frame_ms":39.67,"t_editable_ms":39.67,"rss_mb":21.02,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.38,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":39.58,"t_first_redraw_ms":29.19,"t_fonts_ms":17.54,"fonts_ms":0.97,"t_document_ms":17.86,"open_ms":1.28,"t_loaded_ms":28.99,"t_first_draw_ms":30.77,"t_first_frame_ms":39.61,"t_editable_ms":39.61,"rss_mb":21.20,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.44,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":40.02,"t_first_redraw_ms":29.42,"t_fonts_ms":17.61,"fonts_ms":0.98,"t_document_ms":17.94,"open_ms":1.30,"t_loaded_ms":29.22,"t_first_draw_ms":31.04,"t_first_frame_ms":40.05,"t_editable_ms":40.05,"rss_mb":21.41,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.32,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":39.83,"t_first_redraw_ms":29.20,"t_fonts_ms":17.45,"fonts_ms":0.96,"t_document_ms":17.79,"open_ms":1.27,"t_loaded_ms":29.02,"t_first_draw_ms":30.90,"t_first_frame_ms":39.85,"t_editable_ms":39.85,"rss_mb":21.23,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.57,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":39.96,"t_first_redraw_ms":29.35,"t_fonts_ms":17.69,"fonts_ms":0.95,"t_document_ms":18.03,"open_ms":1.27,"t_loaded_ms":29.16,"t_first_draw_ms":30.95,"t_first_frame_ms":39.99,"t_editable_ms":39.99,"rss_mb":21.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.37,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":39.90,"t_first_redraw_ms":29.23,"t_fonts_ms":17.52,"fonts_ms":0.97,"t_document_ms":17.87,"open_ms":1.30,"t_loaded_ms":29.04,"t_first_draw_ms":30.91,"t_first_frame_ms":39.93,"t_editable_ms":39.93,"rss_mb":21.07,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.40,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":40.06,"t_first_redraw_ms":29.37,"t_fonts_ms":17.58,"fonts_ms":0.98,"t_document_ms":17.89,"open_ms":1.28,"t_loaded_ms":29.17,"t_first_draw_ms":30.98,"t_first_frame_ms":40.08,"t_editable_ms":40.08,"rss_mb":21.24,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.34,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":39.63,"t_first_redraw_ms":29.12,"t_fonts_ms":17.51,"fonts_ms":0.99,"t_document_ms":17.84,"open_ms":1.30,"t_loaded_ms":28.93,"t_first_draw_ms":30.72,"t_first_frame_ms":39.66,"t_editable_ms":39.66,"rss_mb":21.51,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.31,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":39.84,"t_first_redraw_ms":29.30,"t_fonts_ms":17.49,"fonts_ms":0.98,"t_document_ms":17.83,"open_ms":1.31,"t_loaded_ms":29.11,"t_first_draw_ms":30.90,"t_first_frame_ms":39.86,"t_editable_ms":39.86,"rss_mb":21.30,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
