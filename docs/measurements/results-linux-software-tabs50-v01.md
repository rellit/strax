# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label v01 --session-tabs 50`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| `t_main_ms` | Prozessstart → `main` | 1.8 | 1.9 | 1.6 | 1.9 | 1.8 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.1 | 0.1 | 0.1 | 0.2 | 0.1 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.7 | 2.7 | 2.5 | 2.8 | 2.7 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 3.0 | 3.1 | 2.8 | 3.1 | 3.0 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 14.4 | 14.6 | 14.1 | 14.7 | 14.7 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 14.4 | 14.6 | 14.2 | 14.8 | 14.8 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.3 | 13.5 | 13.1 | 13.6 | 13.6 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 15.9 | 16.1 | 15.6 | 16.2 | 16.2 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 29.4 | 29.6 | 29.1 | 30.1 | 29.6 |
| `t_editable_ms` | editierbar | 29.4 | 29.6 | 29.1 | 30.1 | 29.6 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.8 | 0.9 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.5 | 0.6 | 0.5 | 0.6 | 0.6 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.2 | 24.3 | 24.0 | 24.4 | 24.2 |
| `tabs` | Tabs im Fenster | 50.0 | 50.0 | 50.0 | 50.0 | 50.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 29.4 ms – erreicht; p95 29.6 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.80,"settings_ms":0.06,"session_ms":0.13,"t_window_ms":14.75,"t_first_redraw_ms":14.70,"t_fonts_ms":3.01,"fonts_ms":0.88,"t_document_ms":2.70,"open_ms":0.55,"t_loaded_ms":13.64,"t_first_draw_ms":16.19,"t_first_frame_ms":29.63,"t_editable_ms":29.63,"rss_mb":24.20,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.76,"settings_ms":0.06,"session_ms":0.13,"t_window_ms":14.40,"t_first_redraw_ms":14.35,"t_fonts_ms":2.99,"fonts_ms":0.88,"t_document_ms":2.65,"open_ms":0.54,"t_loaded_ms":13.31,"t_first_draw_ms":15.82,"t_first_frame_ms":29.20,"t_editable_ms":29.20,"rss_mb":24.20,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.81,"settings_ms":0.06,"session_ms":0.13,"t_window_ms":14.55,"t_first_redraw_ms":14.50,"t_fonts_ms":3.01,"fonts_ms":0.88,"t_document_ms":2.70,"open_ms":0.55,"t_loaded_ms":13.45,"t_first_draw_ms":15.99,"t_first_frame_ms":29.60,"t_editable_ms":29.60,"rss_mb":24.10,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.73,"settings_ms":0.05,"session_ms":0.12,"t_window_ms":14.40,"t_first_redraw_ms":14.35,"t_fonts_ms":2.91,"fonts_ms":0.87,"t_document_ms":2.62,"open_ms":0.55,"t_loaded_ms":13.30,"t_first_draw_ms":15.87,"t_first_frame_ms":29.60,"t_editable_ms":29.60,"rss_mb":24.18,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.83,"settings_ms":0.05,"session_ms":0.13,"t_window_ms":14.51,"t_first_redraw_ms":14.46,"t_fonts_ms":3.03,"fonts_ms":0.86,"t_document_ms":2.71,"open_ms":0.54,"t_loaded_ms":13.42,"t_first_draw_ms":15.94,"t_first_frame_ms":29.63,"t_editable_ms":29.63,"rss_mb":24.03,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.81,"settings_ms":0.06,"session_ms":0.16,"t_window_ms":14.57,"t_first_redraw_ms":14.52,"t_fonts_ms":3.03,"fonts_ms":0.87,"t_document_ms":2.72,"open_ms":0.54,"t_loaded_ms":13.47,"t_first_draw_ms":16.00,"t_first_frame_ms":29.49,"t_editable_ms":29.49,"rss_mb":24.32,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.64,"settings_ms":0.05,"session_ms":0.12,"t_window_ms":14.56,"t_first_redraw_ms":14.51,"t_fonts_ms":2.83,"fonts_ms":0.88,"t_document_ms":2.55,"open_ms":0.57,"t_loaded_ms":13.49,"t_first_draw_ms":15.97,"t_first_frame_ms":29.43,"t_editable_ms":29.43,"rss_mb":24.25,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.65,"settings_ms":0.05,"session_ms":0.14,"t_window_ms":14.18,"t_first_redraw_ms":14.13,"t_fonts_ms":2.83,"fonts_ms":0.87,"t_document_ms":2.51,"open_ms":0.53,"t_loaded_ms":13.07,"t_first_draw_ms":15.63,"t_first_frame_ms":29.25,"t_editable_ms":29.25,"rss_mb":24.21,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.79,"settings_ms":0.06,"session_ms":0.15,"t_window_ms":14.46,"t_first_redraw_ms":14.41,"t_fonts_ms":3.03,"fonts_ms":0.89,"t_document_ms":2.69,"open_ms":0.54,"t_loaded_ms":13.38,"t_first_draw_ms":15.89,"t_first_frame_ms":29.57,"t_editable_ms":29.57,"rss_mb":24.18,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.78,"settings_ms":0.06,"session_ms":0.12,"t_window_ms":14.47,"t_first_redraw_ms":14.42,"t_fonts_ms":2.96,"fonts_ms":0.87,"t_document_ms":2.65,"open_ms":0.53,"t_loaded_ms":13.39,"t_first_draw_ms":15.89,"t_first_frame_ms":29.22,"t_editable_ms":29.22,"rss_mb":24.13,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.74,"settings_ms":0.06,"session_ms":0.13,"t_window_ms":14.27,"t_first_redraw_ms":14.23,"t_fonts_ms":2.93,"fonts_ms":0.87,"t_document_ms":2.61,"open_ms":0.54,"t_loaded_ms":13.21,"t_first_draw_ms":15.68,"t_first_frame_ms":29.07,"t_editable_ms":29.07,"rss_mb":24.30,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.85,"settings_ms":0.05,"session_ms":0.13,"t_window_ms":14.37,"t_first_redraw_ms":14.32,"t_fonts_ms":3.03,"fonts_ms":0.86,"t_document_ms":2.74,"open_ms":0.56,"t_loaded_ms":13.30,"t_first_draw_ms":15.77,"t_first_frame_ms":29.13,"t_editable_ms":29.13,"rss_mb":24.25,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.70,"settings_ms":0.05,"session_ms":0.14,"t_window_ms":14.38,"t_first_redraw_ms":14.33,"t_fonts_ms":2.91,"fonts_ms":0.88,"t_document_ms":2.58,"open_ms":0.53,"t_loaded_ms":13.29,"t_first_draw_ms":15.82,"t_first_frame_ms":29.35,"t_editable_ms":29.35,"rss_mb":24.25,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.68,"settings_ms":0.05,"session_ms":0.13,"t_window_ms":14.31,"t_first_redraw_ms":14.26,"t_fonts_ms":2.87,"fonts_ms":0.88,"t_document_ms":2.56,"open_ms":0.57,"t_loaded_ms":13.23,"t_first_draw_ms":15.71,"t_first_frame_ms":29.13,"t_editable_ms":29.13,"rss_mb":24.05,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.91,"settings_ms":0.06,"session_ms":0.12,"t_window_ms":14.61,"t_first_redraw_ms":14.56,"t_fonts_ms":3.11,"fonts_ms":0.88,"t_document_ms":2.79,"open_ms":0.55,"t_loaded_ms":13.53,"t_first_draw_ms":16.05,"t_first_frame_ms":29.37,"t_editable_ms":29.37,"rss_mb":24.39,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.81,"settings_ms":0.06,"session_ms":0.13,"t_window_ms":14.40,"t_first_redraw_ms":14.35,"t_fonts_ms":3.01,"fonts_ms":0.86,"t_document_ms":2.70,"open_ms":0.54,"t_loaded_ms":13.32,"t_first_draw_ms":15.81,"t_first_frame_ms":29.23,"t_editable_ms":29.23,"rss_mb":24.27,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.74,"settings_ms":0.05,"session_ms":0.12,"t_window_ms":14.31,"t_first_redraw_ms":14.26,"t_fonts_ms":2.91,"fonts_ms":0.85,"t_document_ms":2.62,"open_ms":0.55,"t_loaded_ms":13.19,"t_first_draw_ms":15.76,"t_first_frame_ms":29.54,"t_editable_ms":29.54,"rss_mb":24.05,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.85,"settings_ms":0.06,"session_ms":0.13,"t_window_ms":14.60,"t_first_redraw_ms":14.55,"t_fonts_ms":3.08,"fonts_ms":0.88,"t_document_ms":2.74,"open_ms":0.53,"t_loaded_ms":13.46,"t_first_draw_ms":16.07,"t_first_frame_ms":30.11,"t_editable_ms":30.11,"rss_mb":24.24,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.77,"settings_ms":0.05,"session_ms":0.13,"t_window_ms":14.33,"t_first_redraw_ms":14.29,"t_fonts_ms":2.97,"fonts_ms":0.89,"t_document_ms":2.65,"open_ms":0.54,"t_loaded_ms":13.28,"t_first_draw_ms":15.75,"t_first_frame_ms":29.14,"t_editable_ms":29.14,"rss_mb":24.30,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.83,"settings_ms":0.06,"session_ms":0.13,"t_window_ms":14.44,"t_first_redraw_ms":14.39,"t_fonts_ms":3.01,"fonts_ms":0.87,"t_document_ms":2.70,"open_ms":0.54,"t_loaded_ms":13.34,"t_first_draw_ms":15.85,"t_first_frame_ms":29.28,"t_editable_ms":29.28,"rss_mb":24.30,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
