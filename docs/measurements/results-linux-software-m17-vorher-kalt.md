# Startzeit: linux / software

> **Stand vor M17, Commit b49395d**, als Release-Build aus einem eigenen Arbeitsordner mit `--binary` gemessen. Vergleich: `results-linux-software-m17*.md`. Warmstarts in der Reihenfolge A-B-B-A (`m17-vorher`, `m17`, `m17-2`, `m17-vorher-2`), danach kalt `m17-vorher-kalt` und `m17-kalt`.

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m17-vorher-kalt --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Programm | 23028256 Bytes, Stand vor M17, Commit b49395d (`--binary`) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 9.2 | 11.3 | 6.5 | 12.3 | 9.1 |
| `settings_ms` | Dauer settings.toml lesen | 0.5 | 0.6 | 0.3 | 0.7 | 0.4 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 13.4 | 17.0 | 10.9 | 17.6 | 13.5 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 16.7 | 20.6 | 13.3 | 21.7 | 19.3 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 33.5 | 39.8 | 26.4 | 40.7 | 35.7 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 33.6 | 39.9 | 26.5 | 40.9 | 35.8 |
| `t_loaded_ms` | Dokument in der Oberfläche | 30.3 | 36.8 | 24.2 | 37.5 | 33.3 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 37.5 | 42.6 | 29.1 | 45.8 | 38.4 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 58.6 | 70.8 | 45.8 | 71.9 | 56.0 |
| `t_editable_ms` | editierbar | 58.6 | 70.8 | 45.8 | 71.9 | 56.0 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 5.4 | 6.4 | 4.3 | 8.2 | 8.2 |
| `open_ms` | Dauer Datei laden und dekodieren | 2.2 | 2.4 | 1.5 | 2.6 | 2.3 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 22.1 | 22.3 | 21.8 | 22.3 | 22.1 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 58.6 ms – erreicht; p95 70.8 ms – erreicht. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.10,"settings_ms":0.37,"session_ms":0.01,"t_window_ms":35.76,"t_first_redraw_ms":35.66,"t_fonts_ms":19.27,"fonts_ms":8.20,"t_document_ms":13.50,"open_ms":2.31,"t_loaded_ms":33.28,"t_first_draw_ms":38.41,"t_first_frame_ms":55.98,"t_editable_ms":55.98,"rss_mb":22.05,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":6.50,"settings_ms":0.33,"session_ms":0.01,"t_window_ms":26.50,"t_first_redraw_ms":26.44,"t_fonts_ms":13.27,"fonts_ms":4.79,"t_document_ms":10.90,"open_ms":2.07,"t_loaded_ms":24.20,"t_first_draw_ms":29.11,"t_first_frame_ms":45.84,"t_editable_ms":45.84,"rss_mb":22.05,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.19,"settings_ms":0.35,"session_ms":0.00,"t_window_ms":29.39,"t_first_redraw_ms":29.28,"t_fonts_ms":14.01,"fonts_ms":4.82,"t_document_ms":11.60,"open_ms":2.24,"t_loaded_ms":26.29,"t_first_draw_ms":33.69,"t_first_frame_ms":51.97,"t_editable_ms":51.97,"rss_mb":21.92,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.84,"settings_ms":0.57,"session_ms":0.01,"t_window_ms":34.94,"t_first_redraw_ms":34.84,"t_fonts_ms":18.55,"fonts_ms":6.06,"t_document_ms":14.15,"open_ms":1.90,"t_loaded_ms":32.56,"t_first_draw_ms":37.78,"t_first_frame_ms":54.34,"t_editable_ms":54.34,"rss_mb":22.05,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.51,"settings_ms":0.38,"session_ms":0.00,"t_window_ms":28.53,"t_first_redraw_ms":28.45,"t_fonts_ms":15.16,"fonts_ms":5.45,"t_document_ms":11.35,"open_ms":1.85,"t_loaded_ms":25.62,"t_first_draw_ms":31.37,"t_first_frame_ms":47.65,"t_editable_ms":47.65,"rss_mb":22.20,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":10.16,"settings_ms":0.45,"session_ms":0.01,"t_window_ms":37.00,"t_first_redraw_ms":36.69,"t_fonts_ms":18.19,"fonts_ms":5.37,"t_document_ms":14.85,"open_ms":2.35,"t_loaded_ms":33.17,"t_first_draw_ms":41.99,"t_first_frame_ms":71.87,"t_editable_ms":71.87,"rss_mb":21.91,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.41,"settings_ms":0.45,"session_ms":0.01,"t_window_ms":33.66,"t_first_redraw_ms":33.53,"t_fonts_ms":16.61,"fonts_ms":5.99,"t_document_ms":12.85,"open_ms":2.23,"t_loaded_ms":30.43,"t_first_draw_ms":37.15,"t_first_frame_ms":58.55,"t_editable_ms":58.55,"rss_mb":22.11,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.72,"settings_ms":0.38,"session_ms":0.00,"t_window_ms":32.92,"t_first_redraw_ms":32.78,"t_fonts_ms":15.25,"fonts_ms":5.37,"t_document_ms":11.75,"open_ms":2.12,"t_loaded_ms":29.73,"t_first_draw_ms":37.54,"t_first_frame_ms":61.08,"t_editable_ms":61.08,"rss_mb":22.28,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.33,"settings_ms":0.45,"session_ms":0.01,"t_window_ms":33.87,"t_first_redraw_ms":33.75,"t_fonts_ms":15.91,"fonts_ms":4.33,"t_document_ms":13.60,"open_ms":1.86,"t_loaded_ms":30.36,"t_first_draw_ms":37.94,"t_first_frame_ms":61.22,"t_editable_ms":61.22,"rss_mb":22.26,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.29,"settings_ms":0.50,"session_ms":0.00,"t_window_ms":29.36,"t_first_redraw_ms":29.28,"t_fonts_ms":17.49,"fonts_ms":6.39,"t_document_ms":13.31,"open_ms":2.64,"t_loaded_ms":26.71,"t_first_draw_ms":32.30,"t_first_frame_ms":50.08,"t_editable_ms":50.08,"rss_mb":22.07,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.35,"settings_ms":0.66,"session_ms":0.01,"t_window_ms":40.87,"t_first_redraw_ms":40.71,"t_fonts_ms":20.60,"fonts_ms":5.61,"t_document_ms":16.99,"open_ms":2.33,"t_loaded_ms":36.77,"t_first_draw_ms":45.83,"t_first_frame_ms":70.82,"t_editable_ms":70.82,"rss_mb":22.28,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.23,"settings_ms":0.40,"session_ms":0.00,"t_window_ms":28.16,"t_first_redraw_ms":28.03,"t_fonts_ms":14.18,"fonts_ms":5.07,"t_document_ms":11.59,"open_ms":2.24,"t_loaded_ms":25.33,"t_first_draw_ms":32.15,"t_first_frame_ms":55.72,"t_editable_ms":55.72,"rss_mb":21.81,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.67,"settings_ms":0.44,"session_ms":0.00,"t_window_ms":32.15,"t_first_redraw_ms":32.07,"t_fonts_ms":16.74,"fonts_ms":4.79,"t_document_ms":14.60,"open_ms":2.32,"t_loaded_ms":29.72,"t_first_draw_ms":35.56,"t_first_frame_ms":53.07,"t_editable_ms":53.07,"rss_mb":22.17,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.65,"settings_ms":0.45,"session_ms":0.00,"t_window_ms":33.56,"t_first_redraw_ms":33.46,"t_fonts_ms":16.39,"fonts_ms":4.45,"t_document_ms":13.31,"open_ms":1.50,"t_loaded_ms":30.21,"t_first_draw_ms":37.38,"t_first_frame_ms":60.68,"t_editable_ms":60.68,"rss_mb":22.08,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.57,"settings_ms":0.53,"session_ms":0.01,"t_window_ms":33.22,"t_first_redraw_ms":33.12,"t_fonts_ms":16.24,"fonts_ms":5.20,"t_document_ms":13.39,"open_ms":2.30,"t_loaded_ms":30.31,"t_first_draw_ms":36.82,"t_first_frame_ms":59.19,"t_editable_ms":59.19,"rss_mb":21.99,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":10.19,"settings_ms":0.59,"session_ms":0.01,"t_window_ms":37.14,"t_first_redraw_ms":37.01,"t_fonts_ms":19.10,"fonts_ms":5.81,"t_document_ms":15.23,"open_ms":2.11,"t_loaded_ms":34.01,"t_first_draw_ms":40.78,"t_first_frame_ms":64.35,"t_editable_ms":64.35,"rss_mb":22.20,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.26,"settings_ms":0.56,"session_ms":0.01,"t_window_ms":39.87,"t_first_redraw_ms":39.80,"t_fonts_ms":21.67,"fonts_ms":6.41,"t_document_ms":17.55,"open_ms":2.39,"t_loaded_ms":37.48,"t_first_draw_ms":42.58,"t_first_frame_ms":58.73,"t_editable_ms":58.73,"rss_mb":22.16,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":10.55,"settings_ms":0.53,"session_ms":0.01,"t_window_ms":35.75,"t_first_redraw_ms":35.65,"t_fonts_ms":18.90,"fonts_ms":5.82,"t_document_ms":15.90,"open_ms":2.32,"t_loaded_ms":33.07,"t_first_draw_ms":38.77,"t_first_frame_ms":55.40,"t_editable_ms":55.40,"rss_mb":22.06,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":10.48,"settings_ms":0.58,"session_ms":0.01,"t_window_ms":36.00,"t_first_redraw_ms":35.89,"t_fonts_ms":18.53,"fonts_ms":5.30,"t_document_ms":15.00,"open_ms":1.84,"t_loaded_ms":33.10,"t_first_draw_ms":39.70,"t_first_frame_ms":61.03,"t_editable_ms":61.03,"rss_mb":21.95,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.60,"settings_ms":0.39,"session_ms":0.01,"t_window_ms":31.44,"t_first_redraw_ms":31.32,"t_fonts_ms":15.02,"fonts_ms":4.54,"t_document_ms":12.85,"open_ms":2.25,"t_loaded_ms":28.14,"t_first_draw_ms":34.47,"t_first_frame_ms":62.78,"t_editable_ms":62.78,"rss_mb":22.20,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
```

</details>
