# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label v02-vorher`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| `t_main_ms` | Prozessstart → `main` | 2.7 | 2.9 | 1.9 | 2.9 | 2.8 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 3.9 | 4.1 | 3.1 | 12.8 | 12.8 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 4.3 | 4.5 | 3.4 | 4.5 | 4.2 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 23.6 | 24.4 | 16.0 | 35.5 | 35.5 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 23.6 | 24.5 | 16.0 | 35.5 | 35.5 |
| `t_loaded_ms` | Dokument in der Oberfläche | 22.8 | 23.6 | 15.2 | 34.8 | 34.8 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 26.1 | 26.9 | 18.2 | 37.6 | 37.6 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 47.7 | 48.8 | 36.7 | 58.4 | 58.4 |
| `t_editable_ms` | editierbar | 47.7 | 48.8 | 36.7 | 58.4 | 58.4 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.3 | 1.4 | 1.0 | 1.5 | 1.0 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.9 | 1.0 | 0.8 | 9.6 | 9.6 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.6 | 24.8 | 24.3 | 24.8 | 24.3 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 47.7 ms – erreicht; p95 48.8 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.84,"settings_ms":0.10,"session_ms":0.01,"t_window_ms":35.53,"t_first_redraw_ms":35.48,"t_fonts_ms":4.21,"fonts_ms":1.04,"t_document_ms":12.81,"open_ms":9.60,"t_loaded_ms":34.76,"t_first_draw_ms":37.65,"t_first_frame_ms":58.43,"t_editable_ms":58.43,"rss_mb":24.32,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.85,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":24.00,"t_first_redraw_ms":23.94,"t_fonts_ms":4.48,"fonts_ms":1.29,"t_document_ms":4.04,"open_ms":0.83,"t_loaded_ms":23.12,"t_first_draw_ms":26.45,"t_first_frame_ms":48.44,"t_editable_ms":48.44,"rss_mb":24.75,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.53,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":22.48,"t_first_redraw_ms":22.43,"t_fonts_ms":4.12,"fonts_ms":1.30,"t_document_ms":3.73,"open_ms":0.88,"t_loaded_ms":21.68,"t_first_draw_ms":24.78,"t_first_frame_ms":45.45,"t_editable_ms":45.45,"rss_mb":24.68,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.43,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":20.55,"t_first_redraw_ms":20.50,"t_fonts_ms":3.96,"fonts_ms":1.24,"t_document_ms":3.61,"open_ms":0.86,"t_loaded_ms":19.82,"t_first_draw_ms":22.53,"t_first_frame_ms":36.71,"t_editable_ms":36.71,"rss_mb":24.68,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.75,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":24.51,"t_first_redraw_ms":24.45,"t_fonts_ms":4.38,"fonts_ms":1.34,"t_document_ms":3.99,"open_ms":0.89,"t_loaded_ms":23.65,"t_first_draw_ms":26.92,"t_first_frame_ms":48.63,"t_editable_ms":48.63,"rss_mb":24.60,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.76,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":24.03,"t_first_redraw_ms":23.97,"t_fonts_ms":4.45,"fonts_ms":1.35,"t_document_ms":3.97,"open_ms":0.85,"t_loaded_ms":23.17,"t_first_draw_ms":26.66,"t_first_frame_ms":48.59,"t_editable_ms":48.59,"rss_mb":24.76,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.77,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":23.90,"t_first_redraw_ms":23.85,"t_fonts_ms":4.39,"fonts_ms":1.30,"t_document_ms":4.05,"open_ms":0.90,"t_loaded_ms":23.11,"t_first_draw_ms":26.43,"t_first_frame_ms":48.45,"t_editable_ms":48.45,"rss_mb":24.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.69,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":23.58,"t_first_redraw_ms":23.53,"t_fonts_ms":4.29,"fonts_ms":1.28,"t_document_ms":3.92,"open_ms":0.87,"t_loaded_ms":22.80,"t_first_draw_ms":26.09,"t_first_frame_ms":46.25,"t_editable_ms":46.25,"rss_mb":24.48,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.55,"settings_ms":0.09,"session_ms":0.00,"t_window_ms":22.88,"t_first_redraw_ms":22.82,"t_fonts_ms":4.34,"fonts_ms":1.47,"t_document_ms":3.75,"open_ms":0.86,"t_loaded_ms":22.01,"t_first_draw_ms":25.50,"t_first_frame_ms":47.66,"t_editable_ms":47.66,"rss_mb":24.63,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.78,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":23.94,"t_first_redraw_ms":23.87,"t_fonts_ms":4.46,"fonts_ms":1.34,"t_document_ms":4.00,"open_ms":0.85,"t_loaded_ms":23.07,"t_first_draw_ms":26.51,"t_first_frame_ms":48.77,"t_editable_ms":48.77,"rss_mb":24.48,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.79,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":23.88,"t_first_redraw_ms":23.83,"t_fonts_ms":4.42,"fonts_ms":1.31,"t_document_ms":3.99,"open_ms":0.87,"t_loaded_ms":23.02,"t_first_draw_ms":26.45,"t_first_frame_ms":47.98,"t_editable_ms":47.98,"rss_mb":24.65,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.50,"settings_ms":0.09,"session_ms":0.00,"t_window_ms":21.75,"t_first_redraw_ms":21.71,"t_fonts_ms":4.09,"fonts_ms":1.27,"t_document_ms":3.69,"open_ms":0.85,"t_loaded_ms":20.97,"t_first_draw_ms":23.89,"t_first_frame_ms":43.60,"t_editable_ms":43.60,"rss_mb":24.36,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.95,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":16.02,"t_first_redraw_ms":15.97,"t_fonts_ms":3.35,"fonts_ms":1.17,"t_document_ms":3.07,"open_ms":0.85,"t_loaded_ms":15.22,"t_first_draw_ms":18.24,"t_first_frame_ms":38.34,"t_editable_ms":38.34,"rss_mb":24.75,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.56,"settings_ms":0.09,"session_ms":0.00,"t_window_ms":23.42,"t_first_redraw_ms":23.35,"t_fonts_ms":4.15,"fonts_ms":1.29,"t_document_ms":3.75,"open_ms":0.86,"t_loaded_ms":22.58,"t_first_draw_ms":25.94,"t_first_frame_ms":47.83,"t_editable_ms":47.83,"rss_mb":24.66,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.85,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":23.71,"t_first_redraw_ms":23.66,"t_fonts_ms":4.32,"fonts_ms":1.16,"t_document_ms":4.09,"open_ms":0.88,"t_loaded_ms":22.89,"t_first_draw_ms":26.12,"t_first_frame_ms":47.37,"t_editable_ms":47.37,"rss_mb":24.37,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.54,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":22.30,"t_first_redraw_ms":22.24,"t_fonts_ms":4.10,"fonts_ms":1.28,"t_document_ms":3.77,"open_ms":0.91,"t_loaded_ms":21.52,"t_first_draw_ms":24.56,"t_first_frame_ms":44.75,"t_editable_ms":44.75,"rss_mb":24.64,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.72,"settings_ms":0.09,"session_ms":0.00,"t_window_ms":24.21,"t_first_redraw_ms":24.15,"t_fonts_ms":4.40,"fonts_ms":1.36,"t_document_ms":4.06,"open_ms":0.98,"t_loaded_ms":23.31,"t_first_draw_ms":26.89,"t_first_frame_ms":48.58,"t_editable_ms":48.58,"rss_mb":24.54,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.42,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":21.35,"t_first_redraw_ms":21.30,"t_fonts_ms":3.99,"fonts_ms":1.28,"t_document_ms":3.58,"open_ms":0.85,"t_loaded_ms":20.60,"t_first_draw_ms":23.41,"t_first_frame_ms":42.62,"t_editable_ms":42.62,"rss_mb":24.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.46,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":23.32,"t_first_redraw_ms":23.27,"t_fonts_ms":4.09,"fonts_ms":1.32,"t_document_ms":3.62,"open_ms":0.84,"t_loaded_ms":22.45,"t_first_draw_ms":25.80,"t_first_frame_ms":47.49,"t_editable_ms":47.49,"rss_mb":24.68,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.68,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":24.02,"t_first_redraw_ms":23.97,"t_fonts_ms":4.34,"fonts_ms":1.34,"t_document_ms":3.91,"open_ms":0.87,"t_loaded_ms":23.02,"t_first_draw_ms":26.63,"t_first_frame_ms":48.49,"t_editable_ms":48.49,"rss_mb":24.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
```

</details>
