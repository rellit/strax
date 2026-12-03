# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m10-vorher`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Programm | 14332488 Bytes, Commit 3517ff7 (vor der neuen Oberfläche) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 2.3 | 2.3 | 2.1 | 2.3 | 2.3 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 3.0 | 3.1 | 2.9 | 3.1 | 3.0 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 3.3 | 3.4 | 3.2 | 3.4 | 3.4 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 14.4 | 14.9 | 14.1 | 15.1 | 14.5 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 24.9 | 25.5 | 24.5 | 25.7 | 25.2 |
| `t_loaded_ms` | Dokument in der Oberfläche | 14.2 | 14.7 | 13.9 | 14.9 | 14.3 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 16.1 | 16.6 | 15.8 | 16.7 | 16.1 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 25.0 | 25.5 | 24.6 | 25.7 | 25.2 |
| `t_editable_ms` | editierbar | 25.0 | 25.5 | 24.6 | 25.7 | 25.2 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.9 | 0.9 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.5 | 0.6 | 0.5 | 0.6 | 0.5 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 21.2 | 21.4 | 20.8 | 21.4 | 21.0 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 25.0 ms – erreicht; p95 25.5 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.30,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":25.22,"t_first_redraw_ms":14.49,"t_fonts_ms":3.40,"fonts_ms":0.91,"t_document_ms":3.04,"open_ms":0.54,"t_loaded_ms":14.30,"t_first_draw_ms":16.09,"t_first_frame_ms":25.24,"t_editable_ms":25.24,"rss_mb":21.00,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.20,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":24.98,"t_first_redraw_ms":14.32,"t_fonts_ms":3.27,"fonts_ms":0.86,"t_document_ms":2.96,"open_ms":0.55,"t_loaded_ms":14.15,"t_first_draw_ms":15.96,"t_first_frame_ms":25.00,"t_editable_ms":25.00,"rss_mb":21.30,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.25,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":24.87,"t_first_redraw_ms":14.42,"t_fonts_ms":3.33,"fonts_ms":0.87,"t_document_ms":3.01,"open_ms":0.53,"t_loaded_ms":14.24,"t_first_draw_ms":16.04,"t_first_frame_ms":24.90,"t_editable_ms":24.90,"rss_mb":21.26,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.27,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":24.87,"t_first_redraw_ms":14.36,"t_fonts_ms":3.36,"fonts_ms":0.88,"t_document_ms":3.04,"open_ms":0.55,"t_loaded_ms":14.18,"t_first_draw_ms":15.97,"t_first_frame_ms":24.90,"t_editable_ms":24.90,"rss_mb":21.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.28,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":24.86,"t_first_redraw_ms":14.38,"t_fonts_ms":3.34,"fonts_ms":0.88,"t_document_ms":3.01,"open_ms":0.54,"t_loaded_ms":14.20,"t_first_draw_ms":15.98,"t_first_frame_ms":24.88,"t_editable_ms":24.88,"rss_mb":20.87,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.29,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":25.01,"t_first_redraw_ms":14.59,"t_fonts_ms":3.40,"fonts_ms":0.93,"t_document_ms":3.03,"open_ms":0.54,"t_loaded_ms":14.40,"t_first_draw_ms":16.19,"t_first_frame_ms":25.03,"t_editable_ms":25.03,"rss_mb":20.85,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.27,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":24.94,"t_first_redraw_ms":14.46,"t_fonts_ms":3.37,"fonts_ms":0.90,"t_document_ms":3.03,"open_ms":0.54,"t_loaded_ms":14.28,"t_first_draw_ms":16.08,"t_first_frame_ms":24.98,"t_editable_ms":24.98,"rss_mb":21.18,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.31,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":25.66,"t_first_redraw_ms":15.14,"t_fonts_ms":3.41,"fonts_ms":0.90,"t_document_ms":3.04,"open_ms":0.53,"t_loaded_ms":14.94,"t_first_draw_ms":16.72,"t_first_frame_ms":25.69,"t_editable_ms":25.69,"rss_mb":21.11,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.25,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":24.82,"t_first_redraw_ms":14.33,"t_fonts_ms":3.36,"fonts_ms":0.90,"t_document_ms":3.01,"open_ms":0.54,"t_loaded_ms":14.14,"t_first_draw_ms":15.92,"t_first_frame_ms":24.85,"t_editable_ms":24.85,"rss_mb":21.36,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.25,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":24.87,"t_first_redraw_ms":14.40,"t_fonts_ms":3.35,"fonts_ms":0.91,"t_document_ms":2.98,"open_ms":0.53,"t_loaded_ms":14.22,"t_first_draw_ms":16.00,"t_first_frame_ms":24.89,"t_editable_ms":24.89,"rss_mb":20.97,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.28,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":25.18,"t_first_redraw_ms":14.45,"t_fonts_ms":3.36,"fonts_ms":0.88,"t_document_ms":3.03,"open_ms":0.55,"t_loaded_ms":14.27,"t_first_draw_ms":16.14,"t_first_frame_ms":25.21,"t_editable_ms":25.21,"rss_mb":21.21,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.31,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":25.51,"t_first_redraw_ms":14.88,"t_fonts_ms":3.39,"fonts_ms":0.89,"t_document_ms":3.08,"open_ms":0.56,"t_loaded_ms":14.70,"t_first_draw_ms":16.57,"t_first_frame_ms":25.54,"t_editable_ms":25.54,"rss_mb":21.27,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.23,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":24.93,"t_first_redraw_ms":14.32,"t_fonts_ms":3.31,"fonts_ms":0.88,"t_document_ms":2.97,"open_ms":0.53,"t_loaded_ms":14.14,"t_first_draw_ms":16.08,"t_first_frame_ms":24.96,"t_editable_ms":24.96,"rss_mb":21.27,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.26,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":25.08,"t_first_redraw_ms":14.58,"t_fonts_ms":3.32,"fonts_ms":0.88,"t_document_ms":3.02,"open_ms":0.55,"t_loaded_ms":14.39,"t_first_draw_ms":16.18,"t_first_frame_ms":25.11,"t_editable_ms":25.11,"rss_mb":21.14,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.25,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":25.41,"t_first_redraw_ms":14.42,"t_fonts_ms":3.35,"fonts_ms":0.91,"t_document_ms":2.98,"open_ms":0.53,"t_loaded_ms":14.24,"t_first_draw_ms":16.26,"t_first_frame_ms":25.44,"t_editable_ms":25.44,"rss_mb":21.42,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.25,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":24.74,"t_first_redraw_ms":14.29,"t_fonts_ms":3.32,"fonts_ms":0.89,"t_document_ms":2.99,"open_ms":0.54,"t_loaded_ms":14.11,"t_first_draw_ms":15.91,"t_first_frame_ms":24.77,"t_editable_ms":24.77,"rss_mb":21.13,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.27,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":24.83,"t_first_redraw_ms":14.34,"t_fonts_ms":3.34,"fonts_ms":0.89,"t_document_ms":3.06,"open_ms":0.58,"t_loaded_ms":14.15,"t_first_draw_ms":15.93,"t_first_frame_ms":24.86,"t_editable_ms":24.86,"rss_mb":20.83,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.26,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":24.96,"t_first_redraw_ms":14.52,"t_fonts_ms":3.34,"fonts_ms":0.88,"t_document_ms":3.02,"open_ms":0.54,"t_loaded_ms":14.33,"t_first_draw_ms":16.12,"t_first_frame_ms":24.98,"t_editable_ms":24.98,"rss_mb":21.12,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.23,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":24.73,"t_first_redraw_ms":14.20,"t_fonts_ms":3.29,"fonts_ms":0.89,"t_document_ms":2.98,"open_ms":0.55,"t_loaded_ms":14.02,"t_first_draw_ms":15.82,"t_first_frame_ms":24.76,"t_editable_ms":24.76,"rss_mb":21.03,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.14,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":24.52,"t_first_redraw_ms":14.09,"t_fonts_ms":3.20,"fonts_ms":0.86,"t_document_ms":2.87,"open_ms":0.53,"t_loaded_ms":13.91,"t_first_draw_ms":15.75,"t_first_frame_ms":24.55,"t_editable_ms":24.55,"rss_mb":21.18,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
