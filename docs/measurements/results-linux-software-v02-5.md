# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label probe-a9cf3b7`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-09 |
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
| Vergleich | keiner |
| Sitzung | keine (eigener leerer Datenordner) |
| Einstellungen | settings.toml aus der Vorlage, unverändert (eigener Ordner unter `target/`) |
| Läufe | 20 |
| Programm | 23429232 Bytes, Release-Build von Commit a9cf3b7 (`--binary`) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 2.5 | 2.7 | 1.9 | 2.7 | 2.6 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 3.8 | 4.0 | 3.0 | 4.0 | 3.9 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 4.1 | 4.3 | 3.4 | 4.4 | 4.3 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 23.3 | 24.1 | 16.6 | 24.2 | 24.1 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 23.4 | 24.2 | 16.7 | 24.2 | 24.1 |
| `t_loaded_ms` | Dokument in der Oberfläche | 22.6 | 23.3 | 15.9 | 23.4 | 23.3 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 25.8 | 26.8 | 18.5 | 26.9 | 26.5 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 47.4 | 49.6 | 31.7 | 49.8 | 48.2 |
| `t_editable_ms` | editierbar | 47.4 | 49.6 | 31.7 | 49.8 | 48.2 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.3 | 1.3 | 1.1 | 1.3 | 1.3 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.9 | 0.9 | 0.8 | 0.9 | 0.9 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.7 | 24.9 | 24.3 | 24.9 | 24.5 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 47.4 ms – erreicht; p95 49.6 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.64,"settings_ms":0.08,"session_ms":0.02,"t_window_ms":24.11,"t_first_redraw_ms":24.05,"t_fonts_ms":4.29,"fonts_ms":1.30,"t_document_ms":3.89,"open_ms":0.87,"t_loaded_ms":23.29,"t_first_draw_ms":26.48,"t_first_frame_ms":48.24,"t_editable_ms":48.24,"rss_mb":24.49,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.67,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":23.68,"t_first_redraw_ms":23.62,"t_fonts_ms":4.29,"fonts_ms":1.30,"t_document_ms":3.88,"open_ms":0.87,"t_loaded_ms":22.79,"t_first_draw_ms":26.30,"t_first_frame_ms":48.73,"t_editable_ms":48.73,"rss_mb":24.64,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.91,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":19.58,"t_first_redraw_ms":19.53,"t_fonts_ms":3.35,"fonts_ms":1.19,"t_document_ms":3.05,"open_ms":0.84,"t_loaded_ms":18.96,"t_first_draw_ms":21.06,"t_first_frame_ms":34.61,"t_editable_ms":34.61,"rss_mb":24.83,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.41,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":22.51,"t_first_redraw_ms":22.46,"t_fonts_ms":4.00,"fonts_ms":1.26,"t_document_ms":3.66,"open_ms":0.90,"t_loaded_ms":21.73,"t_first_draw_ms":24.74,"t_first_frame_ms":45.70,"t_editable_ms":45.70,"rss_mb":24.89,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.64,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":23.38,"t_first_redraw_ms":23.33,"t_fonts_ms":4.23,"fonts_ms":1.29,"t_document_ms":3.87,"open_ms":0.89,"t_loaded_ms":22.56,"t_first_draw_ms":25.74,"t_first_frame_ms":47.48,"t_editable_ms":47.48,"rss_mb":24.62,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.47,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":22.19,"t_first_redraw_ms":22.14,"t_fonts_ms":4.09,"fonts_ms":1.31,"t_document_ms":3.66,"open_ms":0.86,"t_loaded_ms":21.39,"t_first_draw_ms":24.62,"t_first_frame_ms":45.91,"t_editable_ms":45.91,"rss_mb":24.62,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.27,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":20.04,"t_first_redraw_ms":19.99,"t_fonts_ms":3.82,"fonts_ms":1.25,"t_document_ms":3.51,"open_ms":0.89,"t_loaded_ms":19.33,"t_first_draw_ms":22.04,"t_first_frame_ms":40.92,"t_editable_ms":40.92,"rss_mb":24.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.44,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":22.68,"t_first_redraw_ms":22.63,"t_fonts_ms":3.97,"fonts_ms":1.24,"t_document_ms":3.67,"open_ms":0.89,"t_loaded_ms":21.92,"t_first_draw_ms":24.96,"t_first_frame_ms":46.28,"t_editable_ms":46.28,"rss_mb":24.83,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.08,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":16.68,"t_first_redraw_ms":16.64,"t_fonts_ms":3.53,"fonts_ms":1.20,"t_document_ms":3.27,"open_ms":0.91,"t_loaded_ms":15.92,"t_first_draw_ms":18.47,"t_first_frame_ms":31.71,"t_editable_ms":31.71,"rss_mb":24.70,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.42,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":21.52,"t_first_redraw_ms":21.47,"t_fonts_ms":4.03,"fonts_ms":1.27,"t_document_ms":3.65,"open_ms":0.88,"t_loaded_ms":20.76,"t_first_draw_ms":23.66,"t_first_frame_ms":43.46,"t_editable_ms":43.46,"rss_mb":24.81,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.42,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":21.42,"t_first_redraw_ms":21.37,"t_fonts_ms":3.79,"fonts_ms":1.08,"t_document_ms":3.50,"open_ms":0.76,"t_loaded_ms":20.67,"t_first_draw_ms":23.53,"t_first_frame_ms":43.40,"t_editable_ms":43.40,"rss_mb":24.75,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.30,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":20.47,"t_first_redraw_ms":20.43,"t_fonts_ms":3.82,"fonts_ms":1.22,"t_document_ms":3.51,"open_ms":0.90,"t_loaded_ms":19.73,"t_first_draw_ms":22.45,"t_first_frame_ms":41.14,"t_editable_ms":41.14,"rss_mb":24.28,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.72,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":24.20,"t_first_redraw_ms":24.14,"t_fonts_ms":4.33,"fonts_ms":1.28,"t_document_ms":3.94,"open_ms":0.85,"t_loaded_ms":23.34,"t_first_draw_ms":26.80,"t_first_frame_ms":49.46,"t_editable_ms":49.46,"rss_mb":24.88,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.72,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":24.25,"t_first_redraw_ms":24.19,"t_fonts_ms":4.37,"fonts_ms":1.33,"t_document_ms":4.00,"open_ms":0.93,"t_loaded_ms":23.37,"t_first_draw_ms":26.89,"t_first_frame_ms":49.77,"t_editable_ms":49.77,"rss_mb":24.58,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.71,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":23.73,"t_first_redraw_ms":23.68,"t_fonts_ms":4.30,"fonts_ms":1.28,"t_document_ms":3.96,"open_ms":0.89,"t_loaded_ms":22.86,"t_first_draw_ms":26.21,"t_first_frame_ms":48.03,"t_editable_ms":48.03,"rss_mb":24.69,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.62,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":23.54,"t_first_redraw_ms":23.48,"t_fonts_ms":4.21,"fonts_ms":1.27,"t_document_ms":3.87,"open_ms":0.87,"t_loaded_ms":22.68,"t_first_draw_ms":26.12,"t_first_frame_ms":48.56,"t_editable_ms":48.56,"rss_mb":24.84,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.66,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":23.40,"t_first_redraw_ms":23.34,"t_fonts_ms":4.26,"fonts_ms":1.30,"t_document_ms":3.90,"open_ms":0.91,"t_loaded_ms":22.60,"t_first_draw_ms":25.87,"t_first_frame_ms":47.91,"t_editable_ms":47.91,"rss_mb":24.58,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.57,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":23.42,"t_first_redraw_ms":23.37,"t_fonts_ms":4.14,"fonts_ms":1.27,"t_document_ms":3.80,"open_ms":0.88,"t_loaded_ms":22.61,"t_first_draw_ms":25.79,"t_first_frame_ms":47.25,"t_editable_ms":47.25,"rss_mb":24.64,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.49,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":23.97,"t_first_redraw_ms":23.91,"t_fonts_ms":4.07,"fonts_ms":1.28,"t_document_ms":3.74,"open_ms":0.92,"t_loaded_ms":23.07,"t_first_draw_ms":26.60,"t_first_frame_ms":48.85,"t_editable_ms":48.85,"rss_mb":24.76,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.70,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":24.14,"t_first_redraw_ms":24.08,"t_fonts_ms":4.31,"fonts_ms":1.31,"t_document_ms":3.90,"open_ms":0.87,"t_loaded_ms":23.27,"t_first_draw_ms":26.75,"t_first_frame_ms":49.61,"t_editable_ms":49.61,"rss_mb":24.74,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
```

</details>
