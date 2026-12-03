# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m14-50k --session-folder /tmp/files50k`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Sitzung | ein Fenster, die Datei als einziger Tab; im Fenster ist der Ordner `/tmp/files50k` geöffnet und der Dateibaum eingeblendet (`--session-folder`) |
| Einstellungen | settings.toml aus der Vorlage, unverändert (eigener Ordner unter `target/`) |
| Läufe | 20 |
| Programm | 22403696 Bytes, Commit 4b1ac9c (mit lokalen Änderungen) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.7 | 2.0 | 1.6 | 2.4 | 2.0 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.5 | 3.3 | 2.4 | 3.6 | 2.8 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.9 | 3.3 | 2.7 | 3.9 | 3.2 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 13.9 | 16.4 | 13.5 | 19.8 | 14.7 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 13.9 | 16.4 | 13.5 | 19.8 | 14.7 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.4 | 15.9 | 13.0 | 19.2 | 14.1 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 15.3 | 17.8 | 14.9 | 21.3 | 16.1 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 28.4 | 31.1 | 28.0 | 34.2 | 29.4 |
| `t_editable_ms` | editierbar | 28.4 | 31.1 | 28.0 | 34.2 | 29.4 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 1.2 | 0.8 | 1.2 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.6 | 0.6 | 0.5 | 0.8 | 0.6 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.6 | 23.8 | 23.3 | 23.9 | 23.7 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 28.4 ms – erreicht; p95 31.1 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.01,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":14.69,"t_first_redraw_ms":14.65,"t_fonts_ms":3.21,"fonts_ms":0.95,"t_document_ms":2.82,"open_ms":0.55,"t_loaded_ms":14.07,"t_first_draw_ms":16.13,"t_first_frame_ms":29.40,"t_editable_ms":29.40,"rss_mb":23.68,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.90,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":16.45,"t_first_redraw_ms":16.41,"t_fonts_ms":3.33,"fonts_ms":1.21,"t_document_ms":3.26,"open_ms":0.57,"t_loaded_ms":15.86,"t_first_draw_ms":17.84,"t_first_frame_ms":31.11,"t_editable_ms":31.11,"rss_mb":23.69,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.95,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":14.59,"t_first_redraw_ms":14.56,"t_fonts_ms":3.07,"fonts_ms":0.90,"t_document_ms":2.76,"open_ms":0.55,"t_loaded_ms":14.02,"t_first_draw_ms":16.02,"t_first_frame_ms":29.31,"t_editable_ms":29.31,"rss_mb":23.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.83,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":14.33,"t_first_redraw_ms":14.30,"t_fonts_ms":2.93,"fonts_ms":0.89,"t_document_ms":2.63,"open_ms":0.57,"t_loaded_ms":13.76,"t_first_draw_ms":15.71,"t_first_frame_ms":28.80,"t_editable_ms":28.80,"rss_mb":23.63,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.43,"settings_ms":0.07,"session_ms":0.03,"t_window_ms":19.84,"t_first_redraw_ms":19.80,"t_fonts_ms":3.93,"fonts_ms":1.19,"t_document_ms":3.56,"open_ms":0.80,"t_loaded_ms":19.25,"t_first_draw_ms":21.27,"t_first_frame_ms":34.22,"t_editable_ms":34.22,"rss_mb":23.63,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.83,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":14.09,"t_first_redraw_ms":14.05,"t_fonts_ms":2.94,"fonts_ms":0.88,"t_document_ms":2.63,"open_ms":0.56,"t_loaded_ms":13.52,"t_first_draw_ms":15.46,"t_first_frame_ms":28.50,"t_editable_ms":28.50,"rss_mb":23.89,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.06,"session_ms":0.03,"t_window_ms":13.67,"t_first_redraw_ms":13.64,"t_fonts_ms":2.78,"fonts_ms":0.88,"t_document_ms":2.46,"open_ms":0.55,"t_loaded_ms":13.12,"t_first_draw_ms":15.04,"t_first_frame_ms":28.06,"t_editable_ms":28.06,"rss_mb":23.70,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.80,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":13.88,"t_first_redraw_ms":13.84,"t_fonts_ms":2.88,"fonts_ms":0.85,"t_document_ms":2.60,"open_ms":0.55,"t_loaded_ms":13.34,"t_first_draw_ms":15.24,"t_first_frame_ms":28.50,"t_editable_ms":28.50,"rss_mb":23.33,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.73,"settings_ms":0.06,"session_ms":0.03,"t_window_ms":14.14,"t_first_redraw_ms":14.10,"t_fonts_ms":2.85,"fonts_ms":0.88,"t_document_ms":2.52,"open_ms":0.55,"t_loaded_ms":13.59,"t_first_draw_ms":15.52,"t_first_frame_ms":28.57,"t_editable_ms":28.57,"rss_mb":23.65,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.71,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":13.71,"t_first_redraw_ms":13.68,"t_fonts_ms":2.84,"fonts_ms":0.92,"t_document_ms":2.50,"open_ms":0.56,"t_loaded_ms":13.14,"t_first_draw_ms":15.08,"t_first_frame_ms":28.12,"t_editable_ms":28.12,"rss_mb":23.71,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.69,"settings_ms":0.06,"session_ms":0.03,"t_window_ms":13.68,"t_first_redraw_ms":13.64,"t_fonts_ms":2.81,"fonts_ms":0.86,"t_document_ms":2.48,"open_ms":0.52,"t_loaded_ms":13.11,"t_first_draw_ms":15.05,"t_first_frame_ms":28.01,"t_editable_ms":28.01,"rss_mb":23.59,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.66,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":13.87,"t_first_redraw_ms":13.83,"t_fonts_ms":2.75,"fonts_ms":0.88,"t_document_ms":2.48,"open_ms":0.58,"t_loaded_ms":13.31,"t_first_draw_ms":15.26,"t_first_frame_ms":28.35,"t_editable_ms":28.35,"rss_mb":23.73,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.72,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":14.01,"t_first_redraw_ms":13.97,"t_fonts_ms":2.85,"fonts_ms":0.90,"t_document_ms":2.51,"open_ms":0.54,"t_loaded_ms":13.43,"t_first_draw_ms":15.39,"t_first_frame_ms":28.57,"t_editable_ms":28.57,"rss_mb":23.75,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.73,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":13.84,"t_first_redraw_ms":13.80,"t_fonts_ms":2.87,"fonts_ms":0.90,"t_document_ms":2.52,"open_ms":0.54,"t_loaded_ms":13.28,"t_first_draw_ms":15.24,"t_first_frame_ms":28.26,"t_editable_ms":28.26,"rss_mb":23.58,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.73,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":13.92,"t_first_redraw_ms":13.88,"t_fonts_ms":2.86,"fonts_ms":0.90,"t_document_ms":2.54,"open_ms":0.57,"t_loaded_ms":13.36,"t_first_draw_ms":15.28,"t_first_frame_ms":28.15,"t_editable_ms":28.15,"rss_mb":23.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.70,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":13.83,"t_first_redraw_ms":13.79,"t_fonts_ms":2.77,"fonts_ms":0.86,"t_document_ms":2.48,"open_ms":0.55,"t_loaded_ms":13.25,"t_first_draw_ms":15.24,"t_first_frame_ms":28.36,"t_editable_ms":28.36,"rss_mb":23.54,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.61,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":13.52,"t_first_redraw_ms":13.48,"t_fonts_ms":2.73,"fonts_ms":0.88,"t_document_ms":2.41,"open_ms":0.55,"t_loaded_ms":12.96,"t_first_draw_ms":14.89,"t_first_frame_ms":27.96,"t_editable_ms":27.96,"rss_mb":23.82,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.77,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":13.91,"t_first_redraw_ms":13.87,"t_fonts_ms":2.88,"fonts_ms":0.89,"t_document_ms":2.57,"open_ms":0.55,"t_loaded_ms":13.36,"t_first_draw_ms":15.28,"t_first_frame_ms":28.16,"t_editable_ms":28.16,"rss_mb":23.48,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.73,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":14.03,"t_first_redraw_ms":13.99,"t_fonts_ms":2.82,"fonts_ms":0.87,"t_document_ms":2.54,"open_ms":0.56,"t_loaded_ms":13.48,"t_first_draw_ms":15.41,"t_first_frame_ms":28.53,"t_editable_ms":28.53,"rss_mb":23.52,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.70,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":13.83,"t_first_redraw_ms":13.79,"t_fonts_ms":2.87,"fonts_ms":0.97,"t_document_ms":2.48,"open_ms":0.56,"t_loaded_ms":13.26,"t_first_draw_ms":15.22,"t_first_frame_ms":28.30,"t_editable_ms":28.30,"rss_mb":23.37,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
