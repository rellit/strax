# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m10-merge-main`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-03 |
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
| Sitzung | keine (eigener leerer Datenordner) |
| Einstellungen | settings.toml aus der Vorlage, unverändert (eigener Ordner unter `target/`) |
| Läufe | 20 |
| Programm | 21593072 Bytes, Commit 19a16db (main mit M11 und Syntax, ohne die neue Oberfläche) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.7 | 1.7 | 1.6 | 17.5 | 17.5 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.4 | 2.5 | 2.3 | 18.2 | 18.2 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.7 | 2.8 | 2.6 | 19.1 | 19.1 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 13.2 | 13.6 | 13.0 | 31.1 | 31.1 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 13.2 | 13.7 | 13.0 | 31.1 | 31.1 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.0 | 13.5 | 12.8 | 31.0 | 31.0 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 14.9 | 15.3 | 14.7 | 32.9 | 32.9 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 24.0 | 24.5 | 23.6 | 42.0 | 42.0 |
| `t_editable_ms` | editierbar | 24.0 | 24.5 | 23.6 | 42.0 | 42.0 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.8 | 1.4 | 1.4 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.6 | 0.6 | 0.5 | 0.6 | 0.5 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 22.6 | 22.8 | 22.4 | 22.8 | 22.4 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 24.0 ms – erreicht; p95 24.5 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":17.52,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":31.14,"t_first_redraw_ms":31.12,"t_fonts_ms":19.14,"fonts_ms":1.43,"t_document_ms":18.25,"open_ms":0.52,"t_loaded_ms":30.96,"t_first_draw_ms":32.87,"t_first_frame_ms":41.98,"t_editable_ms":41.98,"rss_mb":22.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.66,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.19,"t_first_redraw_ms":13.18,"t_fonts_ms":2.66,"fonts_ms":0.84,"t_document_ms":2.41,"open_ms":0.54,"t_loaded_ms":12.99,"t_first_draw_ms":14.93,"t_first_frame_ms":23.85,"t_editable_ms":23.85,"rss_mb":22.79,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.66,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.48,"t_first_redraw_ms":13.46,"t_fonts_ms":2.70,"fonts_ms":0.86,"t_document_ms":2.40,"open_ms":0.54,"t_loaded_ms":13.29,"t_first_draw_ms":15.15,"t_first_frame_ms":24.08,"t_editable_ms":24.08,"rss_mb":22.59,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.18,"t_first_redraw_ms":13.16,"t_fonts_ms":2.71,"fonts_ms":0.84,"t_document_ms":2.42,"open_ms":0.54,"t_loaded_ms":12.99,"t_first_draw_ms":14.83,"t_first_frame_ms":23.94,"t_editable_ms":23.94,"rss_mb":22.60,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.60,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.02,"t_first_redraw_ms":13.00,"t_fonts_ms":2.67,"fonts_ms":0.88,"t_document_ms":2.36,"open_ms":0.56,"t_loaded_ms":12.83,"t_first_draw_ms":14.67,"t_first_frame_ms":23.60,"t_editable_ms":23.60,"rss_mb":22.63,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.66,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.18,"t_first_redraw_ms":13.16,"t_fonts_ms":2.71,"fonts_ms":0.86,"t_document_ms":2.41,"open_ms":0.54,"t_loaded_ms":12.99,"t_first_draw_ms":14.85,"t_first_frame_ms":23.91,"t_editable_ms":23.91,"rss_mb":22.72,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.61,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.07,"t_first_redraw_ms":13.05,"t_fonts_ms":2.66,"fonts_ms":0.84,"t_document_ms":2.34,"open_ms":0.52,"t_loaded_ms":12.88,"t_first_draw_ms":14.81,"t_first_frame_ms":23.90,"t_editable_ms":23.90,"rss_mb":22.54,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.66,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.66,"t_first_redraw_ms":13.64,"t_fonts_ms":2.72,"fonts_ms":0.87,"t_document_ms":2.40,"open_ms":0.55,"t_loaded_ms":13.47,"t_first_draw_ms":15.35,"t_first_frame_ms":24.49,"t_editable_ms":24.49,"rss_mb":22.77,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.60,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.07,"t_first_redraw_ms":13.05,"t_fonts_ms":2.65,"fonts_ms":0.87,"t_document_ms":2.36,"open_ms":0.56,"t_loaded_ms":12.88,"t_first_draw_ms":14.71,"t_first_frame_ms":23.64,"t_editable_ms":23.64,"rss_mb":22.79,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.68,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":13.20,"t_first_redraw_ms":13.18,"t_fonts_ms":2.73,"fonts_ms":0.85,"t_document_ms":2.45,"open_ms":0.56,"t_loaded_ms":13.01,"t_first_draw_ms":14.94,"t_first_frame_ms":24.10,"t_editable_ms":24.10,"rss_mb":22.53,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.70,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.35,"t_first_redraw_ms":13.33,"t_fonts_ms":2.73,"fonts_ms":0.85,"t_document_ms":2.45,"open_ms":0.54,"t_loaded_ms":13.16,"t_first_draw_ms":15.08,"t_first_frame_ms":24.16,"t_editable_ms":24.16,"rss_mb":22.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.49,"t_first_redraw_ms":13.47,"t_fonts_ms":2.72,"fonts_ms":0.86,"t_document_ms":2.41,"open_ms":0.54,"t_loaded_ms":13.27,"t_first_draw_ms":15.17,"t_first_frame_ms":24.40,"t_editable_ms":24.40,"rss_mb":22.58,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.68,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":13.53,"t_first_redraw_ms":13.51,"t_fonts_ms":2.74,"fonts_ms":0.85,"t_document_ms":2.45,"open_ms":0.55,"t_loaded_ms":13.33,"t_first_draw_ms":15.22,"t_first_frame_ms":24.36,"t_editable_ms":24.36,"rss_mb":22.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.60,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.09,"t_first_redraw_ms":13.07,"t_fonts_ms":2.68,"fonts_ms":0.88,"t_document_ms":2.37,"open_ms":0.56,"t_loaded_ms":12.89,"t_first_draw_ms":14.74,"t_first_frame_ms":23.67,"t_editable_ms":23.67,"rss_mb":22.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.16,"t_first_redraw_ms":13.14,"t_fonts_ms":2.73,"fonts_ms":0.87,"t_document_ms":2.42,"open_ms":0.55,"t_loaded_ms":12.97,"t_first_draw_ms":14.81,"t_first_frame_ms":23.72,"t_editable_ms":23.72,"rss_mb":22.80,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.63,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":13.50,"t_first_redraw_ms":13.48,"t_fonts_ms":2.70,"fonts_ms":0.89,"t_document_ms":2.38,"open_ms":0.53,"t_loaded_ms":13.31,"t_first_draw_ms":15.19,"t_first_frame_ms":24.36,"t_editable_ms":24.36,"rss_mb":22.63,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.57,"t_first_redraw_ms":13.55,"t_fonts_ms":2.72,"fonts_ms":0.88,"t_document_ms":2.44,"open_ms":0.57,"t_loaded_ms":13.37,"t_first_draw_ms":15.28,"t_first_frame_ms":24.53,"t_editable_ms":24.53,"rss_mb":22.60,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.55,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.25,"t_first_redraw_ms":13.24,"t_fonts_ms":2.60,"fonts_ms":0.88,"t_document_ms":2.32,"open_ms":0.57,"t_loaded_ms":13.07,"t_first_draw_ms":14.90,"t_first_frame_ms":23.87,"t_editable_ms":23.87,"rss_mb":22.70,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.64,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":13.21,"t_first_redraw_ms":13.19,"t_fonts_ms":2.76,"fonts_ms":0.92,"t_document_ms":2.42,"open_ms":0.55,"t_loaded_ms":13.03,"t_first_draw_ms":14.89,"t_first_frame_ms":23.93,"t_editable_ms":23.93,"rss_mb":22.79,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.64,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.18,"t_first_redraw_ms":13.16,"t_fonts_ms":2.69,"fonts_ms":0.86,"t_document_ms":2.39,"open_ms":0.55,"t_loaded_ms":12.98,"t_first_draw_ms":14.94,"t_first_frame_ms":24.05,"t_editable_ms":24.05,"rss_mb":22.62,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
