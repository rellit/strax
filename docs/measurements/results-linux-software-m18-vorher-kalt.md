# Startzeit: linux / software

> **Stand vor M18, Commit 4631425**, als Release-Build aus einem eigenen Arbeitsordner mit `--binary` gemessen. Vergleich: `results-linux-software-m18*.md`. Warmstarts in der Reihenfolge A-B-B-A (`m18-vorher`, `m18`, `m18-2`, `m18-vorher-2`), danach kalt `m18-vorher-kalt` und `m18-kalt`.

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m18-vorher-kalt --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Programm | 23022720 Bytes, Stand vor M18, Commit 4631425 (`--binary`) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 9.7 | 12.7 | 7.2 | 13.0 | 11.5 |
| `settings_ms` | Dauer settings.toml lesen | 0.3 | 0.5 | 0.2 | 0.7 | 0.4 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 14.3 | 17.5 | 11.0 | 19.2 | 16.8 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 18.3 | 24.0 | 14.3 | 24.1 | 24.1 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 37.1 | 43.8 | 29.7 | 57.9 | 57.9 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 37.2 | 43.9 | 29.7 | 58.0 | 58.0 |
| `t_loaded_ms` | Dokument in der Oberfläche | 34.2 | 40.2 | 26.8 | 55.0 | 55.0 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 41.2 | 48.7 | 32.8 | 62.1 | 62.1 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 62.2 | 79.8 | 50.5 | 88.7 | 88.7 |
| `t_editable_ms` | editierbar | 62.2 | 79.8 | 50.5 | 88.7 | 88.7 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 6.0 | 7.2 | 4.7 | 9.4 | 9.4 |
| `open_ms` | Dauer Datei laden und dekodieren | 2.1 | 2.7 | 1.6 | 2.9 | 2.7 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 22.0 | 22.2 | 21.8 | 22.2 | 21.8 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 62.2 ms – erreicht; p95 79.8 ms – erreicht. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.54,"settings_ms":0.37,"session_ms":0.02,"t_window_ms":57.98,"t_first_redraw_ms":57.89,"t_fonts_ms":24.12,"fonts_ms":9.39,"t_document_ms":16.80,"open_ms":2.69,"t_loaded_ms":54.99,"t_first_draw_ms":62.14,"t_first_frame_ms":88.72,"t_editable_ms":88.72,"rss_mb":21.84,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.28,"settings_ms":0.26,"session_ms":0.01,"t_window_ms":36.53,"t_first_redraw_ms":36.46,"t_fonts_ms":17.29,"fonts_ms":5.83,"t_document_ms":14.41,"open_ms":2.91,"t_loaded_ms":33.61,"t_first_draw_ms":40.07,"t_first_frame_ms":59.00,"t_editable_ms":59.00,"rss_mb":21.85,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.67,"settings_ms":0.35,"session_ms":0.01,"t_window_ms":39.58,"t_first_redraw_ms":39.47,"t_fonts_ms":21.75,"fonts_ms":6.13,"t_document_ms":17.35,"open_ms":1.96,"t_loaded_ms":36.39,"t_first_draw_ms":43.46,"t_first_frame_ms":68.52,"t_editable_ms":68.52,"rss_mb":22.09,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.81,"settings_ms":0.30,"session_ms":0.00,"t_window_ms":41.45,"t_first_redraw_ms":41.35,"t_fonts_ms":16.94,"fonts_ms":5.89,"t_document_ms":12.69,"open_ms":1.92,"t_loaded_ms":37.82,"t_first_draw_ms":45.94,"t_first_frame_ms":71.12,"t_editable_ms":71.12,"rss_mb":22.16,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.89,"settings_ms":0.29,"session_ms":0.01,"t_window_ms":34.85,"t_first_redraw_ms":34.80,"t_fonts_ms":17.76,"fonts_ms":5.26,"t_document_ms":14.15,"open_ms":2.06,"t_loaded_ms":32.75,"t_first_draw_ms":37.71,"t_first_frame_ms":54.85,"t_editable_ms":54.85,"rss_mb":22.09,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.62,"settings_ms":0.28,"session_ms":0.00,"t_window_ms":38.51,"t_first_redraw_ms":38.43,"t_fonts_ms":20.49,"fonts_ms":6.11,"t_document_ms":16.07,"open_ms":2.10,"t_loaded_ms":35.58,"t_first_draw_ms":42.60,"t_first_frame_ms":65.40,"t_editable_ms":65.40,"rss_mb":21.90,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.38,"settings_ms":0.39,"session_ms":0.01,"t_window_ms":42.96,"t_first_redraw_ms":42.88,"t_fonts_ms":22.41,"fonts_ms":7.22,"t_document_ms":17.46,"open_ms":2.57,"t_loaded_ms":40.16,"t_first_draw_ms":46.86,"t_first_frame_ms":69.34,"t_editable_ms":69.34,"rss_mb":22.05,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.48,"settings_ms":0.31,"session_ms":0.01,"t_window_ms":33.07,"t_first_redraw_ms":33.02,"t_fonts_ms":15.54,"fonts_ms":4.69,"t_document_ms":12.19,"open_ms":1.56,"t_loaded_ms":29.49,"t_first_draw_ms":36.39,"t_first_frame_ms":54.14,"t_editable_ms":54.14,"rss_mb":21.89,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.74,"settings_ms":0.34,"session_ms":0.01,"t_window_ms":40.91,"t_first_redraw_ms":40.83,"t_fonts_ms":19.49,"fonts_ms":6.81,"t_document_ms":14.57,"open_ms":2.26,"t_loaded_ms":37.42,"t_first_draw_ms":45.04,"t_first_frame_ms":66.84,"t_editable_ms":66.84,"rss_mb":21.97,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.38,"settings_ms":0.26,"session_ms":0.01,"t_window_ms":37.80,"t_first_redraw_ms":37.71,"t_fonts_ms":17.36,"fonts_ms":6.65,"t_document_ms":12.49,"open_ms":2.11,"t_loaded_ms":34.82,"t_first_draw_ms":42.39,"t_first_frame_ms":67.75,"t_editable_ms":67.75,"rss_mb":21.96,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.18,"settings_ms":0.46,"session_ms":0.01,"t_window_ms":43.93,"t_first_redraw_ms":43.82,"t_fonts_ms":20.93,"fonts_ms":6.33,"t_document_ms":16.40,"open_ms":2.16,"t_loaded_ms":39.78,"t_first_draw_ms":48.70,"t_first_frame_ms":79.78,"t_editable_ms":79.78,"rss_mb":21.92,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.04,"settings_ms":0.27,"session_ms":0.00,"t_window_ms":35.75,"t_first_redraw_ms":35.70,"t_fonts_ms":19.28,"fonts_ms":5.94,"t_document_ms":15.07,"open_ms":2.04,"t_loaded_ms":33.24,"t_first_draw_ms":38.70,"t_first_frame_ms":55.61,"t_editable_ms":55.61,"rss_mb":22.09,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.19,"settings_ms":0.22,"session_ms":0.01,"t_window_ms":32.37,"t_first_redraw_ms":32.32,"t_fonts_ms":15.43,"fonts_ms":5.74,"t_document_ms":11.77,"open_ms":2.55,"t_loaded_ms":29.84,"t_first_draw_ms":35.39,"t_first_frame_ms":55.43,"t_editable_ms":55.43,"rss_mb":21.99,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.74,"settings_ms":0.28,"session_ms":0.00,"t_window_ms":33.51,"t_first_redraw_ms":33.45,"t_fonts_ms":16.95,"fonts_ms":5.72,"t_document_ms":12.91,"open_ms":2.14,"t_loaded_ms":31.14,"t_first_draw_ms":36.59,"t_first_frame_ms":53.75,"t_editable_ms":53.75,"rss_mb":22.02,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":10.33,"settings_ms":0.32,"session_ms":0.02,"t_window_ms":39.48,"t_first_redraw_ms":39.41,"t_fonts_ms":18.95,"fonts_ms":6.29,"t_document_ms":14.48,"open_ms":2.02,"t_loaded_ms":36.90,"t_first_draw_ms":43.23,"t_first_frame_ms":63.78,"t_editable_ms":63.78,"rss_mb":22.01,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.22,"settings_ms":0.33,"session_ms":0.01,"t_window_ms":29.74,"t_first_redraw_ms":29.66,"t_fonts_ms":14.33,"fonts_ms":4.87,"t_document_ms":11.04,"open_ms":2.05,"t_loaded_ms":26.78,"t_first_draw_ms":32.78,"t_first_frame_ms":50.46,"t_editable_ms":50.46,"rss_mb":22.03,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.91,"settings_ms":0.33,"session_ms":0.01,"t_window_ms":34.76,"t_first_redraw_ms":34.71,"t_fonts_ms":16.87,"fonts_ms":5.41,"t_document_ms":12.89,"open_ms":1.77,"t_loaded_ms":32.46,"t_first_draw_ms":37.69,"t_first_frame_ms":55.31,"t_editable_ms":55.31,"rss_mb":22.00,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.58,"settings_ms":0.33,"session_ms":0.01,"t_window_ms":34.26,"t_first_redraw_ms":34.21,"t_fonts_ms":18.93,"fonts_ms":6.58,"t_document_ms":14.27,"open_ms":2.41,"t_loaded_ms":32.17,"t_first_draw_ms":37.20,"t_first_frame_ms":54.94,"t_editable_ms":54.94,"rss_mb":21.93,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.97,"settings_ms":0.71,"session_ms":0.00,"t_window_ms":42.83,"t_first_redraw_ms":42.75,"t_fonts_ms":24.01,"fonts_ms":6.82,"t_document_ms":19.23,"open_ms":2.58,"t_loaded_ms":39.78,"t_first_draw_ms":46.96,"t_first_frame_ms":69.85,"t_editable_ms":69.85,"rss_mb":22.17,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.20,"settings_ms":0.28,"session_ms":0.01,"t_window_ms":33.56,"t_first_redraw_ms":33.47,"t_fonts_ms":16.85,"fonts_ms":5.38,"t_document_ms":13.01,"open_ms":1.89,"t_loaded_ms":30.99,"t_first_draw_ms":37.58,"t_first_frame_ms":60.72,"t_editable_ms":60.72,"rss_mb":21.86,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
```

</details>
