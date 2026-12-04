# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label v01-kalt --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"' --session-tabs 50`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-03 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über X11 (`DISPLAY=:79`) |
| Renderer | tiny-skia (angefordert: software) |
| wgpu-Backend | – |
| Adapter | – (Quelle: –) |
| Schrift | JetBrains Mono |
| Oberflächenschrift | Adwaita Sans |
| t0-Quelle | harness |
| Datei | `testdata/generated/utf8-100k.txt` (102402 Bytes, 1475 Zeilen) |
| Vergleich | keiner |
| Sitzung | ein Fenster mit 50 Tabs, die Datei als letzter und aktiver (`--session-tabs 50`); geladen wird nur der aktive |
| Einstellungen | settings.toml aus der Vorlage, unverändert (eigener Ordner unter `target/`) |
| Läufe | 20 |
| Programm | 22658512 Bytes, Commit 5036dc6 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 12.2 | 12.2 | 11.5 | 12.9 | 12.2 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `t_document_ms` | Datei geladen (eigener Thread) | 13.2 | 13.3 | 12.6 | 13.9 | 13.2 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 13.5 | 13.7 | 12.9 | 14.2 | 13.4 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 26.0 | 26.6 | 25.5 | 27.4 | 25.9 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 26.1 | 26.6 | 25.6 | 27.4 | 26.0 |
| `t_loaded_ms` | Dokument in der Oberfläche | 25.0 | 25.6 | 24.4 | 26.3 | 24.9 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 27.6 | 28.1 | 27.0 | 28.9 | 27.4 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 41.2 | 42.5 | 40.5 | 43.1 | 40.8 |
| `t_editable_ms` | editierbar | 41.2 | 42.5 | 40.5 | 43.1 | 40.8 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.0 | 1.1 | 1.0 | 1.1 | 1.0 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.7 | 0.7 | 0.7 | 0.7 | 0.7 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.9 | 24.1 | 23.6 | 24.3 | 23.9 |
| `tabs` | Tabs im Fenster | 50.0 | 50.0 | 50.0 | 50.0 | 50.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 41.2 ms – erreicht; p95 42.5 ms – erreicht. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.15,"settings_ms":0.06,"session_ms":0.13,"t_window_ms":25.99,"t_first_redraw_ms":25.95,"t_fonts_ms":13.45,"fonts_ms":0.98,"t_document_ms":13.17,"open_ms":0.68,"t_loaded_ms":24.91,"t_first_draw_ms":27.44,"t_first_frame_ms":40.83,"t_editable_ms":40.83,"rss_mb":23.89,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.24,"settings_ms":0.05,"session_ms":0.14,"t_window_ms":26.30,"t_first_redraw_ms":26.25,"t_fonts_ms":13.58,"fonts_ms":1.01,"t_document_ms":13.31,"open_ms":0.71,"t_loaded_ms":25.18,"t_first_draw_ms":27.72,"t_first_frame_ms":41.31,"t_editable_ms":41.31,"rss_mb":24.09,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.07,"settings_ms":0.05,"session_ms":0.14,"t_window_ms":25.97,"t_first_redraw_ms":25.92,"t_fonts_ms":13.40,"fonts_ms":0.98,"t_document_ms":13.11,"open_ms":0.68,"t_loaded_ms":24.89,"t_first_draw_ms":27.39,"t_first_frame_ms":40.89,"t_editable_ms":40.89,"rss_mb":23.87,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.52,"settings_ms":0.06,"session_ms":0.13,"t_window_ms":25.55,"t_first_redraw_ms":25.50,"t_fonts_ms":12.94,"fonts_ms":1.07,"t_document_ms":12.60,"open_ms":0.70,"t_loaded_ms":24.44,"t_first_draw_ms":27.03,"t_first_frame_ms":40.55,"t_editable_ms":40.55,"rss_mb":23.96,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.17,"settings_ms":0.05,"session_ms":0.13,"t_window_ms":26.21,"t_first_redraw_ms":26.16,"t_fonts_ms":13.47,"fonts_ms":0.98,"t_document_ms":13.21,"open_ms":0.70,"t_loaded_ms":25.11,"t_first_draw_ms":27.66,"t_first_frame_ms":41.45,"t_editable_ms":41.45,"rss_mb":23.78,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.17,"settings_ms":0.06,"session_ms":0.12,"t_window_ms":25.98,"t_first_redraw_ms":25.93,"t_fonts_ms":13.48,"fonts_ms":0.99,"t_document_ms":13.20,"open_ms":0.68,"t_loaded_ms":24.89,"t_first_draw_ms":27.42,"t_first_frame_ms":40.78,"t_editable_ms":40.78,"rss_mb":23.74,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.23,"settings_ms":0.05,"session_ms":0.13,"t_window_ms":27.44,"t_first_redraw_ms":27.39,"t_fonts_ms":13.58,"fonts_ms":1.02,"t_document_ms":13.26,"open_ms":0.68,"t_loaded_ms":26.30,"t_first_draw_ms":28.89,"t_first_frame_ms":43.09,"t_editable_ms":43.09,"rss_mb":23.88,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.16,"settings_ms":0.05,"session_ms":0.13,"t_window_ms":26.32,"t_first_redraw_ms":26.26,"t_fonts_ms":13.46,"fonts_ms":0.98,"t_document_ms":13.18,"open_ms":0.68,"t_loaded_ms":25.22,"t_first_draw_ms":27.72,"t_first_frame_ms":41.22,"t_editable_ms":41.22,"rss_mb":24.04,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.11,"settings_ms":0.05,"session_ms":0.14,"t_window_ms":25.99,"t_first_redraw_ms":25.93,"t_fonts_ms":13.44,"fonts_ms":1.00,"t_document_ms":13.19,"open_ms":0.73,"t_loaded_ms":24.89,"t_first_draw_ms":27.40,"t_first_frame_ms":40.88,"t_editable_ms":40.88,"rss_mb":23.80,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.16,"settings_ms":0.06,"session_ms":0.13,"t_window_ms":26.03,"t_first_redraw_ms":25.97,"t_fonts_ms":13.46,"fonts_ms":0.98,"t_document_ms":13.20,"open_ms":0.70,"t_loaded_ms":24.91,"t_first_draw_ms":28.07,"t_first_frame_ms":42.53,"t_editable_ms":42.53,"rss_mb":23.98,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.19,"settings_ms":0.06,"session_ms":0.13,"t_window_ms":26.58,"t_first_redraw_ms":26.53,"t_fonts_ms":13.52,"fonts_ms":1.00,"t_document_ms":13.22,"open_ms":0.69,"t_loaded_ms":25.47,"t_first_draw_ms":28.05,"t_first_frame_ms":41.49,"t_editable_ms":41.49,"rss_mb":24.29,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.14,"settings_ms":0.06,"session_ms":0.13,"t_window_ms":26.49,"t_first_redraw_ms":26.44,"t_fonts_ms":13.46,"fonts_ms":0.99,"t_document_ms":13.18,"open_ms":0.70,"t_loaded_ms":25.41,"t_first_draw_ms":27.90,"t_first_frame_ms":41.53,"t_editable_ms":41.53,"rss_mb":23.95,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.88,"settings_ms":0.05,"session_ms":0.14,"t_window_ms":26.64,"t_first_redraw_ms":26.59,"t_fonts_ms":14.19,"fonts_ms":0.98,"t_document_ms":13.94,"open_ms":0.71,"t_loaded_ms":25.57,"t_first_draw_ms":28.04,"t_first_frame_ms":41.65,"t_editable_ms":41.65,"rss_mb":24.12,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.10,"settings_ms":0.05,"session_ms":0.13,"t_window_ms":25.94,"t_first_redraw_ms":25.88,"t_fonts_ms":13.40,"fonts_ms":0.98,"t_document_ms":13.14,"open_ms":0.70,"t_loaded_ms":24.84,"t_first_draw_ms":27.35,"t_first_frame_ms":40.79,"t_editable_ms":40.79,"rss_mb":23.89,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.24,"settings_ms":0.05,"session_ms":0.14,"t_window_ms":26.32,"t_first_redraw_ms":26.27,"t_fonts_ms":13.68,"fonts_ms":1.11,"t_document_ms":13.27,"open_ms":0.69,"t_loaded_ms":25.19,"t_first_draw_ms":27.76,"t_first_frame_ms":41.21,"t_editable_ms":41.21,"rss_mb":23.68,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.15,"settings_ms":0.06,"session_ms":0.13,"t_window_ms":26.11,"t_first_redraw_ms":26.06,"t_fonts_ms":13.48,"fonts_ms":1.00,"t_document_ms":13.22,"open_ms":0.72,"t_loaded_ms":25.00,"t_first_draw_ms":27.54,"t_first_frame_ms":41.13,"t_editable_ms":41.13,"rss_mb":23.73,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.62,"settings_ms":0.05,"session_ms":0.13,"t_window_ms":25.84,"t_first_redraw_ms":25.79,"t_fonts_ms":12.94,"fonts_ms":1.01,"t_document_ms":12.66,"open_ms":0.71,"t_loaded_ms":24.71,"t_first_draw_ms":27.66,"t_first_frame_ms":41.56,"t_editable_ms":41.56,"rss_mb":23.64,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.03,"settings_ms":0.05,"session_ms":0.13,"t_window_ms":25.67,"t_first_redraw_ms":25.61,"t_fonts_ms":13.35,"fonts_ms":1.00,"t_document_ms":13.10,"open_ms":0.73,"t_loaded_ms":24.61,"t_first_draw_ms":27.11,"t_first_frame_ms":40.63,"t_editable_ms":40.63,"rss_mb":23.89,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.15,"settings_ms":0.06,"session_ms":0.13,"t_window_ms":26.13,"t_first_redraw_ms":26.07,"t_fonts_ms":13.46,"fonts_ms":0.99,"t_document_ms":13.18,"open_ms":0.69,"t_loaded_ms":25.02,"t_first_draw_ms":27.55,"t_first_frame_ms":40.92,"t_editable_ms":40.92,"rss_mb":23.69,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.16,"settings_ms":0.06,"session_ms":0.13,"t_window_ms":25.90,"t_first_redraw_ms":25.85,"t_fonts_ms":13.46,"fonts_ms":0.97,"t_document_ms":13.19,"open_ms":0.69,"t_loaded_ms":24.81,"t_first_draw_ms":27.39,"t_first_frame_ms":40.83,"t_editable_ms":40.83,"rss_mb":23.69,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
