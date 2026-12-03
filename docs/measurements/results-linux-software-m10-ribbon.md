# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m10-ribbon`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Programm | 14671960 Bytes, Commit 4d47460 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 2.3 | 2.4 | 2.2 | 2.4 | 2.2 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 3.1 | 3.2 | 2.9 | 3.2 | 3.0 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 3.4 | 3.5 | 3.2 | 3.5 | 3.3 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 14.8 | 15.2 | 14.7 | 15.6 | 14.7 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 28.9 | 29.4 | 28.7 | 30.7 | 28.7 |
| `t_loaded_ms` | Dokument in der Oberfläche | 14.3 | 14.7 | 14.2 | 15.0 | 14.2 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 16.1 | 16.5 | 16.0 | 17.2 | 16.0 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 28.9 | 29.5 | 28.7 | 30.9 | 28.7 |
| `t_editable_ms` | editierbar | 28.9 | 29.5 | 28.7 | 30.9 | 28.7 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.9 | 0.9 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.5 | 0.6 | 0.5 | 0.6 | 0.5 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 21.9 | 22.0 | 21.7 | 22.1 | 21.9 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 28.9 ms – erreicht; p95 29.5 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.22,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":28.67,"t_first_redraw_ms":14.72,"t_fonts_ms":3.31,"fonts_ms":0.90,"t_document_ms":2.98,"open_ms":0.54,"t_loaded_ms":14.20,"t_first_draw_ms":16.01,"t_first_frame_ms":28.74,"t_editable_ms":28.74,"rss_mb":21.92,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.34,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":28.78,"t_first_redraw_ms":14.90,"t_fonts_ms":3.43,"fonts_ms":0.88,"t_document_ms":3.13,"open_ms":0.54,"t_loaded_ms":14.40,"t_first_draw_ms":16.18,"t_first_frame_ms":28.84,"t_editable_ms":28.84,"rss_mb":22.09,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.26,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":28.76,"t_first_redraw_ms":14.79,"t_fonts_ms":3.37,"fonts_ms":0.90,"t_document_ms":3.04,"open_ms":0.58,"t_loaded_ms":14.29,"t_first_draw_ms":16.13,"t_first_frame_ms":28.83,"t_editable_ms":28.83,"rss_mb":21.80,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.27,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":28.74,"t_first_redraw_ms":14.76,"t_fonts_ms":3.37,"fonts_ms":0.88,"t_document_ms":3.05,"open_ms":0.54,"t_loaded_ms":14.24,"t_first_draw_ms":16.05,"t_first_frame_ms":28.81,"t_editable_ms":28.81,"rss_mb":21.96,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.33,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":28.82,"t_first_redraw_ms":14.80,"t_fonts_ms":3.42,"fonts_ms":0.89,"t_document_ms":3.07,"open_ms":0.52,"t_loaded_ms":14.27,"t_first_draw_ms":16.08,"t_first_frame_ms":28.89,"t_editable_ms":28.89,"rss_mb":22.00,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.31,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":28.92,"t_first_redraw_ms":14.74,"t_fonts_ms":3.42,"fonts_ms":0.90,"t_document_ms":3.07,"open_ms":0.53,"t_loaded_ms":14.25,"t_first_draw_ms":16.17,"t_first_frame_ms":28.99,"t_editable_ms":28.99,"rss_mb":21.88,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.26,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":28.87,"t_first_redraw_ms":14.81,"t_fonts_ms":3.35,"fonts_ms":0.89,"t_document_ms":3.01,"open_ms":0.53,"t_loaded_ms":14.30,"t_first_draw_ms":16.10,"t_first_frame_ms":28.94,"t_editable_ms":28.94,"rss_mb":21.72,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.24,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":28.93,"t_first_redraw_ms":14.88,"t_fonts_ms":3.35,"fonts_ms":0.90,"t_document_ms":2.97,"open_ms":0.52,"t_loaded_ms":14.37,"t_first_draw_ms":16.18,"t_first_frame_ms":29.00,"t_editable_ms":29.00,"rss_mb":21.79,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.36,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":29.25,"t_first_redraw_ms":15.23,"t_fonts_ms":3.45,"fonts_ms":0.90,"t_document_ms":3.10,"open_ms":0.54,"t_loaded_ms":14.72,"t_first_draw_ms":16.51,"t_first_frame_ms":29.32,"t_editable_ms":29.32,"rss_mb":21.92,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.27,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":28.77,"t_first_redraw_ms":14.72,"t_fonts_ms":3.36,"fonts_ms":0.89,"t_document_ms":3.02,"open_ms":0.53,"t_loaded_ms":14.23,"t_first_draw_ms":16.05,"t_first_frame_ms":28.83,"t_editable_ms":28.83,"rss_mb":21.97,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.33,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":28.93,"t_first_redraw_ms":14.91,"t_fonts_ms":3.43,"fonts_ms":0.89,"t_document_ms":3.10,"open_ms":0.55,"t_loaded_ms":14.40,"t_first_draw_ms":16.21,"t_first_frame_ms":29.00,"t_editable_ms":29.00,"rss_mb":21.88,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.39,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":29.45,"t_first_redraw_ms":15.12,"t_fonts_ms":3.48,"fonts_ms":0.89,"t_document_ms":3.15,"open_ms":0.53,"t_loaded_ms":14.61,"t_first_draw_ms":16.44,"t_first_frame_ms":29.52,"t_editable_ms":29.52,"rss_mb":21.92,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.18,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":29.28,"t_first_redraw_ms":15.08,"t_fonts_ms":3.25,"fonts_ms":0.87,"t_document_ms":2.92,"open_ms":0.53,"t_loaded_ms":14.54,"t_first_draw_ms":16.40,"t_first_frame_ms":29.37,"t_editable_ms":29.37,"rss_mb":21.86,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.29,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":28.82,"t_first_redraw_ms":14.69,"t_fonts_ms":3.37,"fonts_ms":0.87,"t_document_ms":3.03,"open_ms":0.52,"t_loaded_ms":14.19,"t_first_draw_ms":16.00,"t_first_frame_ms":28.89,"t_editable_ms":28.89,"rss_mb":21.78,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.27,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":28.81,"t_first_redraw_ms":14.74,"t_fonts_ms":3.34,"fonts_ms":0.86,"t_document_ms":3.02,"open_ms":0.53,"t_loaded_ms":14.25,"t_first_draw_ms":16.03,"t_first_frame_ms":28.88,"t_editable_ms":28.88,"rss_mb":22.02,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.40,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":30.73,"t_first_redraw_ms":15.64,"t_fonts_ms":3.52,"fonts_ms":0.90,"t_document_ms":3.18,"open_ms":0.54,"t_loaded_ms":14.97,"t_first_draw_ms":17.25,"t_first_frame_ms":30.85,"t_editable_ms":30.85,"rss_mb":21.89,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.43,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":29.10,"t_first_redraw_ms":15.03,"t_fonts_ms":3.52,"fonts_ms":0.90,"t_document_ms":3.20,"open_ms":0.56,"t_loaded_ms":14.52,"t_first_draw_ms":16.33,"t_first_frame_ms":29.17,"t_editable_ms":29.17,"rss_mb":22.02,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.33,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":29.01,"t_first_redraw_ms":14.83,"t_fonts_ms":3.43,"fonts_ms":0.91,"t_document_ms":3.07,"open_ms":0.52,"t_loaded_ms":14.32,"t_first_draw_ms":16.11,"t_first_frame_ms":29.08,"t_editable_ms":29.08,"rss_mb":21.99,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.29,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":28.87,"t_first_redraw_ms":14.71,"t_fonts_ms":3.41,"fonts_ms":0.92,"t_document_ms":3.05,"open_ms":0.54,"t_loaded_ms":14.21,"t_first_draw_ms":16.05,"t_first_frame_ms":28.94,"t_editable_ms":28.94,"rss_mb":21.94,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.34,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":28.84,"t_first_redraw_ms":14.80,"t_fonts_ms":3.43,"fonts_ms":0.88,"t_document_ms":3.10,"open_ms":0.53,"t_loaded_ms":14.30,"t_first_draw_ms":16.12,"t_first_frame_ms":28.91,"t_editable_ms":28.91,"rss_mb":21.94,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
