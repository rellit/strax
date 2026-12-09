# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label probe-abf2c90`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Programm | 23057680 Bytes, Release-Build von Commit abf2c90 (`--binary`) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 2.7 | 2.8 | 1.9 | 2.8 | 2.7 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 3.9 | 4.1 | 3.1 | 5.0 | 3.9 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 4.3 | 4.5 | 3.3 | 5.3 | 4.3 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 23.4 | 24.9 | 15.4 | 25.7 | 23.6 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 23.4 | 24.9 | 15.5 | 25.7 | 23.6 |
| `t_loaded_ms` | Dokument in der Oberfläche | 22.5 | 24.0 | 14.9 | 24.8 | 22.7 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 25.9 | 27.6 | 16.9 | 28.4 | 26.1 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 47.3 | 50.6 | 30.1 | 51.0 | 47.2 |
| `t_editable_ms` | editierbar | 47.3 | 50.6 | 30.1 | 51.0 | 47.2 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.3 | 1.4 | 1.2 | 2.4 | 1.3 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.9 | 1.1 | 0.8 | 2.1 | 0.9 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.4 | 24.6 | 24.0 | 24.6 | 24.1 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 47.3 ms – erreicht; p95 50.6 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.69,"settings_ms":0.09,"session_ms":0.02,"t_window_ms":23.65,"t_first_redraw_ms":23.59,"t_fonts_ms":4.28,"fonts_ms":1.28,"t_document_ms":3.93,"open_ms":0.89,"t_loaded_ms":22.72,"t_first_draw_ms":26.13,"t_first_frame_ms":47.18,"t_editable_ms":47.18,"rss_mb":24.09,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.72,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":24.17,"t_first_redraw_ms":24.12,"t_fonts_ms":4.38,"fonts_ms":1.35,"t_document_ms":3.99,"open_ms":0.94,"t_loaded_ms":23.28,"t_first_draw_ms":26.91,"t_first_frame_ms":49.30,"t_editable_ms":49.30,"rss_mb":24.32,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.91,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":15.46,"t_first_redraw_ms":15.42,"t_fonts_ms":3.31,"fonts_ms":1.18,"t_document_ms":3.12,"open_ms":0.94,"t_loaded_ms":14.88,"t_first_draw_ms":16.89,"t_first_frame_ms":30.13,"t_editable_ms":30.13,"rss_mb":24.49,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.70,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":23.24,"t_first_redraw_ms":23.19,"t_fonts_ms":4.32,"fonts_ms":1.29,"t_document_ms":3.99,"open_ms":0.91,"t_loaded_ms":22.35,"t_first_draw_ms":25.71,"t_first_frame_ms":47.40,"t_editable_ms":47.40,"rss_mb":24.50,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.55,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":22.34,"t_first_redraw_ms":22.28,"t_fonts_ms":4.16,"fonts_ms":1.34,"t_document_ms":3.78,"open_ms":0.93,"t_loaded_ms":21.54,"t_first_draw_ms":24.57,"t_first_frame_ms":45.50,"t_editable_ms":45.50,"rss_mb":24.33,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.96,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":16.03,"t_first_redraw_ms":15.97,"t_fonts_ms":3.36,"fonts_ms":1.18,"t_document_ms":3.08,"open_ms":0.86,"t_loaded_ms":15.14,"t_first_draw_ms":18.44,"t_first_frame_ms":40.91,"t_editable_ms":40.91,"rss_mb":24.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.59,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":22.18,"t_first_redraw_ms":22.13,"t_fonts_ms":4.24,"fonts_ms":1.34,"t_document_ms":3.86,"open_ms":0.93,"t_loaded_ms":21.34,"t_first_draw_ms":24.49,"t_first_frame_ms":45.17,"t_editable_ms":45.17,"rss_mb":24.50,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.55,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":22.23,"t_first_redraw_ms":22.17,"t_fonts_ms":4.08,"fonts_ms":1.26,"t_document_ms":3.77,"open_ms":0.92,"t_loaded_ms":21.41,"t_first_draw_ms":24.51,"t_first_frame_ms":45.12,"t_editable_ms":45.12,"rss_mb":24.17,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.52,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":22.16,"t_first_redraw_ms":22.11,"t_fonts_ms":4.09,"fonts_ms":1.29,"t_document_ms":3.76,"open_ms":0.92,"t_loaded_ms":21.36,"t_first_draw_ms":24.41,"t_first_frame_ms":44.95,"t_editable_ms":44.95,"rss_mb":24.18,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.89,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":15.48,"t_first_redraw_ms":15.44,"t_fonts_ms":3.27,"fonts_ms":1.17,"t_document_ms":3.28,"open_ms":1.13,"t_loaded_ms":14.89,"t_first_draw_ms":16.94,"t_first_frame_ms":30.47,"t_editable_ms":30.47,"rss_mb":24.43,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.81,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":24.41,"t_first_redraw_ms":24.36,"t_fonts_ms":4.40,"fonts_ms":1.29,"t_document_ms":4.07,"open_ms":0.92,"t_loaded_ms":23.49,"t_first_draw_ms":27.12,"t_first_frame_ms":49.78,"t_editable_ms":49.78,"rss_mb":24.51,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.74,"settings_ms":0.09,"session_ms":0.00,"t_window_ms":23.95,"t_first_redraw_ms":23.89,"t_fonts_ms":4.38,"fonts_ms":1.34,"t_document_ms":3.83,"open_ms":0.76,"t_loaded_ms":23.05,"t_first_draw_ms":26.49,"t_first_frame_ms":48.85,"t_editable_ms":48.85,"rss_mb":23.96,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.08,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":18.04,"t_first_redraw_ms":17.98,"t_fonts_ms":3.52,"fonts_ms":1.19,"t_document_ms":3.27,"open_ms":0.92,"t_loaded_ms":16.83,"t_first_draw_ms":21.17,"t_first_frame_ms":43.86,"t_editable_ms":43.86,"rss_mb":24.41,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.80,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":23.98,"t_first_redraw_ms":23.92,"t_fonts_ms":4.45,"fonts_ms":1.35,"t_document_ms":4.03,"open_ms":0.88,"t_loaded_ms":23.07,"t_first_draw_ms":26.68,"t_first_frame_ms":49.46,"t_editable_ms":49.46,"rss_mb":24.13,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.70,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":23.09,"t_first_redraw_ms":23.04,"t_fonts_ms":4.40,"fonts_ms":1.36,"t_document_ms":3.99,"open_ms":0.92,"t_loaded_ms":22.29,"t_first_draw_ms":25.34,"t_first_frame_ms":47.04,"t_editable_ms":47.04,"rss_mb":24.60,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.64,"settings_ms":0.08,"session_ms":0.02,"t_window_ms":24.00,"t_first_redraw_ms":23.94,"t_fonts_ms":4.27,"fonts_ms":1.30,"t_document_ms":3.92,"open_ms":0.94,"t_loaded_ms":23.09,"t_first_draw_ms":26.65,"t_first_frame_ms":49.67,"t_editable_ms":49.67,"rss_mb":24.35,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.78,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":24.48,"t_first_redraw_ms":24.43,"t_fonts_ms":4.42,"fonts_ms":1.32,"t_document_ms":4.05,"open_ms":0.93,"t_loaded_ms":23.56,"t_first_draw_ms":27.17,"t_first_frame_ms":50.36,"t_editable_ms":50.36,"rss_mb":24.40,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.72,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":24.46,"t_first_redraw_ms":24.40,"t_fonts_ms":4.37,"fonts_ms":1.31,"t_document_ms":4.01,"open_ms":0.92,"t_loaded_ms":23.61,"t_first_draw_ms":26.79,"t_first_frame_ms":47.95,"t_editable_ms":47.95,"rss_mb":24.46,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.64,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":25.73,"t_first_redraw_ms":25.67,"t_fonts_ms":5.27,"fonts_ms":2.35,"t_document_ms":5.04,"open_ms":2.09,"t_loaded_ms":24.82,"t_first_draw_ms":28.40,"t_first_frame_ms":50.95,"t_editable_ms":50.95,"rss_mb":24.46,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.78,"settings_ms":0.10,"session_ms":0.01,"t_window_ms":24.92,"t_first_redraw_ms":24.85,"t_fonts_ms":4.40,"fonts_ms":1.29,"t_document_ms":4.08,"open_ms":0.94,"t_loaded_ms":24.01,"t_first_draw_ms":27.57,"t_first_frame_ms":50.61,"t_editable_ms":50.61,"rss_mb":24.56,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
```

</details>
