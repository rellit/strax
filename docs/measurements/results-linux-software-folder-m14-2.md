# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m14-2 --session-folder .`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Programm | 22403696 Bytes, Commit 4b1ac9c (mit lokalen Änderungen) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.8 | 1.9 | 1.6 | 2.5 | 1.8 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.6 | 2.7 | 2.4 | 3.6 | 2.5 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.9 | 3.0 | 2.7 | 4.0 | 2.9 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 13.9 | 14.4 | 13.5 | 20.4 | 14.4 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 13.9 | 14.4 | 13.6 | 20.5 | 14.4 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.4 | 13.8 | 13.0 | 19.6 | 13.8 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 15.3 | 15.8 | 14.9 | 22.6 | 15.8 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 28.3 | 28.9 | 27.9 | 42.4 | 28.9 |
| `t_editable_ms` | editierbar | 28.3 | 28.9 | 27.9 | 42.4 | 28.9 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.9 | 1.2 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.6 | 0.6 | 0.5 | 0.8 | 0.6 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.6 | 23.7 | 23.2 | 23.8 | 23.6 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 28.3 ms – erreicht; p95 28.9 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.75,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":14.41,"t_first_redraw_ms":14.38,"t_fonts_ms":2.88,"fonts_ms":0.89,"t_document_ms":2.54,"open_ms":0.55,"t_loaded_ms":13.84,"t_first_draw_ms":15.77,"t_first_frame_ms":28.95,"t_editable_ms":28.95,"rss_mb":23.61,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.84,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":13.95,"t_first_redraw_ms":13.91,"t_fonts_ms":2.95,"fonts_ms":0.89,"t_document_ms":2.62,"open_ms":0.55,"t_loaded_ms":13.37,"t_first_draw_ms":15.30,"t_first_frame_ms":28.28,"t_editable_ms":28.28,"rss_mb":23.49,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.69,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":13.80,"t_first_redraw_ms":13.76,"t_fonts_ms":2.80,"fonts_ms":0.88,"t_document_ms":2.48,"open_ms":0.55,"t_loaded_ms":13.23,"t_first_draw_ms":15.18,"t_first_frame_ms":28.15,"t_editable_ms":28.15,"rss_mb":23.48,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.72,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":13.70,"t_first_redraw_ms":13.67,"t_fonts_ms":2.81,"fonts_ms":0.87,"t_document_ms":2.49,"open_ms":0.54,"t_loaded_ms":13.13,"t_first_draw_ms":15.09,"t_first_frame_ms":28.10,"t_editable_ms":28.10,"rss_mb":23.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.82,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":13.93,"t_first_redraw_ms":13.89,"t_fonts_ms":2.93,"fonts_ms":0.90,"t_document_ms":2.64,"open_ms":0.58,"t_loaded_ms":13.36,"t_first_draw_ms":15.33,"t_first_frame_ms":28.41,"t_editable_ms":28.41,"rss_mb":23.66,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":13.62,"t_first_redraw_ms":13.58,"t_fonts_ms":2.76,"fonts_ms":0.87,"t_document_ms":2.47,"open_ms":0.56,"t_loaded_ms":13.06,"t_first_draw_ms":14.98,"t_first_frame_ms":28.08,"t_editable_ms":28.08,"rss_mb":23.71,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.64,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":13.58,"t_first_redraw_ms":13.54,"t_fonts_ms":2.73,"fonts_ms":0.88,"t_document_ms":2.44,"open_ms":0.58,"t_loaded_ms":13.02,"t_first_draw_ms":14.93,"t_first_frame_ms":27.87,"t_editable_ms":27.87,"rss_mb":23.69,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.85,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":13.91,"t_first_redraw_ms":13.88,"t_fonts_ms":2.98,"fonts_ms":0.92,"t_document_ms":2.64,"open_ms":0.55,"t_loaded_ms":13.35,"t_first_draw_ms":15.26,"t_first_frame_ms":28.31,"t_editable_ms":28.31,"rss_mb":23.56,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":13.83,"t_first_redraw_ms":13.79,"t_fonts_ms":2.79,"fonts_ms":0.90,"t_document_ms":2.45,"open_ms":0.54,"t_loaded_ms":13.22,"t_first_draw_ms":15.20,"t_first_frame_ms":28.31,"t_editable_ms":28.31,"rss_mb":23.29,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.75,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":13.84,"t_first_redraw_ms":13.81,"t_fonts_ms":2.85,"fonts_ms":0.90,"t_document_ms":2.54,"open_ms":0.54,"t_loaded_ms":13.28,"t_first_draw_ms":15.24,"t_first_frame_ms":28.31,"t_editable_ms":28.31,"rss_mb":23.66,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.82,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":13.81,"t_first_redraw_ms":13.77,"t_fonts_ms":2.92,"fonts_ms":0.89,"t_document_ms":2.62,"open_ms":0.56,"t_loaded_ms":13.23,"t_first_draw_ms":15.17,"t_first_frame_ms":28.11,"t_editable_ms":28.11,"rss_mb":23.70,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.46,"settings_ms":0.07,"session_ms":0.02,"t_window_ms":20.48,"t_first_redraw_ms":20.42,"t_fonts_ms":3.99,"fonts_ms":1.22,"t_document_ms":3.60,"open_ms":0.81,"t_loaded_ms":19.62,"t_first_draw_ms":22.61,"t_first_frame_ms":42.36,"t_editable_ms":42.36,"rss_mb":23.70,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.90,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":14.33,"t_first_redraw_ms":14.29,"t_fonts_ms":3.02,"fonts_ms":0.89,"t_document_ms":2.70,"open_ms":0.55,"t_loaded_ms":13.74,"t_first_draw_ms":15.72,"t_first_frame_ms":28.73,"t_editable_ms":28.73,"rss_mb":23.84,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.84,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":14.33,"t_first_redraw_ms":14.29,"t_fonts_ms":2.97,"fonts_ms":0.90,"t_document_ms":2.64,"open_ms":0.55,"t_loaded_ms":13.76,"t_first_draw_ms":15.69,"t_first_frame_ms":28.83,"t_editable_ms":28.83,"rss_mb":23.25,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.83,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":13.83,"t_first_redraw_ms":13.80,"t_fonts_ms":2.96,"fonts_ms":0.91,"t_document_ms":2.61,"open_ms":0.54,"t_loaded_ms":13.27,"t_first_draw_ms":15.25,"t_first_frame_ms":28.27,"t_editable_ms":28.27,"rss_mb":23.71,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.72,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":14.03,"t_first_redraw_ms":14.00,"t_fonts_ms":2.84,"fonts_ms":0.90,"t_document_ms":2.53,"open_ms":0.56,"t_loaded_ms":13.44,"t_first_draw_ms":15.42,"t_first_frame_ms":28.51,"t_editable_ms":28.51,"rss_mb":23.73,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.79,"settings_ms":0.06,"session_ms":0.03,"t_window_ms":14.08,"t_first_redraw_ms":14.05,"t_fonts_ms":2.90,"fonts_ms":0.87,"t_document_ms":2.58,"open_ms":0.55,"t_loaded_ms":13.49,"t_first_draw_ms":15.46,"t_first_frame_ms":28.52,"t_editable_ms":28.52,"rss_mb":23.56,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.69,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":13.92,"t_first_redraw_ms":13.88,"t_fonts_ms":2.78,"fonts_ms":0.88,"t_document_ms":2.48,"open_ms":0.55,"t_loaded_ms":13.36,"t_first_draw_ms":15.28,"t_first_frame_ms":28.37,"t_editable_ms":28.37,"rss_mb":23.34,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.88,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":13.95,"t_first_redraw_ms":13.91,"t_fonts_ms":3.03,"fonts_ms":0.91,"t_document_ms":2.67,"open_ms":0.55,"t_loaded_ms":13.38,"t_first_draw_ms":15.33,"t_first_frame_ms":28.55,"t_editable_ms":28.55,"rss_mb":23.66,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.92,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":14.26,"t_first_redraw_ms":14.22,"t_fonts_ms":3.05,"fonts_ms":0.90,"t_document_ms":2.73,"open_ms":0.56,"t_loaded_ms":13.68,"t_first_draw_ms":15.69,"t_first_frame_ms":28.89,"t_editable_ms":28.89,"rss_mb":23.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
