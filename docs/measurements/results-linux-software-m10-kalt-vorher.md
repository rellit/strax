# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m10-kalt-vorher --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| `t_main_ms` | Prozessstart → `main` | 16.6 | 16.8 | 4.0 | 16.8 | 16.7 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 18.1 | 18.3 | 4.9 | 18.3 | 18.2 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 17.7 | 17.9 | 5.1 | 18.0 | 17.8 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 29.8 | 30.0 | 16.9 | 30.3 | 29.9 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 40.4 | 40.7 | 27.4 | 40.7 | 40.6 |
| `t_loaded_ms` | Dokument in der Oberfläche | 29.6 | 29.8 | 16.7 | 30.1 | 29.7 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 31.4 | 31.8 | 18.5 | 31.9 | 31.5 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 40.4 | 40.7 | 27.4 | 40.8 | 40.6 |
| `t_editable_ms` | editierbar | 40.4 | 40.7 | 27.4 | 40.8 | 40.6 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.0 | 1.0 | 0.9 | 1.1 | 1.0 |
| `open_ms` | Dauer Datei laden und dekodieren | 1.3 | 1.3 | 0.7 | 1.3 | 1.3 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 21.3 | 21.4 | 21.0 | 21.5 | 21.3 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 40.4 ms – erreicht; p95 40.7 ms – erreicht. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.67,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":40.57,"t_first_redraw_ms":29.90,"t_fonts_ms":17.83,"fonts_ms":0.97,"t_document_ms":18.18,"open_ms":1.29,"t_loaded_ms":29.70,"t_first_draw_ms":31.52,"t_first_frame_ms":40.60,"t_editable_ms":40.60,"rss_mb":21.26,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.72,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":40.47,"t_first_redraw_ms":29.85,"t_fonts_ms":17.87,"fonts_ms":0.97,"t_document_ms":18.23,"open_ms":1.31,"t_loaded_ms":29.66,"t_first_draw_ms":31.45,"t_first_frame_ms":40.49,"t_editable_ms":40.49,"rss_mb":21.34,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.59,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":40.13,"t_first_redraw_ms":29.67,"t_fonts_ms":17.74,"fonts_ms":0.95,"t_document_ms":18.08,"open_ms":1.29,"t_loaded_ms":29.47,"t_first_draw_ms":31.27,"t_first_frame_ms":40.16,"t_editable_ms":40.16,"rss_mb":21.48,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.99,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":27.35,"t_first_redraw_ms":16.87,"t_fonts_ms":5.10,"fonts_ms":0.91,"t_document_ms":4.92,"open_ms":0.73,"t_loaded_ms":16.71,"t_first_draw_ms":18.52,"t_first_frame_ms":27.38,"t_editable_ms":27.38,"rss_mb":21.23,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.59,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":40.27,"t_first_redraw_ms":29.69,"t_fonts_ms":17.71,"fonts_ms":0.95,"t_document_ms":18.05,"open_ms":1.28,"t_loaded_ms":29.50,"t_first_draw_ms":31.28,"t_first_frame_ms":40.30,"t_editable_ms":40.30,"rss_mb":21.16,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.63,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":40.42,"t_first_redraw_ms":29.88,"t_fonts_ms":17.79,"fonts_ms":0.97,"t_document_ms":18.14,"open_ms":1.31,"t_loaded_ms":29.69,"t_first_draw_ms":31.47,"t_first_frame_ms":40.44,"t_editable_ms":40.44,"rss_mb":21.35,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.58,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":40.34,"t_first_redraw_ms":29.77,"t_fonts_ms":17.72,"fonts_ms":0.96,"t_document_ms":18.06,"open_ms":1.28,"t_loaded_ms":29.57,"t_first_draw_ms":31.41,"t_first_frame_ms":40.36,"t_editable_ms":40.36,"rss_mb":21.14,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.66,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":40.45,"t_first_redraw_ms":29.85,"t_fonts_ms":17.80,"fonts_ms":0.96,"t_document_ms":18.16,"open_ms":1.30,"t_loaded_ms":29.66,"t_first_draw_ms":31.46,"t_first_frame_ms":40.47,"t_editable_ms":40.47,"rss_mb":21.23,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.65,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":36.01,"t_first_redraw_ms":25.48,"t_fonts_ms":13.77,"fonts_ms":0.91,"t_document_ms":13.59,"open_ms":0.73,"t_loaded_ms":25.32,"t_first_draw_ms":27.07,"t_first_frame_ms":36.04,"t_editable_ms":36.04,"rss_mb":20.98,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.59,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":40.36,"t_first_redraw_ms":29.77,"t_fonts_ms":17.73,"fonts_ms":0.97,"t_document_ms":18.08,"open_ms":1.28,"t_loaded_ms":29.57,"t_first_draw_ms":31.39,"t_first_frame_ms":40.38,"t_editable_ms":40.38,"rss_mb":21.06,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.76,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":40.74,"t_first_redraw_ms":30.30,"t_fonts_ms":18.01,"fonts_ms":1.07,"t_document_ms":18.32,"open_ms":1.31,"t_loaded_ms":30.09,"t_first_draw_ms":31.90,"t_first_frame_ms":40.77,"t_editable_ms":40.77,"rss_mb":21.32,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.45,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":40.66,"t_first_redraw_ms":29.85,"t_fonts_ms":17.61,"fonts_ms":0.95,"t_document_ms":17.96,"open_ms":1.30,"t_loaded_ms":29.66,"t_first_draw_ms":31.49,"t_first_frame_ms":40.69,"t_editable_ms":40.69,"rss_mb":21.42,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.61,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":40.30,"t_first_redraw_ms":29.75,"t_fonts_ms":17.74,"fonts_ms":0.95,"t_document_ms":18.08,"open_ms":1.27,"t_loaded_ms":29.55,"t_first_draw_ms":31.34,"t_first_frame_ms":40.32,"t_editable_ms":40.32,"rss_mb":21.18,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.54,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":40.21,"t_first_redraw_ms":29.63,"t_fonts_ms":17.65,"fonts_ms":0.94,"t_document_ms":18.01,"open_ms":1.28,"t_loaded_ms":29.44,"t_first_draw_ms":31.24,"t_first_frame_ms":40.23,"t_editable_ms":40.23,"rss_mb":21.24,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.60,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":40.70,"t_first_redraw_ms":29.97,"t_fonts_ms":17.74,"fonts_ms":0.93,"t_document_ms":18.08,"open_ms":1.27,"t_loaded_ms":29.77,"t_first_draw_ms":31.76,"t_first_frame_ms":40.72,"t_editable_ms":40.72,"rss_mb":21.32,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.73,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":40.43,"t_first_redraw_ms":29.82,"t_fonts_ms":17.86,"fonts_ms":0.94,"t_document_ms":18.20,"open_ms":1.27,"t_loaded_ms":29.62,"t_first_draw_ms":31.42,"t_first_frame_ms":40.45,"t_editable_ms":40.45,"rss_mb":21.25,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.78,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":40.65,"t_first_redraw_ms":29.95,"t_fonts_ms":17.94,"fonts_ms":0.97,"t_document_ms":18.28,"open_ms":1.29,"t_loaded_ms":29.76,"t_first_draw_ms":31.60,"t_first_frame_ms":40.68,"t_editable_ms":40.68,"rss_mb":21.30,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":15.91,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":39.62,"t_first_redraw_ms":29.06,"t_fonts_ms":17.08,"fonts_ms":1.00,"t_document_ms":17.44,"open_ms":1.34,"t_loaded_ms":28.88,"t_first_draw_ms":30.64,"t_first_frame_ms":39.65,"t_editable_ms":39.65,"rss_mb":21.21,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.49,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":40.64,"t_first_redraw_ms":30.04,"t_fonts_ms":17.62,"fonts_ms":0.95,"t_document_ms":17.97,"open_ms":1.28,"t_loaded_ms":29.84,"t_first_draw_ms":31.69,"t_first_frame_ms":40.69,"t_editable_ms":40.69,"rss_mb":21.30,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.62,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":40.52,"t_first_redraw_ms":29.90,"t_fonts_ms":17.77,"fonts_ms":0.98,"t_document_ms":18.13,"open_ms":1.31,"t_loaded_ms":29.66,"t_first_draw_ms":31.50,"t_first_frame_ms":40.55,"t_editable_ms":40.55,"rss_mb":21.42,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
