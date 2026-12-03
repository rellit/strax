# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --file testdata/generated/diff-10mb-left.log --label m13`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-03 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | x11 (GNOME), Fenster über X11 (`DISPLAY=:77`) |
| Renderer | tiny-skia (angefordert: software) |
| wgpu-Backend | – |
| Adapter | – (Quelle: –) |
| Schrift | JetBrains Mono |
| Oberflächenschrift | Adwaita Sans |
| t0-Quelle | harness |
| Datei | `testdata/generated/diff-10mb-left.log` (10485776 Bytes, 102433 Zeilen) |
| Vergleich | keiner |
| Sitzung | keine (eigener leerer Datenordner) |
| Einstellungen | settings.toml aus der Vorlage, unverändert (eigener Ordner unter `target/`) |
| Läufe | 20 |
| Programm | 22178288 Bytes, Commit 7ff242f |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.7 | 1.9 | 1.7 | 1.9 | 1.9 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 23.7 | 24.4 | 23.3 | 24.6 | 24.6 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.8 | 3.0 | 2.8 | 3.1 | 3.0 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 13.7 | 14.1 | 13.3 | 14.3 | 14.0 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 16.6 | 17.1 | 16.3 | 17.3 | 17.1 |
| `t_loaded_ms` | Dokument in der Oberfläche | 23.7 | 24.4 | 23.3 | 24.6 | 24.6 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 25.0 | 25.7 | 24.6 | 25.9 | 25.9 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 38.5 | 39.3 | 38.1 | 39.6 | 39.6 |
| `t_editable_ms` | editierbar | 38.5 | 39.3 | 38.1 | 39.6 | 39.6 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.9 | 0.9 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 21.7 | 22.3 | 21.4 | 22.4 | 22.4 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 34.8 | 34.9 | 34.6 | 34.9 | 34.9 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 38.5 ms – erreicht; p95 39.3 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.90,"settings_ms":0.07,"session_ms":0.02,"t_window_ms":17.06,"t_first_redraw_ms":14.01,"t_fonts_ms":3.05,"fonts_ms":0.89,"t_document_ms":24.60,"open_ms":22.43,"t_loaded_ms":24.64,"t_first_draw_ms":25.95,"t_first_frame_ms":39.57,"t_editable_ms":39.57,"rss_mb":34.88,"file_bytes":10485776.00,"lines":102433.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.69,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":16.64,"t_first_redraw_ms":13.67,"t_fonts_ms":2.77,"fonts_ms":0.87,"t_document_ms":23.43,"open_ms":21.52,"t_loaded_ms":23.46,"t_first_draw_ms":24.73,"t_first_frame_ms":38.29,"t_editable_ms":38.29,"rss_mb":34.77,"file_bytes":10485776.00,"lines":102433.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.91,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":17.27,"t_first_redraw_ms":14.30,"t_fonts_ms":3.01,"fonts_ms":0.91,"t_document_ms":23.83,"open_ms":21.71,"t_loaded_ms":23.85,"t_first_draw_ms":25.11,"t_first_frame_ms":38.62,"t_editable_ms":38.62,"rss_mb":34.75,"file_bytes":10485776.00,"lines":102433.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.75,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":16.89,"t_first_redraw_ms":13.80,"t_fonts_ms":2.82,"fonts_ms":0.86,"t_document_ms":24.03,"open_ms":22.06,"t_loaded_ms":24.06,"t_first_draw_ms":25.32,"t_first_frame_ms":38.87,"t_editable_ms":38.87,"rss_mb":34.66,"file_bytes":10485776.00,"lines":102433.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.70,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":16.62,"t_first_redraw_ms":13.67,"t_fonts_ms":2.80,"fonts_ms":0.88,"t_document_ms":23.31,"open_ms":21.38,"t_loaded_ms":23.33,"t_first_draw_ms":24.61,"t_first_frame_ms":38.13,"t_editable_ms":38.13,"rss_mb":34.85,"file_bytes":10485776.00,"lines":102433.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.92,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":17.04,"t_first_redraw_ms":14.07,"t_fonts_ms":3.06,"fonts_ms":0.91,"t_document_ms":23.61,"open_ms":21.45,"t_loaded_ms":23.63,"t_first_draw_ms":24.91,"t_first_frame_ms":38.53,"t_editable_ms":38.53,"rss_mb":34.66,"file_bytes":10485776.00,"lines":102433.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.70,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":16.63,"t_first_redraw_ms":13.50,"t_fonts_ms":2.79,"fonts_ms":0.91,"t_document_ms":23.36,"open_ms":21.45,"t_loaded_ms":23.38,"t_first_draw_ms":24.67,"t_first_frame_ms":38.07,"t_editable_ms":38.07,"rss_mb":34.61,"file_bytes":10485776.00,"lines":102433.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.69,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":16.70,"t_first_redraw_ms":13.73,"t_fonts_ms":2.79,"fonts_ms":0.90,"t_document_ms":23.94,"open_ms":22.04,"t_loaded_ms":23.97,"t_first_draw_ms":25.28,"t_first_frame_ms":38.69,"t_editable_ms":38.69,"rss_mb":34.84,"file_bytes":10485776.00,"lines":102433.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.89,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":16.67,"t_first_redraw_ms":13.71,"t_fonts_ms":2.99,"fonts_ms":0.91,"t_document_ms":23.70,"open_ms":21.60,"t_loaded_ms":23.72,"t_first_draw_ms":25.05,"t_first_frame_ms":38.56,"t_editable_ms":38.56,"rss_mb":34.69,"file_bytes":10485776.00,"lines":102433.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.68,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":16.60,"t_first_redraw_ms":13.64,"t_fonts_ms":2.75,"fonts_ms":0.88,"t_document_ms":23.64,"open_ms":21.75,"t_loaded_ms":23.66,"t_first_draw_ms":24.94,"t_first_frame_ms":38.47,"t_editable_ms":38.47,"rss_mb":34.77,"file_bytes":10485776.00,"lines":102433.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":16.64,"t_first_redraw_ms":13.67,"t_fonts_ms":2.75,"fonts_ms":0.89,"t_document_ms":23.74,"open_ms":21.86,"t_loaded_ms":23.77,"t_first_draw_ms":25.07,"t_first_frame_ms":38.71,"t_editable_ms":38.71,"rss_mb":34.79,"file_bytes":10485776.00,"lines":102433.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.89,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":16.82,"t_first_redraw_ms":13.70,"t_fonts_ms":3.00,"fonts_ms":0.90,"t_document_ms":23.90,"open_ms":21.79,"t_loaded_ms":23.92,"t_first_draw_ms":25.20,"t_first_frame_ms":38.65,"t_editable_ms":38.65,"rss_mb":34.91,"file_bytes":10485776.00,"lines":102433.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.70,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":16.94,"t_first_redraw_ms":13.81,"t_fonts_ms":2.80,"fonts_ms":0.89,"t_document_ms":24.23,"open_ms":22.31,"t_loaded_ms":24.26,"t_first_draw_ms":25.55,"t_first_frame_ms":39.09,"t_editable_ms":39.09,"rss_mb":34.86,"file_bytes":10485776.00,"lines":102433.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.68,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":16.57,"t_first_redraw_ms":13.60,"t_fonts_ms":2.75,"fonts_ms":0.87,"t_document_ms":23.42,"open_ms":21.52,"t_loaded_ms":23.44,"t_first_draw_ms":24.71,"t_first_frame_ms":38.27,"t_editable_ms":38.27,"rss_mb":34.75,"file_bytes":10485776.00,"lines":102433.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.89,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":16.60,"t_first_redraw_ms":13.65,"t_fonts_ms":3.01,"fonts_ms":0.90,"t_document_ms":24.42,"open_ms":22.29,"t_loaded_ms":24.44,"t_first_draw_ms":25.71,"t_first_frame_ms":39.32,"t_editable_ms":39.32,"rss_mb":34.74,"file_bytes":10485776.00,"lines":102433.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.73,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":16.62,"t_first_redraw_ms":13.62,"t_fonts_ms":2.82,"fonts_ms":0.87,"t_document_ms":23.41,"open_ms":21.45,"t_loaded_ms":23.44,"t_first_draw_ms":24.71,"t_first_frame_ms":38.20,"t_editable_ms":38.20,"rss_mb":34.77,"file_bytes":10485776.00,"lines":102433.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.70,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":16.62,"t_first_redraw_ms":13.66,"t_fonts_ms":2.77,"fonts_ms":0.88,"t_document_ms":23.35,"open_ms":21.44,"t_loaded_ms":23.37,"t_first_draw_ms":24.64,"t_first_frame_ms":38.22,"t_editable_ms":38.22,"rss_mb":34.69,"file_bytes":10485776.00,"lines":102433.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.89,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":16.74,"t_first_redraw_ms":13.62,"t_fonts_ms":2.98,"fonts_ms":0.88,"t_document_ms":23.92,"open_ms":21.79,"t_loaded_ms":23.94,"t_first_draw_ms":25.25,"t_first_frame_ms":38.84,"t_editable_ms":38.84,"rss_mb":34.68,"file_bytes":10485776.00,"lines":102433.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.76,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":16.40,"t_first_redraw_ms":13.43,"t_fonts_ms":2.85,"fonts_ms":0.87,"t_document_ms":23.60,"open_ms":21.61,"t_loaded_ms":23.62,"t_first_draw_ms":24.92,"t_first_frame_ms":38.39,"t_editable_ms":38.39,"rss_mb":34.69,"file_bytes":10485776.00,"lines":102433.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.68,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":16.27,"t_first_redraw_ms":13.30,"t_fonts_ms":2.78,"fonts_ms":0.87,"t_document_ms":23.52,"open_ms":21.61,"t_loaded_ms":23.55,"t_first_draw_ms":24.82,"t_first_frame_ms":38.35,"t_editable_ms":38.35,"rss_mb":34.77,"file_bytes":10485776.00,"lines":102433.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
