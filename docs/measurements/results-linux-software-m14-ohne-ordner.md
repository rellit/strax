# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m14-ohne-ordner`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Sitzung | keine (eigener leerer Datenordner) |
| Einstellungen | settings.toml aus der Vorlage, unverändert (eigener Ordner unter `target/`) |
| Läufe | 20 |
| Programm | 22403696 Bytes, Commit 4b1ac9c (mit lokalen Änderungen) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.8 | 1.8 | 1.7 | 1.9 | 1.8 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.5 | 2.6 | 2.5 | 11.2 | 11.2 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.9 | 3.0 | 2.8 | 3.0 | 2.9 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 13.9 | 14.0 | 13.7 | 14.1 | 13.9 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 13.9 | 14.1 | 13.7 | 14.1 | 14.0 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.4 | 13.5 | 13.2 | 13.5 | 13.4 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 15.3 | 15.4 | 15.1 | 15.5 | 15.3 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 27.9 | 28.1 | 27.7 | 28.2 | 27.9 |
| `t_editable_ms` | editierbar | 27.9 | 28.1 | 27.7 | 28.2 | 27.9 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.8 | 0.9 | 0.8 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.6 | 0.6 | 0.5 | 9.1 | 9.1 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.5 | 23.8 | 23.3 | 23.8 | 23.5 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 27.9 ms – erreicht; p95 28.1 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.80,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.96,"t_first_redraw_ms":13.93,"t_fonts_ms":2.86,"fonts_ms":0.85,"t_document_ms":11.15,"open_ms":9.12,"t_loaded_ms":13.43,"t_first_draw_ms":15.33,"t_first_frame_ms":27.90,"t_editable_ms":27.90,"rss_mb":23.47,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.88,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.95,"t_first_redraw_ms":13.91,"t_fonts_ms":2.98,"fonts_ms":0.89,"t_document_ms":2.65,"open_ms":0.55,"t_loaded_ms":13.41,"t_first_draw_ms":15.30,"t_first_frame_ms":27.98,"t_editable_ms":27.98,"rss_mb":23.72,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.68,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.72,"t_first_redraw_ms":13.68,"t_fonts_ms":2.75,"fonts_ms":0.87,"t_document_ms":2.46,"open_ms":0.56,"t_loaded_ms":13.17,"t_first_draw_ms":15.11,"t_first_frame_ms":27.73,"t_editable_ms":27.73,"rss_mb":23.66,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.81,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.91,"t_first_redraw_ms":13.88,"t_fonts_ms":2.91,"fonts_ms":0.89,"t_document_ms":2.59,"open_ms":0.55,"t_loaded_ms":13.37,"t_first_draw_ms":15.29,"t_first_frame_ms":28.08,"t_editable_ms":28.08,"rss_mb":23.31,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.83,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.88,"t_first_redraw_ms":13.85,"t_fonts_ms":2.92,"fonts_ms":0.90,"t_document_ms":2.62,"open_ms":0.57,"t_loaded_ms":13.34,"t_first_draw_ms":15.28,"t_first_frame_ms":27.86,"t_editable_ms":27.86,"rss_mb":23.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.71,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.91,"t_first_redraw_ms":13.87,"t_fonts_ms":2.80,"fonts_ms":0.89,"t_document_ms":2.49,"open_ms":0.55,"t_loaded_ms":13.38,"t_first_draw_ms":15.28,"t_first_frame_ms":27.99,"t_editable_ms":27.99,"rss_mb":23.57,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.84,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.93,"t_first_redraw_ms":13.90,"t_fonts_ms":2.95,"fonts_ms":0.90,"t_document_ms":2.64,"open_ms":0.56,"t_loaded_ms":13.40,"t_first_draw_ms":15.32,"t_first_frame_ms":27.87,"t_editable_ms":27.87,"rss_mb":23.54,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.80,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.89,"t_first_redraw_ms":13.85,"t_fonts_ms":2.92,"fonts_ms":0.90,"t_document_ms":2.62,"open_ms":0.59,"t_loaded_ms":13.35,"t_first_draw_ms":15.25,"t_first_frame_ms":28.02,"t_editable_ms":28.02,"rss_mb":23.42,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.75,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.87,"t_first_redraw_ms":13.84,"t_fonts_ms":2.85,"fonts_ms":0.88,"t_document_ms":2.54,"open_ms":0.54,"t_loaded_ms":13.32,"t_first_draw_ms":15.22,"t_first_frame_ms":27.84,"t_editable_ms":27.84,"rss_mb":23.80,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.76,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.72,"t_first_redraw_ms":13.68,"t_fonts_ms":2.87,"fonts_ms":0.91,"t_document_ms":2.53,"open_ms":0.54,"t_loaded_ms":13.17,"t_first_draw_ms":15.12,"t_first_frame_ms":27.77,"t_editable_ms":27.77,"rss_mb":23.54,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.80,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.73,"t_first_redraw_ms":13.69,"t_fonts_ms":2.89,"fonts_ms":0.87,"t_document_ms":2.58,"open_ms":0.56,"t_loaded_ms":13.19,"t_first_draw_ms":15.09,"t_first_frame_ms":27.73,"t_editable_ms":27.73,"rss_mb":23.77,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.75,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":14.09,"t_first_redraw_ms":14.06,"t_fonts_ms":2.83,"fonts_ms":0.89,"t_document_ms":2.51,"open_ms":0.55,"t_loaded_ms":13.53,"t_first_draw_ms":15.46,"t_first_frame_ms":28.20,"t_editable_ms":28.20,"rss_mb":23.59,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.75,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.72,"t_first_redraw_ms":13.68,"t_fonts_ms":2.84,"fonts_ms":0.88,"t_document_ms":2.55,"open_ms":0.57,"t_loaded_ms":13.19,"t_first_draw_ms":15.08,"t_first_frame_ms":27.81,"t_editable_ms":27.81,"rss_mb":23.48,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.77,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.72,"t_first_redraw_ms":13.68,"t_fonts_ms":2.85,"fonts_ms":0.87,"t_document_ms":2.55,"open_ms":0.56,"t_loaded_ms":13.17,"t_first_draw_ms":15.09,"t_first_frame_ms":27.81,"t_editable_ms":27.81,"rss_mb":23.48,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.77,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":14.03,"t_first_redraw_ms":13.99,"t_fonts_ms":2.87,"fonts_ms":0.90,"t_document_ms":2.54,"open_ms":0.55,"t_loaded_ms":13.48,"t_first_draw_ms":15.38,"t_first_frame_ms":28.10,"t_editable_ms":28.10,"rss_mb":23.61,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.73,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.73,"t_first_redraw_ms":13.69,"t_fonts_ms":2.82,"fonts_ms":0.88,"t_document_ms":2.50,"open_ms":0.55,"t_loaded_ms":13.19,"t_first_draw_ms":15.12,"t_first_frame_ms":27.90,"t_editable_ms":27.90,"rss_mb":23.79,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.74,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":14.05,"t_first_redraw_ms":14.02,"t_fonts_ms":2.84,"fonts_ms":0.90,"t_document_ms":2.52,"open_ms":0.56,"t_loaded_ms":13.50,"t_first_draw_ms":15.45,"t_first_frame_ms":28.07,"t_editable_ms":28.07,"rss_mb":23.59,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.73,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.98,"t_first_redraw_ms":13.94,"t_fonts_ms":2.84,"fonts_ms":0.89,"t_document_ms":2.50,"open_ms":0.55,"t_loaded_ms":13.44,"t_first_draw_ms":15.36,"t_first_frame_ms":28.03,"t_editable_ms":28.03,"rss_mb":23.46,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.75,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.69,"t_first_redraw_ms":13.66,"t_fonts_ms":2.86,"fonts_ms":0.88,"t_document_ms":2.54,"open_ms":0.54,"t_loaded_ms":13.16,"t_first_draw_ms":15.05,"t_first_frame_ms":27.66,"t_editable_ms":27.66,"rss_mb":23.49,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.81,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":14.07,"t_first_redraw_ms":14.03,"t_fonts_ms":2.89,"fonts_ms":0.88,"t_document_ms":2.58,"open_ms":0.55,"t_loaded_ms":13.54,"t_first_draw_ms":15.43,"t_first_frame_ms":28.04,"t_editable_ms":28.04,"rss_mb":23.54,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
