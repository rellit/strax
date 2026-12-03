# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m10-merge-vorher`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Programm | 14332488 Bytes, Commit 3517ff7 (vor der neuen Oberfläche und vor M11) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.5 | 1.7 | 1.5 | 14.9 | 14.9 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.3 | 2.5 | 2.2 | 16.2 | 16.2 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.6 | 2.7 | 2.5 | 15.9 | 15.9 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 13.0 | 13.5 | 12.8 | 26.9 | 26.9 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 23.7 | 24.1 | 23.3 | 37.5 | 37.5 |
| `t_loaded_ms` | Dokument in der Oberfläche | 12.9 | 13.3 | 12.7 | 26.7 | 26.7 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 14.7 | 15.1 | 14.4 | 28.6 | 28.6 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 23.8 | 24.2 | 23.4 | 37.5 | 37.5 |
| `t_editable_ms` | editierbar | 23.8 | 24.2 | 23.4 | 37.5 | 37.5 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 1.0 | 0.8 | 1.0 | 0.8 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.6 | 0.6 | 0.5 | 1.1 | 1.1 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 21.2 | 21.5 | 20.9 | 21.5 | 21.3 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 23.8 ms – erreicht; p95 24.2 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":14.89,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":37.49,"t_first_redraw_ms":26.92,"t_fonts_ms":15.89,"fonts_ms":0.81,"t_document_ms":16.17,"open_ms":1.08,"t_loaded_ms":26.74,"t_first_draw_ms":28.56,"t_first_frame_ms":37.52,"t_editable_ms":37.52,"rss_mb":21.33,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.53,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":23.81,"t_first_redraw_ms":13.20,"t_fonts_ms":2.55,"fonts_ms":0.86,"t_document_ms":2.29,"open_ms":0.57,"t_loaded_ms":13.03,"t_first_draw_ms":14.80,"t_first_frame_ms":23.84,"t_editable_ms":23.84,"rss_mb":21.29,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.56,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":23.77,"t_first_redraw_ms":13.09,"t_fonts_ms":2.59,"fonts_ms":0.85,"t_document_ms":2.32,"open_ms":0.56,"t_loaded_ms":12.94,"t_first_draw_ms":14.70,"t_first_frame_ms":23.80,"t_editable_ms":23.80,"rss_mb":21.52,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.51,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":23.53,"t_first_redraw_ms":12.94,"t_fonts_ms":2.55,"fonts_ms":0.86,"t_document_ms":2.26,"open_ms":0.55,"t_loaded_ms":12.78,"t_first_draw_ms":14.53,"t_first_frame_ms":23.56,"t_editable_ms":23.56,"rss_mb":21.22,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.58,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":23.76,"t_first_redraw_ms":13.11,"t_fonts_ms":2.64,"fonts_ms":0.87,"t_document_ms":2.34,"open_ms":0.57,"t_loaded_ms":12.94,"t_first_draw_ms":14.72,"t_first_frame_ms":23.79,"t_editable_ms":23.79,"rss_mb":21.20,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.57,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":23.96,"t_first_redraw_ms":13.32,"t_fonts_ms":2.62,"fonts_ms":0.87,"t_document_ms":2.32,"open_ms":0.56,"t_loaded_ms":13.15,"t_first_draw_ms":14.94,"t_first_frame_ms":23.99,"t_editable_ms":23.99,"rss_mb":20.95,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.51,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":23.49,"t_first_redraw_ms":12.83,"t_fonts_ms":2.54,"fonts_ms":0.85,"t_document_ms":2.24,"open_ms":0.53,"t_loaded_ms":12.65,"t_first_draw_ms":14.42,"t_first_frame_ms":23.51,"t_editable_ms":23.51,"rss_mb":21.11,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.51,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":23.57,"t_first_redraw_ms":12.85,"t_fonts_ms":2.50,"fonts_ms":0.82,"t_document_ms":2.24,"open_ms":0.54,"t_loaded_ms":12.70,"t_first_draw_ms":14.50,"t_first_frame_ms":23.60,"t_editable_ms":23.60,"rss_mb":20.95,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.52,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":23.72,"t_first_redraw_ms":12.94,"t_fonts_ms":2.51,"fonts_ms":0.81,"t_document_ms":2.25,"open_ms":0.55,"t_loaded_ms":12.79,"t_first_draw_ms":14.55,"t_first_frame_ms":23.75,"t_editable_ms":23.75,"rss_mb":21.52,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.56,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":23.62,"t_first_redraw_ms":12.92,"t_fonts_ms":2.60,"fonts_ms":0.85,"t_document_ms":2.30,"open_ms":0.53,"t_loaded_ms":12.76,"t_first_draw_ms":14.55,"t_first_frame_ms":23.64,"t_editable_ms":23.64,"rss_mb":21.02,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.52,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":23.77,"t_first_redraw_ms":12.93,"t_fonts_ms":2.66,"fonts_ms":0.96,"t_document_ms":2.28,"open_ms":0.56,"t_loaded_ms":12.78,"t_first_draw_ms":14.64,"t_first_frame_ms":23.80,"t_editable_ms":23.80,"rss_mb":21.20,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.62,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":23.91,"t_first_redraw_ms":13.34,"t_fonts_ms":2.67,"fonts_ms":0.86,"t_document_ms":2.38,"open_ms":0.56,"t_loaded_ms":13.18,"t_first_draw_ms":14.94,"t_first_frame_ms":23.94,"t_editable_ms":23.94,"rss_mb":21.36,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.47,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":23.47,"t_first_redraw_ms":12.82,"t_fonts_ms":2.48,"fonts_ms":0.84,"t_document_ms":2.22,"open_ms":0.55,"t_loaded_ms":12.67,"t_first_draw_ms":14.43,"t_first_frame_ms":23.50,"t_editable_ms":23.50,"rss_mb":21.46,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.60,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":23.53,"t_first_redraw_ms":12.93,"t_fonts_ms":2.64,"fonts_ms":0.85,"t_document_ms":2.36,"open_ms":0.56,"t_loaded_ms":12.77,"t_first_draw_ms":14.59,"t_first_frame_ms":23.56,"t_editable_ms":23.56,"rss_mb":21.11,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.51,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":24.13,"t_first_redraw_ms":13.29,"t_fonts_ms":2.55,"fonts_ms":0.87,"t_document_ms":2.25,"open_ms":0.56,"t_loaded_ms":13.07,"t_first_draw_ms":15.01,"t_first_frame_ms":24.16,"t_editable_ms":24.16,"rss_mb":21.12,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.55,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":23.53,"t_first_redraw_ms":12.90,"t_fonts_ms":2.61,"fonts_ms":0.88,"t_document_ms":2.30,"open_ms":0.54,"t_loaded_ms":12.75,"t_first_draw_ms":14.50,"t_first_frame_ms":23.56,"t_editable_ms":23.56,"rss_mb":21.34,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.70,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":24.07,"t_first_redraw_ms":13.48,"t_fonts_ms":2.73,"fonts_ms":0.84,"t_document_ms":2.48,"open_ms":0.56,"t_loaded_ms":13.31,"t_first_draw_ms":15.08,"t_first_frame_ms":24.10,"t_editable_ms":24.10,"rss_mb":21.34,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.56,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":24.12,"t_first_redraw_ms":13.34,"t_fonts_ms":2.63,"fonts_ms":0.88,"t_document_ms":2.32,"open_ms":0.56,"t_loaded_ms":13.16,"t_first_draw_ms":14.96,"t_first_frame_ms":24.15,"t_editable_ms":24.15,"rss_mb":21.15,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.54,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":23.49,"t_first_redraw_ms":13.09,"t_fonts_ms":2.69,"fonts_ms":0.96,"t_document_ms":2.31,"open_ms":0.55,"t_loaded_ms":12.93,"t_first_draw_ms":14.70,"t_first_frame_ms":23.52,"t_editable_ms":23.52,"rss_mb":21.18,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.51,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":23.34,"t_first_redraw_ms":12.83,"t_fonts_ms":2.53,"fonts_ms":0.84,"t_document_ms":2.25,"open_ms":0.54,"t_loaded_ms":12.67,"t_first_draw_ms":14.45,"t_first_frame_ms":23.37,"t_editable_ms":23.37,"rss_mb":21.34,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
