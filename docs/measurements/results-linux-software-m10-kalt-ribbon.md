# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m10-kalt-ribbon --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Programm | 14671960 Bytes, Commit 4d47460 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 16.6 | 16.8 | 7.6 | 16.8 | 16.7 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 18.1 | 18.2 | 9.1 | 18.2 | 18.1 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 17.8 | 17.9 | 8.8 | 17.9 | 17.8 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 30.7 | 30.9 | 21.7 | 30.9 | 30.7 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 44.5 | 44.8 | 35.5 | 45.0 | 44.6 |
| `t_loaded_ms` | Dokument in der Oberfläche | 30.2 | 30.4 | 21.2 | 30.5 | 30.2 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 32.0 | 32.2 | 23.0 | 32.2 | 31.9 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 44.6 | 44.9 | 35.5 | 45.1 | 44.7 |
| `t_editable_ms` | editierbar | 44.6 | 44.9 | 35.5 | 45.1 | 44.7 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 1.0 | 0.9 | 1.0 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 1.3 | 1.4 | 1.2 | 1.4 | 1.3 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 22.2 | 22.3 | 22.0 | 22.4 | 22.1 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 44.6 ms – erreicht; p95 44.9 ms – erreicht. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.66,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":44.62,"t_first_redraw_ms":30.66,"t_fonts_ms":17.78,"fonts_ms":0.93,"t_document_ms":18.15,"open_ms":1.29,"t_loaded_ms":30.20,"t_first_draw_ms":31.94,"t_first_frame_ms":44.70,"t_editable_ms":44.70,"rss_mb":22.07,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.66,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":44.51,"t_first_redraw_ms":30.77,"t_fonts_ms":17.79,"fonts_ms":0.95,"t_document_ms":18.17,"open_ms":1.31,"t_loaded_ms":30.32,"t_first_draw_ms":32.07,"t_first_frame_ms":44.58,"t_editable_ms":44.58,"rss_mb":22.09,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.63,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":44.57,"t_first_redraw_ms":30.73,"t_fonts_ms":17.78,"fonts_ms":0.96,"t_document_ms":18.14,"open_ms":1.31,"t_loaded_ms":30.27,"t_first_draw_ms":32.03,"t_first_frame_ms":44.64,"t_editable_ms":44.64,"rss_mb":22.14,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.60,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":44.36,"t_first_redraw_ms":30.68,"t_fonts_ms":17.72,"fonts_ms":0.93,"t_document_ms":18.21,"open_ms":1.40,"t_loaded_ms":30.22,"t_first_draw_ms":32.03,"t_first_frame_ms":44.43,"t_editable_ms":44.43,"rss_mb":22.24,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.75,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":44.77,"t_first_redraw_ms":30.91,"t_fonts_ms":17.90,"fonts_ms":0.97,"t_document_ms":18.18,"open_ms":1.24,"t_loaded_ms":30.46,"t_first_draw_ms":32.19,"t_first_frame_ms":44.84,"t_editable_ms":44.84,"rss_mb":22.16,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.66,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":44.72,"t_first_redraw_ms":30.88,"t_fonts_ms":17.82,"fonts_ms":0.96,"t_document_ms":18.19,"open_ms":1.32,"t_loaded_ms":30.41,"t_first_draw_ms":32.18,"t_first_frame_ms":44.79,"t_editable_ms":44.79,"rss_mb":22.18,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.83,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":35.85,"t_first_redraw_ms":21.99,"t_fonts_ms":8.97,"fonts_ms":0.94,"t_document_ms":9.33,"open_ms":1.29,"t_loaded_ms":21.51,"t_first_draw_ms":23.28,"t_first_frame_ms":35.92,"t_editable_ms":35.92,"rss_mb":22.04,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":15.84,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":44.59,"t_first_redraw_ms":30.41,"t_fonts_ms":17.02,"fonts_ms":0.99,"t_document_ms":17.41,"open_ms":1.36,"t_loaded_ms":29.91,"t_first_draw_ms":31.74,"t_first_frame_ms":44.68,"t_editable_ms":44.68,"rss_mb":22.18,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.59,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":44.44,"t_first_redraw_ms":30.61,"t_fonts_ms":17.70,"fonts_ms":0.92,"t_document_ms":18.07,"open_ms":1.28,"t_loaded_ms":30.15,"t_first_draw_ms":31.87,"t_first_frame_ms":44.51,"t_editable_ms":44.51,"rss_mb":22.00,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.59,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":44.49,"t_first_redraw_ms":30.69,"t_fonts_ms":17.71,"fonts_ms":0.95,"t_document_ms":18.10,"open_ms":1.32,"t_loaded_ms":30.22,"t_first_draw_ms":31.98,"t_first_frame_ms":44.56,"t_editable_ms":44.56,"rss_mb":22.14,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.55,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":44.51,"t_first_redraw_ms":30.68,"t_fonts_ms":17.66,"fonts_ms":0.93,"t_document_ms":18.02,"open_ms":1.27,"t_loaded_ms":30.22,"t_first_draw_ms":31.95,"t_first_frame_ms":44.58,"t_editable_ms":44.58,"rss_mb":22.23,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.70,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":44.68,"t_first_redraw_ms":30.90,"t_fonts_ms":17.82,"fonts_ms":0.93,"t_document_ms":18.20,"open_ms":1.29,"t_loaded_ms":30.44,"t_first_draw_ms":32.18,"t_first_frame_ms":44.75,"t_editable_ms":44.75,"rss_mb":22.15,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.68,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":44.67,"t_first_redraw_ms":30.74,"t_fonts_ms":17.83,"fonts_ms":0.96,"t_document_ms":18.10,"open_ms":1.21,"t_loaded_ms":30.25,"t_first_draw_ms":32.03,"t_first_frame_ms":44.74,"t_editable_ms":44.74,"rss_mb":22.30,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.68,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":44.70,"t_first_redraw_ms":30.80,"t_fonts_ms":17.81,"fonts_ms":0.95,"t_document_ms":18.17,"open_ms":1.30,"t_loaded_ms":30.34,"t_first_draw_ms":32.10,"t_first_frame_ms":44.77,"t_editable_ms":44.77,"rss_mb":22.39,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.64,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":44.46,"t_first_redraw_ms":30.67,"t_fonts_ms":17.79,"fonts_ms":0.95,"t_document_ms":18.04,"open_ms":1.20,"t_loaded_ms":30.20,"t_first_draw_ms":31.96,"t_first_frame_ms":44.53,"t_editable_ms":44.53,"rss_mb":22.05,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.61,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":44.36,"t_first_redraw_ms":30.66,"t_fonts_ms":17.75,"fonts_ms":0.96,"t_document_ms":18.02,"open_ms":1.22,"t_loaded_ms":30.20,"t_first_draw_ms":31.98,"t_first_frame_ms":44.43,"t_editable_ms":44.43,"rss_mb":22.19,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.63,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":35.47,"t_first_redraw_ms":21.70,"t_fonts_ms":8.76,"fonts_ms":0.94,"t_document_ms":9.06,"open_ms":1.24,"t_loaded_ms":21.25,"t_first_draw_ms":22.97,"t_first_frame_ms":35.54,"t_editable_ms":35.54,"rss_mb":22.16,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.75,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":44.79,"t_first_redraw_ms":30.85,"t_fonts_ms":17.90,"fonts_ms":0.92,"t_document_ms":18.18,"open_ms":1.20,"t_loaded_ms":30.37,"t_first_draw_ms":32.17,"t_first_frame_ms":44.86,"t_editable_ms":44.86,"rss_mb":22.00,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.63,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":44.99,"t_first_redraw_ms":30.85,"t_fonts_ms":17.75,"fonts_ms":0.93,"t_document_ms":18.13,"open_ms":1.29,"t_loaded_ms":30.36,"t_first_draw_ms":32.18,"t_first_frame_ms":45.06,"t_editable_ms":45.06,"rss_mb":22.16,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":15.73,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":43.87,"t_first_redraw_ms":29.87,"t_fonts_ms":16.87,"fonts_ms":0.96,"t_document_ms":17.28,"open_ms":1.35,"t_loaded_ms":29.39,"t_first_draw_ms":31.16,"t_first_frame_ms":43.94,"t_editable_ms":43.94,"rss_mb":22.05,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
