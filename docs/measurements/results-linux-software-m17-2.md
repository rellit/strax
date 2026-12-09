# Startzeit: linux / software

> **Stand M17 (Terminal je Tab)**: Arbeitsstand des Commits „[app/terminal] Show a terminal below each tab's text“, mit `--binary` gemessen. Vergleich: `results-linux-software-m17-vorher*.md`. Warmstarts in der Reihenfolge A-B-B-A (`m17-vorher`, `m17`, `m17-2`, `m17-vorher-2`), danach kalt `m17-vorher-kalt` und `m17-kalt`.

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m17-2`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-05 |
| System | Ubuntu 24.04.5 LTS, Kernel 6.18.44-fc-v1252 |
| Prozessor | Intel(R) Xeon(R) Processor @ 2.10GHz, 4 Threads |
| Anzeige | ? (?), Fenster über X11 (`DISPLAY=:77`) |
| Renderer | tiny-skia (angefordert: software) |
| wgpu-Backend | – |
| Adapter | – (Quelle: –) |
| Schrift | JetBrains Mono |
| Oberflächenschrift | DejaVu Sans |
| t0-Quelle | harness |
| Datei | `testdata/generated/utf8-100k.txt` (102402 Bytes, 1475 Zeilen) |
| Vergleich | keiner |
| Sitzung | keine (eigener leerer Datenordner) |
| Einstellungen | settings.toml aus der Vorlage, unverändert (eigener Ordner unter `target/`) |
| Läufe | 20 |
| Programm | 23186240 Bytes, Stand M17 (`--binary`) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 2.9 | 3.6 | 2.7 | 4.4 | 2.8 |
| `settings_ms` | Dauer settings.toml lesen | 0.0 | 0.1 | 0.0 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 4.6 | 5.5 | 4.1 | 5.9 | 4.6 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 5.2 | 5.8 | 4.8 | 6.6 | 5.2 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 14.2 | 16.0 | 12.9 | 19.3 | 14.0 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 14.2 | 16.1 | 12.9 | 19.4 | 14.0 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.3 | 15.0 | 12.1 | 18.3 | 13.2 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 16.4 | 18.1 | 14.8 | 22.3 | 15.9 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 32.9 | 39.7 | 29.9 | 44.6 | 31.1 |
| `t_editable_ms` | editierbar | 32.9 | 39.7 | 29.9 | 44.6 | 31.1 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.9 | 2.3 | 1.2 | 2.4 | 2.0 |
| `open_ms` | Dauer Datei laden und dekodieren | 1.3 | 1.5 | 0.7 | 1.7 | 1.5 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.3 | 24.5 | 23.5 | 24.6 | 24.2 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 32.9 ms – erreicht; p95 39.7 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.78,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":14.04,"t_first_redraw_ms":13.99,"t_fonts_ms":5.16,"fonts_ms":1.99,"t_document_ms":4.64,"open_ms":1.48,"t_loaded_ms":13.24,"t_first_draw_ms":15.94,"t_first_frame_ms":31.15,"t_editable_ms":31.15,"rss_mb":24.20,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.57,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":14.78,"t_first_redraw_ms":14.73,"t_fonts_ms":5.70,"fonts_ms":1.75,"t_document_ms":4.64,"open_ms":0.68,"t_loaded_ms":14.02,"t_first_draw_ms":16.71,"t_first_frame_ms":31.56,"t_editable_ms":31.56,"rss_mb":24.29,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.83,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":13.64,"t_first_redraw_ms":13.59,"t_fonts_ms":4.93,"fonts_ms":1.24,"t_document_ms":4.54,"open_ms":0.88,"t_loaded_ms":12.78,"t_first_draw_ms":15.55,"t_first_frame_ms":33.81,"t_editable_ms":33.81,"rss_mb":24.29,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.73,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":14.25,"t_first_redraw_ms":14.18,"t_fonts_ms":4.93,"fonts_ms":1.87,"t_document_ms":4.41,"open_ms":1.33,"t_loaded_ms":13.08,"t_first_draw_ms":16.41,"t_first_frame_ms":33.04,"t_editable_ms":33.04,"rss_mb":24.54,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.75,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":13.18,"t_first_redraw_ms":13.13,"t_fonts_ms":4.85,"fonts_ms":1.79,"t_document_ms":4.08,"open_ms":1.00,"t_loaded_ms":12.40,"t_first_draw_ms":15.10,"t_first_frame_ms":30.40,"t_editable_ms":30.40,"rss_mb":24.14,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.84,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.29,"t_first_redraw_ms":13.24,"t_fonts_ms":5.01,"fonts_ms":1.77,"t_document_ms":4.68,"open_ms":1.51,"t_loaded_ms":12.51,"t_first_draw_ms":15.13,"t_first_frame_ms":29.85,"t_editable_ms":29.85,"rss_mb":24.47,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.93,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":16.05,"t_first_redraw_ms":15.98,"t_fonts_ms":5.35,"fonts_ms":2.09,"t_document_ms":4.35,"open_ms":1.09,"t_loaded_ms":14.99,"t_first_draw_ms":18.12,"t_first_frame_ms":35.43,"t_editable_ms":35.43,"rss_mb":24.10,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.88,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":14.28,"t_first_redraw_ms":14.22,"t_fonts_ms":4.97,"fonts_ms":1.74,"t_document_ms":4.72,"open_ms":1.49,"t_loaded_ms":13.46,"t_first_draw_ms":16.33,"t_first_frame_ms":32.19,"t_editable_ms":32.19,"rss_mb":24.54,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.86,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":14.22,"t_first_redraw_ms":14.17,"t_fonts_ms":5.30,"fonts_ms":2.13,"t_document_ms":4.45,"open_ms":1.26,"t_loaded_ms":13.41,"t_first_draw_ms":16.13,"t_first_frame_ms":31.01,"t_editable_ms":31.01,"rss_mb":24.41,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.85,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":14.02,"t_first_redraw_ms":13.96,"t_fonts_ms":5.21,"fonts_ms":2.05,"t_document_ms":4.47,"open_ms":1.27,"t_loaded_ms":13.21,"t_first_draw_ms":16.14,"t_first_frame_ms":31.00,"t_editable_ms":31.00,"rss_mb":24.59,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.98,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":13.95,"t_first_redraw_ms":13.90,"t_fonts_ms":5.65,"fonts_ms":2.26,"t_document_ms":4.86,"open_ms":1.47,"t_loaded_ms":13.21,"t_first_draw_ms":16.76,"t_first_frame_ms":31.98,"t_editable_ms":31.98,"rss_mb":24.16,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":4.36,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":15.48,"t_first_redraw_ms":15.37,"t_fonts_ms":6.61,"fonts_ms":1.89,"t_document_ms":5.87,"open_ms":1.18,"t_loaded_ms":14.47,"t_first_draw_ms":18.03,"t_first_frame_ms":38.07,"t_editable_ms":38.07,"rss_mb":24.53,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.26,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":14.81,"t_first_redraw_ms":14.73,"t_fonts_ms":5.75,"fonts_ms":2.05,"t_document_ms":5.01,"open_ms":1.41,"t_loaded_ms":13.66,"t_first_draw_ms":17.63,"t_first_frame_ms":38.85,"t_editable_ms":38.85,"rss_mb":24.40,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.72,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":14.58,"t_first_redraw_ms":14.50,"t_fonts_ms":5.23,"fonts_ms":2.19,"t_document_ms":4.27,"open_ms":1.23,"t_loaded_ms":13.39,"t_first_draw_ms":17.60,"t_first_frame_ms":39.73,"t_editable_ms":39.73,"rss_mb":24.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.56,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":13.02,"t_first_redraw_ms":12.97,"t_fonts_ms":5.58,"fonts_ms":1.17,"t_document_ms":5.51,"open_ms":1.05,"t_loaded_ms":12.23,"t_first_draw_ms":14.99,"t_first_frame_ms":34.59,"t_editable_ms":34.59,"rss_mb":24.30,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.76,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":14.68,"t_first_redraw_ms":14.63,"t_fonts_ms":4.92,"fonts_ms":1.84,"t_document_ms":4.40,"open_ms":1.32,"t_loaded_ms":13.78,"t_first_draw_ms":16.66,"t_first_frame_ms":31.34,"t_editable_ms":31.34,"rss_mb":24.48,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.69,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":12.92,"t_first_redraw_ms":12.87,"t_fonts_ms":4.84,"fonts_ms":1.85,"t_document_ms":4.67,"open_ms":1.66,"t_loaded_ms":12.09,"t_first_draw_ms":14.83,"t_first_frame_ms":32.86,"t_editable_ms":32.86,"rss_mb":23.52,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.17,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":14.65,"t_first_redraw_ms":14.59,"t_fonts_ms":5.84,"fonts_ms":2.35,"t_document_ms":5.05,"open_ms":1.51,"t_loaded_ms":13.79,"t_first_draw_ms":16.76,"t_first_frame_ms":33.00,"t_editable_ms":33.00,"rss_mb":24.23,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.08,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":19.42,"t_first_redraw_ms":19.33,"t_fonts_ms":5.22,"fonts_ms":1.31,"t_document_ms":4.81,"open_ms":0.93,"t_loaded_ms":18.27,"t_first_draw_ms":22.29,"t_first_frame_ms":44.60,"t_editable_ms":44.60,"rss_mb":24.27,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.82,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":13.39,"t_first_redraw_ms":13.32,"t_fonts_ms":4.80,"fonts_ms":1.68,"t_document_ms":4.32,"open_ms":1.16,"t_loaded_ms":12.29,"t_first_draw_ms":15.82,"t_first_frame_ms":34.20,"t_editable_ms":34.20,"rss_mb":24.33,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
```

</details>
