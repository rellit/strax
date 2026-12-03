# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m10-merge-ribbon`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Programm | 21925424 Bytes, Commit 7781c54 (M10/M12 mit main zusammengeführt) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.7 | 1.9 | 1.6 | 17.5 | 17.5 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.4 | 2.7 | 2.3 | 18.2 | 18.2 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.7 | 3.0 | 2.6 | 19.2 | 19.2 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 13.7 | 14.0 | 13.4 | 31.1 | 31.1 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 13.7 | 14.0 | 13.5 | 31.2 | 31.2 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.2 | 13.5 | 12.9 | 30.6 | 30.6 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 15.1 | 15.4 | 14.8 | 32.5 | 32.5 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 27.8 | 28.2 | 27.4 | 45.4 | 45.4 |
| `t_editable_ms` | editierbar | 27.8 | 28.2 | 27.4 | 45.4 | 45.4 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.8 | 1.5 | 1.5 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.6 | 0.6 | 0.5 | 0.6 | 0.5 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.2 | 23.4 | 22.9 | 23.5 | 23.2 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 27.8 ms – erreicht; p95 28.2 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":17.54,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":31.16,"t_first_redraw_ms":31.13,"t_fonts_ms":19.23,"fonts_ms":1.50,"t_document_ms":18.25,"open_ms":0.50,"t_loaded_ms":30.63,"t_first_draw_ms":32.53,"t_first_frame_ms":45.35,"t_editable_ms":45.35,"rss_mb":23.18,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.75,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.64,"t_first_redraw_ms":13.60,"t_fonts_ms":2.81,"fonts_ms":0.87,"t_document_ms":2.50,"open_ms":0.55,"t_loaded_ms":13.11,"t_first_draw_ms":14.97,"t_first_frame_ms":27.44,"t_editable_ms":27.44,"rss_mb":23.20,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.63,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.47,"t_first_redraw_ms":13.44,"t_fonts_ms":2.67,"fonts_ms":0.84,"t_document_ms":2.38,"open_ms":0.54,"t_loaded_ms":12.95,"t_first_draw_ms":14.83,"t_first_frame_ms":27.41,"t_editable_ms":27.41,"rss_mb":23.24,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.66,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.58,"t_first_redraw_ms":13.55,"t_fonts_ms":2.80,"fonts_ms":0.95,"t_document_ms":2.45,"open_ms":0.55,"t_loaded_ms":13.06,"t_first_draw_ms":14.97,"t_first_frame_ms":27.58,"t_editable_ms":27.58,"rss_mb":23.41,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.68,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.60,"t_first_redraw_ms":13.57,"t_fonts_ms":2.73,"fonts_ms":0.87,"t_document_ms":2.41,"open_ms":0.53,"t_loaded_ms":13.07,"t_first_draw_ms":14.97,"t_first_frame_ms":27.55,"t_editable_ms":27.55,"rss_mb":23.31,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.60,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.83,"t_first_redraw_ms":13.79,"t_fonts_ms":2.66,"fonts_ms":0.87,"t_document_ms":2.34,"open_ms":0.54,"t_loaded_ms":13.28,"t_first_draw_ms":15.20,"t_first_frame_ms":27.85,"t_editable_ms":27.85,"rss_mb":23.18,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.68,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.52,"t_first_redraw_ms":13.49,"t_fonts_ms":2.73,"fonts_ms":0.87,"t_document_ms":2.42,"open_ms":0.54,"t_loaded_ms":13.00,"t_first_draw_ms":14.89,"t_first_frame_ms":27.50,"t_editable_ms":27.50,"rss_mb":23.32,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.61,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.79,"t_first_redraw_ms":13.76,"t_fonts_ms":2.65,"fonts_ms":0.85,"t_document_ms":2.36,"open_ms":0.55,"t_loaded_ms":13.27,"t_first_draw_ms":15.23,"t_first_frame_ms":27.99,"t_editable_ms":27.99,"rss_mb":23.21,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.66,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.78,"t_first_redraw_ms":13.75,"t_fonts_ms":2.70,"fonts_ms":0.87,"t_document_ms":2.41,"open_ms":0.55,"t_loaded_ms":13.25,"t_first_draw_ms":15.13,"t_first_frame_ms":27.85,"t_editable_ms":27.85,"rss_mb":22.90,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.57,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.66,"t_first_redraw_ms":13.63,"t_fonts_ms":2.62,"fonts_ms":0.84,"t_document_ms":2.34,"open_ms":0.53,"t_loaded_ms":13.15,"t_first_draw_ms":15.06,"t_first_frame_ms":27.76,"t_editable_ms":27.76,"rss_mb":23.19,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.61,"t_first_redraw_ms":13.58,"t_fonts_ms":2.74,"fonts_ms":0.89,"t_document_ms":2.45,"open_ms":0.57,"t_loaded_ms":13.09,"t_first_draw_ms":14.97,"t_first_frame_ms":27.53,"t_editable_ms":27.53,"rss_mb":23.46,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.64,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.59,"t_first_redraw_ms":13.55,"t_fonts_ms":2.70,"fonts_ms":0.87,"t_document_ms":2.41,"open_ms":0.55,"t_loaded_ms":13.05,"t_first_draw_ms":14.94,"t_first_frame_ms":27.46,"t_editable_ms":27.46,"rss_mb":23.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.84,"t_first_redraw_ms":13.80,"t_fonts_ms":2.74,"fonts_ms":0.88,"t_document_ms":2.39,"open_ms":0.53,"t_loaded_ms":13.29,"t_first_draw_ms":15.21,"t_first_frame_ms":27.89,"t_editable_ms":27.89,"rss_mb":23.23,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.66,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.81,"t_first_redraw_ms":13.78,"t_fonts_ms":2.71,"fonts_ms":0.86,"t_document_ms":2.39,"open_ms":0.53,"t_loaded_ms":13.29,"t_first_draw_ms":15.17,"t_first_frame_ms":27.86,"t_editable_ms":27.86,"rss_mb":23.18,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.88,"t_first_redraw_ms":13.85,"t_fonts_ms":2.75,"fonts_ms":0.87,"t_document_ms":2.44,"open_ms":0.56,"t_loaded_ms":13.35,"t_first_draw_ms":15.26,"t_first_frame_ms":27.87,"t_editable_ms":27.87,"rss_mb":23.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.71,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.97,"t_first_redraw_ms":13.93,"t_fonts_ms":2.77,"fonts_ms":0.88,"t_document_ms":2.44,"open_ms":0.53,"t_loaded_ms":13.43,"t_first_draw_ms":15.33,"t_first_frame_ms":28.11,"t_editable_ms":28.11,"rss_mb":23.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.65,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":13.52,"t_first_redraw_ms":13.49,"t_fonts_ms":2.71,"fonts_ms":0.86,"t_document_ms":2.44,"open_ms":0.56,"t_loaded_ms":13.01,"t_first_draw_ms":14.89,"t_first_frame_ms":27.56,"t_editable_ms":27.56,"rss_mb":23.22,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.90,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.97,"t_first_redraw_ms":13.94,"t_fonts_ms":3.00,"fonts_ms":0.90,"t_document_ms":2.67,"open_ms":0.55,"t_loaded_ms":13.43,"t_first_draw_ms":15.36,"t_first_frame_ms":28.20,"t_editable_ms":28.20,"rss_mb":23.30,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.84,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":14.03,"t_first_redraw_ms":13.99,"t_fonts_ms":2.90,"fonts_ms":0.87,"t_document_ms":2.60,"open_ms":0.55,"t_loaded_ms":13.48,"t_first_draw_ms":15.41,"t_first_frame_ms":28.24,"t_editable_ms":28.24,"rss_mb":23.17,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.65,"t_first_redraw_ms":13.62,"t_fonts_ms":2.72,"fonts_ms":0.86,"t_document_ms":2.45,"open_ms":0.55,"t_loaded_ms":13.11,"t_first_draw_ms":15.06,"t_first_frame_ms":27.69,"t_editable_ms":27.69,"rss_mb":23.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
