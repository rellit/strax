# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m14-kalt --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"' --session-folder .`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-03 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über X11 (`DISPLAY=:78`) |
| Renderer | tiny-skia (angefordert: software) |
| wgpu-Backend | – |
| Adapter | – (Quelle: –) |
| Schrift | JetBrains Mono |
| Oberflächenschrift | Adwaita Sans |
| t0-Quelle | harness |
| Datei | `testdata/generated/utf8-100k.txt` (102402 Bytes, 1475 Zeilen) |
| Sitzung | ein Fenster, die Datei als einziger Tab; im Fenster ist der Ordner `.` geöffnet und der Dateibaum eingeblendet (`--session-folder`) |
| Einstellungen | settings.toml aus der Vorlage, unverändert (eigener Ordner unter `target/`) |
| Läufe | 20 |
| Programm | 22403632 Bytes, Commit ac1299b |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 19.5 | 19.8 | 19.3 | 19.9 | 19.5 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 20.4 | 20.7 | 20.2 | 20.8 | 20.4 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 21.2 | 21.6 | 21.0 | 21.7 | 21.2 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 34.3 | 34.8 | 33.9 | 34.9 | 34.2 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 34.4 | 34.8 | 33.9 | 34.9 | 34.3 |
| `t_loaded_ms` | Dokument in der Oberfläche | 33.8 | 34.2 | 33.3 | 34.3 | 33.7 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 35.8 | 36.2 | 35.3 | 36.3 | 35.6 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 49.0 | 49.4 | 48.5 | 49.5 | 49.0 |
| `t_editable_ms` | editierbar | 49.0 | 49.4 | 48.5 | 49.5 | 49.0 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.5 | 1.6 | 1.5 | 1.8 | 1.5 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.7 | 0.7 | 0.6 | 0.7 | 0.7 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.5 | 23.7 | 23.3 | 23.7 | 23.6 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 49.0 ms – erreicht; p95 49.4 ms – erreicht. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.48,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":34.28,"t_first_redraw_ms":34.23,"t_fonts_ms":21.24,"fonts_ms":1.54,"t_document_ms":20.36,"open_ms":0.65,"t_loaded_ms":33.73,"t_first_draw_ms":35.65,"t_first_frame_ms":49.05,"t_editable_ms":49.05,"rss_mb":23.58,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.92,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":34.73,"t_first_redraw_ms":34.69,"t_fonts_ms":21.71,"fonts_ms":1.57,"t_document_ms":20.81,"open_ms":0.64,"t_loaded_ms":34.20,"t_first_draw_ms":36.09,"t_first_frame_ms":49.22,"t_editable_ms":49.22,"rss_mb":23.29,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.53,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":34.38,"t_first_redraw_ms":34.34,"t_fonts_ms":21.49,"fonts_ms":1.77,"t_document_ms":20.42,"open_ms":0.67,"t_loaded_ms":33.80,"t_first_draw_ms":35.77,"t_first_frame_ms":48.76,"t_editable_ms":48.76,"rss_mb":23.39,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.61,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":34.41,"t_first_redraw_ms":34.38,"t_fonts_ms":21.36,"fonts_ms":1.55,"t_document_ms":20.48,"open_ms":0.64,"t_loaded_ms":33.86,"t_first_draw_ms":35.80,"t_first_frame_ms":49.23,"t_editable_ms":49.23,"rss_mb":23.53,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.44,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":34.22,"t_first_redraw_ms":34.18,"t_fonts_ms":21.22,"fonts_ms":1.56,"t_document_ms":20.33,"open_ms":0.65,"t_loaded_ms":33.65,"t_first_draw_ms":35.61,"t_first_frame_ms":48.65,"t_editable_ms":48.65,"rss_mb":23.73,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.43,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":34.46,"t_first_redraw_ms":34.42,"t_fonts_ms":21.17,"fonts_ms":1.54,"t_document_ms":20.31,"open_ms":0.65,"t_loaded_ms":33.90,"t_first_draw_ms":35.84,"t_first_frame_ms":49.12,"t_editable_ms":49.12,"rss_mb":23.43,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.45,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":34.29,"t_first_redraw_ms":34.25,"t_fonts_ms":21.20,"fonts_ms":1.54,"t_document_ms":20.31,"open_ms":0.63,"t_loaded_ms":33.75,"t_first_draw_ms":35.71,"t_first_frame_ms":48.93,"t_editable_ms":48.93,"rss_mb":23.41,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.65,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":34.41,"t_first_redraw_ms":34.38,"t_fonts_ms":21.40,"fonts_ms":1.55,"t_document_ms":20.54,"open_ms":0.67,"t_loaded_ms":33.85,"t_first_draw_ms":35.76,"t_first_frame_ms":48.75,"t_editable_ms":48.75,"rss_mb":23.70,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.62,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":34.48,"t_first_redraw_ms":34.44,"t_fonts_ms":21.39,"fonts_ms":1.57,"t_document_ms":20.48,"open_ms":0.64,"t_loaded_ms":33.92,"t_first_draw_ms":35.86,"t_first_frame_ms":49.09,"t_editable_ms":49.09,"rss_mb":23.28,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.46,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":34.39,"t_first_redraw_ms":34.35,"t_fonts_ms":21.20,"fonts_ms":1.54,"t_document_ms":20.34,"open_ms":0.64,"t_loaded_ms":33.81,"t_first_draw_ms":35.94,"t_first_frame_ms":49.18,"t_editable_ms":49.18,"rss_mb":23.57,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.45,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":34.11,"t_first_redraw_ms":34.08,"t_fonts_ms":21.18,"fonts_ms":1.53,"t_document_ms":20.33,"open_ms":0.65,"t_loaded_ms":33.57,"t_first_draw_ms":35.47,"t_first_frame_ms":48.55,"t_editable_ms":48.55,"rss_mb":23.42,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.53,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":34.48,"t_first_redraw_ms":34.44,"t_fonts_ms":21.29,"fonts_ms":1.56,"t_document_ms":20.40,"open_ms":0.65,"t_loaded_ms":33.95,"t_first_draw_ms":35.87,"t_first_frame_ms":48.94,"t_editable_ms":48.94,"rss_mb":23.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.38,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":34.25,"t_first_redraw_ms":34.21,"t_fonts_ms":21.12,"fonts_ms":1.53,"t_document_ms":20.23,"open_ms":0.64,"t_loaded_ms":33.70,"t_first_draw_ms":35.59,"t_first_frame_ms":48.57,"t_editable_ms":48.57,"rss_mb":23.62,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.69,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":34.62,"t_first_redraw_ms":34.59,"t_fonts_ms":21.43,"fonts_ms":1.54,"t_document_ms":20.58,"open_ms":0.65,"t_loaded_ms":34.08,"t_first_draw_ms":36.01,"t_first_frame_ms":49.14,"t_editable_ms":49.14,"rss_mb":23.47,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.43,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":33.98,"t_first_redraw_ms":33.95,"t_fonts_ms":21.15,"fonts_ms":1.54,"t_document_ms":20.28,"open_ms":0.64,"t_loaded_ms":33.44,"t_first_draw_ms":35.38,"t_first_frame_ms":48.58,"t_editable_ms":48.58,"rss_mb":23.45,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.56,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":34.90,"t_first_redraw_ms":34.86,"t_fonts_ms":21.29,"fonts_ms":1.53,"t_document_ms":20.44,"open_ms":0.66,"t_loaded_ms":34.32,"t_first_draw_ms":36.30,"t_first_frame_ms":49.48,"t_editable_ms":49.48,"rss_mb":23.50,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.41,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":34.34,"t_first_redraw_ms":34.30,"t_fonts_ms":21.14,"fonts_ms":1.53,"t_document_ms":20.29,"open_ms":0.67,"t_loaded_ms":33.77,"t_first_draw_ms":35.69,"t_first_frame_ms":49.00,"t_editable_ms":49.00,"rss_mb":23.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.26,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":33.89,"t_first_redraw_ms":33.85,"t_fonts_ms":21.02,"fonts_ms":1.56,"t_document_ms":20.17,"open_ms":0.69,"t_loaded_ms":33.34,"t_first_draw_ms":35.28,"t_first_frame_ms":48.49,"t_editable_ms":48.49,"rss_mb":23.42,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.79,"settings_ms":0.06,"session_ms":0.03,"t_window_ms":34.80,"t_first_redraw_ms":34.76,"t_fonts_ms":21.56,"fonts_ms":1.56,"t_document_ms":20.68,"open_ms":0.65,"t_loaded_ms":34.25,"t_first_draw_ms":36.18,"t_first_frame_ms":49.35,"t_editable_ms":49.35,"rss_mb":23.57,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.26,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":34.01,"t_first_redraw_ms":33.97,"t_fonts_ms":21.03,"fonts_ms":1.57,"t_document_ms":20.19,"open_ms":0.71,"t_loaded_ms":33.47,"t_first_draw_ms":35.43,"t_first_frame_ms":48.50,"t_editable_ms":48.50,"rss_mb":23.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
