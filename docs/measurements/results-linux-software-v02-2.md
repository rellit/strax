# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label v02-2`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Programm | 23429232 Bytes, Release-Build von Commit a9cf3b7 (`--binary`) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 2.7 | 2.7 | 2.3 | 2.8 | 2.7 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 3.9 | 4.0 | 3.6 | 4.0 | 4.0 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 4.3 | 4.4 | 3.9 | 4.5 | 4.4 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 23.7 | 24.0 | 22.8 | 24.1 | 24.0 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 23.8 | 24.1 | 22.9 | 24.2 | 24.0 |
| `t_loaded_ms` | Dokument in der Oberfläche | 22.9 | 23.2 | 22.0 | 23.4 | 23.2 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 26.4 | 26.6 | 25.4 | 26.7 | 26.6 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 48.5 | 49.1 | 47.6 | 49.6 | 49.6 |
| `t_editable_ms` | editierbar | 48.5 | 49.1 | 47.6 | 49.6 | 49.6 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.3 | 1.3 | 1.3 | 1.4 | 1.3 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.9 | 0.9 | 0.8 | 0.9 | 0.9 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.6 | 24.9 | 24.3 | 24.9 | 24.7 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 48.5 ms – erreicht; p95 49.1 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.74,"settings_ms":0.10,"session_ms":0.02,"t_window_ms":24.04,"t_first_redraw_ms":23.98,"t_fonts_ms":4.43,"fonts_ms":1.31,"t_document_ms":4.05,"open_ms":0.92,"t_loaded_ms":23.18,"t_first_draw_ms":26.61,"t_first_frame_ms":49.56,"t_editable_ms":49.56,"rss_mb":24.66,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.59,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":24.03,"t_first_redraw_ms":23.97,"t_fonts_ms":4.24,"fonts_ms":1.32,"t_document_ms":3.87,"open_ms":0.92,"t_loaded_ms":23.15,"t_first_draw_ms":26.50,"t_first_frame_ms":48.84,"t_editable_ms":48.84,"rss_mb":24.66,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.65,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":23.79,"t_first_redraw_ms":23.73,"t_fonts_ms":4.30,"fonts_ms":1.31,"t_document_ms":3.92,"open_ms":0.91,"t_loaded_ms":22.93,"t_first_draw_ms":26.41,"t_first_frame_ms":48.48,"t_editable_ms":48.48,"rss_mb":24.87,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.49,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":23.72,"t_first_redraw_ms":23.67,"t_fonts_ms":4.12,"fonts_ms":1.32,"t_document_ms":3.69,"open_ms":0.85,"t_loaded_ms":22.87,"t_first_draw_ms":26.19,"t_first_frame_ms":48.02,"t_editable_ms":48.02,"rss_mb":24.57,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.58,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":23.58,"t_first_redraw_ms":23.52,"t_fonts_ms":4.24,"fonts_ms":1.33,"t_document_ms":3.84,"open_ms":0.90,"t_loaded_ms":22.74,"t_first_draw_ms":26.14,"t_first_frame_ms":48.62,"t_editable_ms":48.62,"rss_mb":24.56,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.70,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":23.87,"t_first_redraw_ms":23.82,"t_fonts_ms":4.29,"fonts_ms":1.29,"t_document_ms":3.92,"open_ms":0.88,"t_loaded_ms":23.01,"t_first_draw_ms":26.48,"t_first_frame_ms":48.54,"t_editable_ms":48.54,"rss_mb":24.64,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.82,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":23.89,"t_first_redraw_ms":23.83,"t_fonts_ms":4.45,"fonts_ms":1.32,"t_document_ms":4.03,"open_ms":0.87,"t_loaded_ms":23.04,"t_first_draw_ms":26.45,"t_first_frame_ms":48.89,"t_editable_ms":48.89,"rss_mb":24.66,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.52,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":23.01,"t_first_redraw_ms":22.95,"t_fonts_ms":4.13,"fonts_ms":1.29,"t_document_ms":3.77,"open_ms":0.90,"t_loaded_ms":22.20,"t_first_draw_ms":25.49,"t_first_frame_ms":47.81,"t_editable_ms":47.81,"rss_mb":24.92,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.64,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":23.49,"t_first_redraw_ms":23.44,"t_fonts_ms":4.25,"fonts_ms":1.29,"t_document_ms":3.87,"open_ms":0.89,"t_loaded_ms":22.63,"t_first_draw_ms":26.02,"t_first_frame_ms":47.99,"t_editable_ms":47.99,"rss_mb":24.32,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.58,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":23.62,"t_first_redraw_ms":23.56,"t_fonts_ms":4.19,"fonts_ms":1.29,"t_document_ms":3.84,"open_ms":0.93,"t_loaded_ms":22.77,"t_first_draw_ms":26.12,"t_first_frame_ms":48.51,"t_editable_ms":48.51,"rss_mb":24.54,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.34,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":22.85,"t_first_redraw_ms":22.78,"t_fonts_ms":3.94,"fonts_ms":1.28,"t_document_ms":3.57,"open_ms":0.90,"t_loaded_ms":22.02,"t_first_draw_ms":25.36,"t_first_frame_ms":47.60,"t_editable_ms":47.60,"rss_mb":24.76,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.67,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":24.09,"t_first_redraw_ms":24.04,"t_fonts_ms":4.34,"fonts_ms":1.36,"t_document_ms":3.91,"open_ms":0.89,"t_loaded_ms":23.25,"t_first_draw_ms":26.60,"t_first_frame_ms":48.53,"t_editable_ms":48.53,"rss_mb":24.51,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.69,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":23.72,"t_first_redraw_ms":23.66,"t_fonts_ms":4.30,"fonts_ms":1.27,"t_document_ms":3.93,"open_ms":0.89,"t_loaded_ms":22.84,"t_first_draw_ms":26.32,"t_first_frame_ms":48.69,"t_editable_ms":48.69,"rss_mb":24.36,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.67,"settings_ms":0.09,"session_ms":0.00,"t_window_ms":23.96,"t_first_redraw_ms":23.90,"t_fonts_ms":4.29,"fonts_ms":1.29,"t_document_ms":3.87,"open_ms":0.84,"t_loaded_ms":23.07,"t_first_draw_ms":26.48,"t_first_frame_ms":48.33,"t_editable_ms":48.33,"rss_mb":24.71,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.56,"settings_ms":0.09,"session_ms":0.00,"t_window_ms":23.79,"t_first_redraw_ms":23.73,"t_fonts_ms":4.15,"fonts_ms":1.28,"t_document_ms":3.79,"open_ms":0.88,"t_loaded_ms":22.89,"t_first_draw_ms":26.41,"t_first_frame_ms":49.10,"t_editable_ms":49.10,"rss_mb":24.85,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.66,"settings_ms":0.09,"session_ms":0.00,"t_window_ms":23.16,"t_first_redraw_ms":23.11,"t_fonts_ms":4.24,"fonts_ms":1.26,"t_document_ms":3.87,"open_ms":0.87,"t_loaded_ms":22.34,"t_first_draw_ms":25.67,"t_first_frame_ms":47.60,"t_editable_ms":47.60,"rss_mb":24.46,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.65,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":23.72,"t_first_redraw_ms":23.66,"t_fonts_ms":4.25,"fonts_ms":1.29,"t_document_ms":3.85,"open_ms":0.86,"t_loaded_ms":22.86,"t_first_draw_ms":26.27,"t_first_frame_ms":48.37,"t_editable_ms":48.37,"rss_mb":24.77,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.73,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":23.56,"t_first_redraw_ms":23.50,"t_fonts_ms":4.35,"fonts_ms":1.28,"t_document_ms":3.95,"open_ms":0.87,"t_loaded_ms":22.69,"t_first_draw_ms":26.15,"t_first_frame_ms":48.69,"t_editable_ms":48.69,"rss_mb":24.62,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.70,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":24.16,"t_first_redraw_ms":24.11,"t_fonts_ms":4.30,"fonts_ms":1.29,"t_document_ms":3.94,"open_ms":0.89,"t_loaded_ms":23.35,"t_first_draw_ms":26.67,"t_first_frame_ms":48.73,"t_editable_ms":48.73,"rss_mb":24.62,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.68,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":23.82,"t_first_redraw_ms":23.76,"t_fonts_ms":4.34,"fonts_ms":1.32,"t_document_ms":3.91,"open_ms":0.87,"t_loaded_ms":22.96,"t_first_draw_ms":26.49,"t_first_frame_ms":48.28,"t_editable_ms":48.28,"rss_mb":24.37,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
```

</details>
