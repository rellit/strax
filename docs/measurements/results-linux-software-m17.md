# Startzeit: linux / software

> **Stand M17 (Terminal je Tab)**: Arbeitsstand des Commits „[app/terminal] Show a terminal below each tab's text“, mit `--binary` gemessen. Vergleich: `results-linux-software-m17-vorher*.md`. Warmstarts in der Reihenfolge A-B-B-A (`m17-vorher`, `m17`, `m17-2`, `m17-vorher-2`), danach kalt `m17-vorher-kalt` und `m17-kalt`.

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m17`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| `t_main_ms` | Prozessstart → `main` | 3.0 | 3.7 | 2.8 | 4.4 | 3.5 |
| `settings_ms` | Dauer settings.toml lesen | 0.0 | 0.1 | 0.0 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 4.8 | 5.5 | 4.1 | 6.8 | 5.3 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 5.3 | 6.3 | 5.0 | 7.3 | 5.7 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 14.7 | 17.7 | 13.7 | 17.7 | 15.1 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 14.7 | 17.7 | 13.8 | 17.8 | 15.2 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.7 | 16.6 | 12.9 | 16.8 | 14.1 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 17.3 | 20.3 | 15.6 | 20.7 | 18.0 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 32.8 | 41.2 | 30.7 | 43.1 | 40.5 |
| `t_editable_ms` | editierbar | 32.8 | 41.2 | 30.7 | 43.1 | 40.5 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.9 | 2.3 | 1.7 | 2.5 | 1.8 |
| `open_ms` | Dauer Datei laden und dekodieren | 1.4 | 1.6 | 0.9 | 2.1 | 1.3 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.4 | 24.5 | 23.5 | 24.6 | 24.4 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 32.8 ms – erreicht; p95 41.2 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.49,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":15.19,"t_first_redraw_ms":15.11,"t_fonts_ms":5.72,"fonts_ms":1.84,"t_document_ms":5.26,"open_ms":1.34,"t_loaded_ms":14.12,"t_first_draw_ms":17.99,"t_first_frame_ms":40.45,"t_editable_ms":40.45,"rss_mb":24.35,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.38,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":17.79,"t_first_redraw_ms":17.71,"t_fonts_ms":5.94,"fonts_ms":2.09,"t_document_ms":5.16,"open_ms":1.37,"t_loaded_ms":16.78,"t_first_draw_ms":20.33,"t_first_frame_ms":41.17,"t_editable_ms":41.17,"rss_mb":24.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.87,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":17.74,"t_first_redraw_ms":17.66,"t_fonts_ms":5.40,"fonts_ms":2.21,"t_document_ms":4.73,"open_ms":1.55,"t_loaded_ms":16.59,"t_first_draw_ms":20.68,"t_first_frame_ms":43.11,"t_editable_ms":43.11,"rss_mb":24.37,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.99,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":13.76,"t_first_redraw_ms":13.71,"t_fonts_ms":5.10,"fonts_ms":1.82,"t_document_ms":5.18,"open_ms":0.94,"t_loaded_ms":13.01,"t_first_draw_ms":15.61,"t_first_frame_ms":30.68,"t_editable_ms":30.68,"rss_mb":24.37,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.60,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":16.97,"t_first_redraw_ms":16.89,"t_fonts_ms":6.35,"fonts_ms":2.24,"t_document_ms":5.50,"open_ms":1.41,"t_loaded_ms":16.18,"t_first_draw_ms":18.95,"t_first_frame_ms":34.01,"t_editable_ms":34.01,"rss_mb":24.59,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.96,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":15.57,"t_first_redraw_ms":15.49,"t_fonts_ms":5.29,"fonts_ms":2.01,"t_document_ms":4.81,"open_ms":1.52,"t_loaded_ms":14.45,"t_first_draw_ms":18.74,"t_first_frame_ms":40.26,"t_editable_ms":40.26,"rss_mb":24.23,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.92,"settings_ms":0.03,"session_ms":0.01,"t_window_ms":14.87,"t_first_redraw_ms":14.81,"t_fonts_ms":5.32,"fonts_ms":1.98,"t_document_ms":4.84,"open_ms":1.49,"t_loaded_ms":13.77,"t_first_draw_ms":17.59,"t_first_frame_ms":35.72,"t_editable_ms":35.72,"rss_mb":24.43,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.92,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":13.82,"t_first_redraw_ms":13.77,"t_fonts_ms":4.98,"fonts_ms":1.71,"t_document_ms":4.29,"open_ms":1.03,"t_loaded_ms":12.89,"t_first_draw_ms":15.95,"t_first_frame_ms":31.17,"t_editable_ms":31.17,"rss_mb":24.39,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.28,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":14.11,"t_first_redraw_ms":14.06,"t_fonts_ms":5.65,"fonts_ms":1.97,"t_document_ms":4.62,"open_ms":0.97,"t_loaded_ms":13.35,"t_first_draw_ms":17.09,"t_first_frame_ms":32.73,"t_editable_ms":32.73,"rss_mb":24.31,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.87,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":15.45,"t_first_redraw_ms":15.40,"t_fonts_ms":4.99,"fonts_ms":1.80,"t_document_ms":4.17,"open_ms":0.98,"t_loaded_ms":14.69,"t_first_draw_ms":17.46,"t_first_frame_ms":32.87,"t_editable_ms":32.87,"rss_mb":24.43,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.23,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":15.66,"t_first_redraw_ms":15.60,"t_fonts_ms":5.60,"fonts_ms":1.91,"t_document_ms":5.25,"open_ms":1.52,"t_loaded_ms":14.68,"t_first_draw_ms":18.05,"t_first_frame_ms":39.55,"t_editable_ms":39.55,"rss_mb":24.45,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.67,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":16.90,"t_first_redraw_ms":16.83,"t_fonts_ms":6.34,"fonts_ms":2.27,"t_document_ms":5.25,"open_ms":1.23,"t_loaded_ms":15.83,"t_first_draw_ms":19.68,"t_first_frame_ms":40.87,"t_editable_ms":40.87,"rss_mb":24.48,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.83,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":14.18,"t_first_redraw_ms":14.13,"t_fonts_ms":5.12,"fonts_ms":1.83,"t_document_ms":4.84,"open_ms":1.50,"t_loaded_ms":13.39,"t_first_draw_ms":16.13,"t_first_frame_ms":31.36,"t_editable_ms":31.36,"rss_mb":24.40,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":4.41,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":15.97,"t_first_redraw_ms":15.92,"t_fonts_ms":7.26,"fonts_ms":2.50,"t_document_ms":6.83,"open_ms":2.07,"t_loaded_ms":15.15,"t_first_draw_ms":17.85,"t_first_frame_ms":36.79,"t_editable_ms":36.79,"rss_mb":24.41,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.09,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":14.30,"t_first_redraw_ms":14.22,"t_fonts_ms":5.35,"fonts_ms":1.82,"t_document_ms":4.97,"open_ms":1.41,"t_loaded_ms":13.46,"t_first_draw_ms":16.42,"t_first_frame_ms":32.21,"t_editable_ms":32.21,"rss_mb":23.53,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.81,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":14.01,"t_first_redraw_ms":13.96,"t_fonts_ms":5.45,"fonts_ms":2.23,"t_document_ms":4.40,"open_ms":1.20,"t_loaded_ms":13.28,"t_first_draw_ms":16.18,"t_first_frame_ms":32.01,"t_editable_ms":32.01,"rss_mb":24.39,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.87,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":14.14,"t_first_redraw_ms":14.07,"t_fonts_ms":5.00,"fonts_ms":1.73,"t_document_ms":4.09,"open_ms":0.86,"t_loaded_ms":13.28,"t_first_draw_ms":16.24,"t_first_frame_ms":31.29,"t_editable_ms":31.29,"rss_mb":24.52,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.91,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":14.43,"t_first_redraw_ms":14.37,"t_fonts_ms":5.00,"fonts_ms":1.74,"t_document_ms":4.53,"open_ms":1.28,"t_loaded_ms":13.62,"t_first_draw_ms":16.45,"t_first_frame_ms":31.44,"t_editable_ms":31.44,"rss_mb":24.20,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.92,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":14.56,"t_first_redraw_ms":14.50,"t_fonts_ms":4.99,"fonts_ms":1.75,"t_document_ms":4.36,"open_ms":1.12,"t_loaded_ms":13.71,"t_first_draw_ms":16.73,"t_first_frame_ms":32.69,"t_editable_ms":32.69,"rss_mb":24.33,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.22,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":14.23,"t_first_redraw_ms":14.17,"t_fonts_ms":5.31,"fonts_ms":1.71,"t_document_ms":5.01,"open_ms":1.42,"t_loaded_ms":13.39,"t_first_draw_ms":16.16,"t_first_frame_ms":31.03,"t_editable_ms":31.03,"rss_mb":24.31,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
```

</details>
