# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --file testdata/generated/diff-100k-left.log --label m13`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Datei | `testdata/generated/diff-100k-left.log` (102433 Bytes, 996 Zeilen) |
| Vergleich | keiner |
| Sitzung | keine (eigener leerer Datenordner) |
| Einstellungen | settings.toml aus der Vorlage, unverändert (eigener Ordner unter `target/`) |
| Läufe | 20 |
| Programm | 22178288 Bytes, Commit 7ff242f |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.7 | 1.9 | 1.6 | 1.9 | 1.7 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.4 | 2.6 | 2.3 | 2.6 | 2.4 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.8 | 3.0 | 2.6 | 3.0 | 2.8 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 13.8 | 14.0 | 13.4 | 14.1 | 13.8 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 13.8 | 14.0 | 13.4 | 14.2 | 13.8 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.2 | 13.4 | 12.8 | 13.6 | 13.2 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 14.6 | 14.8 | 14.2 | 14.9 | 14.6 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 27.6 | 27.8 | 27.2 | 27.9 | 27.8 |
| `t_editable_ms` | editierbar | 27.6 | 27.8 | 27.2 | 27.9 | 27.8 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.8 | 0.9 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.5 | 0.5 | 0.5 | 0.5 | 0.5 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.4 | 23.5 | 23.3 | 23.6 | 23.4 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 27.6 ms – erreicht; p95 27.8 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.72,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.78,"t_first_redraw_ms":13.75,"t_fonts_ms":2.83,"fonts_ms":0.89,"t_document_ms":2.43,"open_ms":0.47,"t_loaded_ms":13.21,"t_first_draw_ms":14.59,"t_first_frame_ms":27.80,"t_editable_ms":27.80,"rss_mb":23.36,"file_bytes":102433.00,"lines":996.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.83,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.97,"t_first_redraw_ms":13.94,"t_fonts_ms":2.94,"fonts_ms":0.88,"t_document_ms":2.57,"open_ms":0.49,"t_loaded_ms":13.42,"t_first_draw_ms":14.76,"t_first_frame_ms":27.63,"t_editable_ms":27.63,"rss_mb":23.34,"file_bytes":102433.00,"lines":996.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.68,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.60,"t_first_redraw_ms":13.57,"t_fonts_ms":2.76,"fonts_ms":0.86,"t_document_ms":2.41,"open_ms":0.49,"t_loaded_ms":13.05,"t_first_draw_ms":14.37,"t_first_frame_ms":27.30,"t_editable_ms":27.30,"rss_mb":23.28,"file_bytes":102433.00,"lines":996.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":13.89,"t_first_redraw_ms":13.86,"t_fonts_ms":2.75,"fonts_ms":0.87,"t_document_ms":2.39,"open_ms":0.49,"t_loaded_ms":13.34,"t_first_draw_ms":14.64,"t_first_frame_ms":27.68,"t_editable_ms":27.68,"rss_mb":23.39,"file_bytes":102433.00,"lines":996.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.88,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.91,"t_first_redraw_ms":13.88,"t_fonts_ms":2.98,"fonts_ms":0.87,"t_document_ms":2.59,"open_ms":0.49,"t_loaded_ms":13.37,"t_first_draw_ms":14.68,"t_first_frame_ms":27.64,"t_editable_ms":27.64,"rss_mb":23.43,"file_bytes":102433.00,"lines":996.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.72,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.87,"t_first_redraw_ms":13.84,"t_fonts_ms":2.82,"fonts_ms":0.88,"t_document_ms":2.45,"open_ms":0.49,"t_loaded_ms":13.31,"t_first_draw_ms":14.65,"t_first_frame_ms":27.81,"t_editable_ms":27.81,"rss_mb":23.65,"file_bytes":102433.00,"lines":996.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.71,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.66,"t_first_redraw_ms":13.63,"t_fonts_ms":2.80,"fonts_ms":0.87,"t_document_ms":2.42,"open_ms":0.49,"t_loaded_ms":13.10,"t_first_draw_ms":14.43,"t_first_frame_ms":27.31,"t_editable_ms":27.31,"rss_mb":23.45,"file_bytes":102433.00,"lines":996.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.90,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":14.00,"t_first_redraw_ms":13.97,"t_fonts_ms":3.01,"fonts_ms":0.89,"t_document_ms":2.61,"open_ms":0.48,"t_loaded_ms":13.45,"t_first_draw_ms":14.77,"t_first_frame_ms":27.66,"t_editable_ms":27.66,"rss_mb":23.53,"file_bytes":102433.00,"lines":996.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.68,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.62,"t_first_redraw_ms":13.59,"t_fonts_ms":2.77,"fonts_ms":0.88,"t_document_ms":2.41,"open_ms":0.50,"t_loaded_ms":13.08,"t_first_draw_ms":14.40,"t_first_frame_ms":27.33,"t_editable_ms":27.33,"rss_mb":23.40,"file_bytes":102433.00,"lines":996.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.70,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.90,"t_first_redraw_ms":13.87,"t_fonts_ms":2.80,"fonts_ms":0.89,"t_document_ms":2.39,"open_ms":0.46,"t_loaded_ms":13.36,"t_first_draw_ms":14.67,"t_first_frame_ms":27.65,"t_editable_ms":27.65,"rss_mb":23.36,"file_bytes":102433.00,"lines":996.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.88,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.89,"t_first_redraw_ms":13.86,"t_fonts_ms":3.02,"fonts_ms":0.89,"t_document_ms":2.61,"open_ms":0.49,"t_loaded_ms":13.33,"t_first_draw_ms":14.67,"t_first_frame_ms":27.66,"t_editable_ms":27.66,"rss_mb":23.29,"file_bytes":102433.00,"lines":996.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.65,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.51,"t_first_redraw_ms":13.48,"t_fonts_ms":2.75,"fonts_ms":0.88,"t_document_ms":2.38,"open_ms":0.50,"t_loaded_ms":12.97,"t_first_draw_ms":14.29,"t_first_frame_ms":27.24,"t_editable_ms":27.24,"rss_mb":23.42,"file_bytes":102433.00,"lines":996.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.58,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.40,"t_first_redraw_ms":13.37,"t_fonts_ms":2.66,"fonts_ms":0.88,"t_document_ms":2.28,"open_ms":0.48,"t_loaded_ms":12.85,"t_first_draw_ms":14.17,"t_first_frame_ms":27.33,"t_editable_ms":27.33,"rss_mb":23.48,"file_bytes":102433.00,"lines":996.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.89,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.85,"t_first_redraw_ms":13.81,"t_fonts_ms":3.01,"fonts_ms":0.90,"t_document_ms":2.61,"open_ms":0.48,"t_loaded_ms":13.29,"t_first_draw_ms":14.63,"t_first_frame_ms":27.57,"t_editable_ms":27.57,"rss_mb":23.54,"file_bytes":102433.00,"lines":996.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.63,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.48,"t_first_redraw_ms":13.45,"t_fonts_ms":2.72,"fonts_ms":0.88,"t_document_ms":2.35,"open_ms":0.48,"t_loaded_ms":12.94,"t_first_draw_ms":14.26,"t_first_frame_ms":27.20,"t_editable_ms":27.20,"rss_mb":23.44,"file_bytes":102433.00,"lines":996.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.75,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.74,"t_first_redraw_ms":13.70,"t_fonts_ms":2.86,"fonts_ms":0.89,"t_document_ms":2.49,"open_ms":0.50,"t_loaded_ms":13.19,"t_first_draw_ms":14.55,"t_first_frame_ms":27.56,"t_editable_ms":27.56,"rss_mb":23.50,"file_bytes":102433.00,"lines":996.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.89,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":14.15,"t_first_redraw_ms":14.11,"t_fonts_ms":2.96,"fonts_ms":0.87,"t_document_ms":2.60,"open_ms":0.49,"t_loaded_ms":13.61,"t_first_draw_ms":14.93,"t_first_frame_ms":27.86,"t_editable_ms":27.86,"rss_mb":23.29,"file_bytes":102433.00,"lines":996.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.65,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.61,"t_first_redraw_ms":13.57,"t_fonts_ms":2.70,"fonts_ms":0.85,"t_document_ms":2.33,"open_ms":0.47,"t_loaded_ms":13.05,"t_first_draw_ms":14.37,"t_first_frame_ms":27.42,"t_editable_ms":27.42,"rss_mb":23.39,"file_bytes":102433.00,"lines":996.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.57,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.41,"t_first_redraw_ms":13.38,"t_fonts_ms":2.63,"fonts_ms":0.86,"t_document_ms":2.29,"open_ms":0.49,"t_loaded_ms":12.87,"t_first_draw_ms":14.19,"t_first_frame_ms":27.21,"t_editable_ms":27.21,"rss_mb":23.36,"file_bytes":102433.00,"lines":996.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.84,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.92,"t_first_redraw_ms":13.89,"t_fonts_ms":2.98,"fonts_ms":0.91,"t_document_ms":2.56,"open_ms":0.49,"t_loaded_ms":13.38,"t_first_draw_ms":14.72,"t_first_frame_ms":27.72,"t_editable_ms":27.72,"rss_mb":23.48,"file_bytes":102433.00,"lines":996.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
