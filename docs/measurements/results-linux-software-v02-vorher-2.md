# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label v02-vorher-2`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-09 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über X11 (`DISPLAY=:77`, Xvfb 1920 × 1080 × 24) |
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
| Programm | 23328080 Bytes, Release-Build von Commit 51853ea (`--binary`) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 2.8 | 3.4 | 2.5 | 3.6 | 2.8 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 4.0 | 4.7 | 3.8 | 4.9 | 4.1 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 4.4 | 5.2 | 4.2 | 5.2 | 4.4 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 23.8 | 24.6 | 22.2 | 24.9 | 24.1 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 23.8 | 24.6 | 22.2 | 24.9 | 24.2 |
| `t_loaded_ms` | Dokument in der Oberfläche | 23.0 | 23.8 | 21.4 | 24.0 | 23.3 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 26.3 | 27.1 | 24.2 | 27.6 | 26.7 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 48.0 | 48.8 | 40.7 | 48.9 | 48.5 |
| `t_editable_ms` | editierbar | 48.0 | 48.8 | 40.7 | 48.9 | 48.5 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.3 | 1.4 | 1.2 | 1.4 | 1.3 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.9 | 0.9 | 0.8 | 0.9 | 0.9 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.5 | 24.8 | 24.3 | 24.8 | 24.6 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 48.0 ms – erreicht; p95 48.8 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.79,"settings_ms":0.09,"session_ms":0.02,"t_window_ms":24.19,"t_first_redraw_ms":24.13,"t_fonts_ms":4.43,"fonts_ms":1.31,"t_document_ms":4.06,"open_ms":0.91,"t_loaded_ms":23.34,"t_first_draw_ms":26.67,"t_first_frame_ms":48.54,"t_editable_ms":48.54,"rss_mb":24.58,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.68,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":24.23,"t_first_redraw_ms":24.18,"t_fonts_ms":4.29,"fonts_ms":1.28,"t_document_ms":3.88,"open_ms":0.85,"t_loaded_ms":23.39,"t_first_draw_ms":26.75,"t_first_frame_ms":48.55,"t_editable_ms":48.55,"rss_mb":24.64,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.71,"settings_ms":0.09,"session_ms":0.00,"t_window_ms":23.83,"t_first_redraw_ms":23.78,"t_fonts_ms":4.29,"fonts_ms":1.27,"t_document_ms":3.88,"open_ms":0.83,"t_loaded_ms":22.97,"t_first_draw_ms":26.32,"t_first_frame_ms":48.00,"t_editable_ms":48.00,"rss_mb":24.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.79,"settings_ms":0.10,"session_ms":0.00,"t_window_ms":24.00,"t_first_redraw_ms":23.95,"t_fonts_ms":4.42,"fonts_ms":1.31,"t_document_ms":4.05,"open_ms":0.89,"t_loaded_ms":23.13,"t_first_draw_ms":26.64,"t_first_frame_ms":48.39,"t_editable_ms":48.39,"rss_mb":24.41,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.73,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":23.91,"t_first_redraw_ms":23.84,"t_fonts_ms":4.39,"fonts_ms":1.35,"t_document_ms":3.96,"open_ms":0.88,"t_loaded_ms":23.06,"t_first_draw_ms":26.43,"t_first_frame_ms":47.96,"t_editable_ms":47.96,"rss_mb":24.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.37,"settings_ms":0.15,"session_ms":0.00,"t_window_ms":24.94,"t_first_redraw_ms":24.88,"t_fonts_ms":5.22,"fonts_ms":1.45,"t_document_ms":4.70,"open_ms":0.87,"t_loaded_ms":24.00,"t_first_draw_ms":27.57,"t_first_frame_ms":48.24,"t_editable_ms":48.24,"rss_mb":24.77,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.75,"settings_ms":0.09,"session_ms":0.00,"t_window_ms":23.82,"t_first_redraw_ms":23.77,"t_fonts_ms":4.39,"fonts_ms":1.34,"t_document_ms":3.99,"open_ms":0.89,"t_loaded_ms":22.99,"t_first_draw_ms":26.19,"t_first_frame_ms":47.74,"t_editable_ms":47.74,"rss_mb":24.45,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.86,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":23.47,"t_first_redraw_ms":23.42,"t_fonts_ms":4.47,"fonts_ms":1.29,"t_document_ms":4.09,"open_ms":0.88,"t_loaded_ms":22.60,"t_first_draw_ms":25.88,"t_first_frame_ms":47.17,"t_editable_ms":47.17,"rss_mb":24.54,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.77,"settings_ms":0.09,"session_ms":0.00,"t_window_ms":23.72,"t_first_redraw_ms":23.66,"t_fonts_ms":4.34,"fonts_ms":1.23,"t_document_ms":3.96,"open_ms":0.84,"t_loaded_ms":22.88,"t_first_draw_ms":26.30,"t_first_frame_ms":47.56,"t_editable_ms":47.56,"rss_mb":24.77,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.89,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":24.21,"t_first_redraw_ms":24.14,"t_fonts_ms":4.56,"fonts_ms":1.34,"t_document_ms":4.12,"open_ms":0.86,"t_loaded_ms":23.31,"t_first_draw_ms":26.88,"t_first_frame_ms":48.78,"t_editable_ms":48.78,"rss_mb":24.41,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.87,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":23.68,"t_first_redraw_ms":23.61,"t_fonts_ms":4.58,"fonts_ms":1.39,"t_document_ms":4.13,"open_ms":0.90,"t_loaded_ms":22.84,"t_first_draw_ms":26.34,"t_first_frame_ms":47.91,"t_editable_ms":47.91,"rss_mb":24.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.82,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":23.80,"t_first_redraw_ms":23.75,"t_fonts_ms":4.41,"fonts_ms":1.27,"t_document_ms":4.02,"open_ms":0.86,"t_loaded_ms":22.93,"t_first_draw_ms":26.34,"t_first_frame_ms":47.66,"t_editable_ms":47.66,"rss_mb":24.39,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.21,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":22.74,"t_first_redraw_ms":22.69,"t_fonts_ms":4.80,"fonts_ms":1.29,"t_document_ms":4.36,"open_ms":0.82,"t_loaded_ms":22.15,"t_first_draw_ms":24.16,"t_first_frame_ms":40.69,"t_editable_ms":40.69,"rss_mb":24.70,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.55,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":22.23,"t_first_redraw_ms":22.17,"t_fonts_ms":4.20,"fonts_ms":1.35,"t_document_ms":3.83,"open_ms":0.95,"t_loaded_ms":21.44,"t_first_draw_ms":24.50,"t_first_frame_ms":44.83,"t_editable_ms":44.83,"rss_mb":24.71,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.72,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":23.48,"t_first_redraw_ms":23.42,"t_fonts_ms":4.32,"fonts_ms":1.29,"t_document_ms":3.95,"open_ms":0.89,"t_loaded_ms":22.63,"t_first_draw_ms":26.01,"t_first_frame_ms":47.60,"t_editable_ms":47.60,"rss_mb":24.56,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.57,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":24.62,"t_first_redraw_ms":24.57,"t_fonts_ms":5.25,"fonts_ms":1.29,"t_document_ms":4.93,"open_ms":0.92,"t_loaded_ms":23.77,"t_first_draw_ms":27.13,"t_first_frame_ms":48.60,"t_editable_ms":48.60,"rss_mb":24.40,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.82,"settings_ms":0.10,"session_ms":0.01,"t_window_ms":24.06,"t_first_redraw_ms":24.01,"t_fonts_ms":4.56,"fonts_ms":1.37,"t_document_ms":4.08,"open_ms":0.88,"t_loaded_ms":23.18,"t_first_draw_ms":26.59,"t_first_frame_ms":48.14,"t_editable_ms":48.14,"rss_mb":24.32,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.74,"settings_ms":0.10,"session_ms":0.01,"t_window_ms":23.24,"t_first_redraw_ms":23.19,"t_fonts_ms":4.36,"fonts_ms":1.31,"t_document_ms":3.95,"open_ms":0.88,"t_loaded_ms":22.38,"t_first_draw_ms":25.83,"t_first_frame_ms":47.90,"t_editable_ms":47.90,"rss_mb":24.47,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.71,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":23.60,"t_first_redraw_ms":23.54,"t_fonts_ms":4.33,"fonts_ms":1.31,"t_document_ms":3.99,"open_ms":0.93,"t_loaded_ms":22.72,"t_first_draw_ms":26.21,"t_first_frame_ms":48.41,"t_editable_ms":48.41,"rss_mb":24.53,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.92,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":23.98,"t_first_redraw_ms":23.92,"t_fonts_ms":4.62,"fonts_ms":1.33,"t_document_ms":4.21,"open_ms":0.89,"t_loaded_ms":23.09,"t_first_draw_ms":26.66,"t_first_frame_ms":48.93,"t_editable_ms":48.93,"rss_mb":24.46,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
```

</details>
