# Startzeit: linux / software

> **Stand M18 (Hex-Ansicht als Extension)**: Stand von Commit 74cfc86, mit `--binary` gemessen. Vergleich: `results-linux-software-m18-vorher*.md`. Warmstarts in der Reihenfolge A-B-B-A (`m18-vorher`, `m18`, `m18-2`, `m18-vorher-2`), danach kalt `m18-vorher-kalt` und `m18-kalt`.

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m18-kalt --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Programm | 23221888 Bytes, Stand M18 (`--binary`) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 9.4 | 11.6 | 6.7 | 11.8 | 11.6 |
| `settings_ms` | Dauer settings.toml lesen | 0.3 | 0.4 | 0.2 | 0.6 | 0.6 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 13.6 | 16.4 | 10.3 | 16.6 | 16.6 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 18.0 | 20.9 | 14.1 | 21.1 | 20.9 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 36.2 | 41.9 | 28.4 | 42.8 | 35.1 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 36.3 | 42.0 | 28.5 | 42.8 | 35.1 |
| `t_loaded_ms` | Dokument in der Oberfläche | 33.8 | 38.3 | 26.1 | 39.5 | 32.8 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 39.3 | 46.1 | 31.6 | 47.2 | 38.2 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 59.5 | 70.7 | 48.3 | 73.3 | 56.4 |
| `t_editable_ms` | editierbar | 59.5 | 70.7 | 48.3 | 73.3 | 56.4 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 6.0 | 6.6 | 5.1 | 9.0 | 5.7 |
| `open_ms` | Dauer Datei laden und dekodieren | 2.1 | 2.4 | 1.7 | 2.5 | 1.7 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 22.1 | 22.2 | 22.0 | 22.3 | 22.2 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 59.5 ms – erreicht; p95 70.7 ms – erreicht. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.58,"settings_ms":0.56,"session_ms":0.02,"t_window_ms":35.13,"t_first_redraw_ms":35.08,"t_fonts_ms":20.93,"fonts_ms":5.65,"t_document_ms":16.61,"open_ms":1.67,"t_loaded_ms":32.84,"t_first_draw_ms":38.25,"t_first_frame_ms":56.36,"t_editable_ms":56.36,"rss_mb":22.20,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.76,"settings_ms":0.38,"session_ms":0.00,"t_window_ms":38.78,"t_first_redraw_ms":38.72,"t_fonts_ms":20.72,"fonts_ms":6.23,"t_document_ms":16.13,"open_ms":1.98,"t_loaded_ms":36.25,"t_first_draw_ms":42.31,"t_first_frame_ms":60.48,"t_editable_ms":60.48,"rss_mb":22.11,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.08,"settings_ms":0.23,"session_ms":0.00,"t_window_ms":39.78,"t_first_redraw_ms":39.69,"t_fonts_ms":17.86,"fonts_ms":6.62,"t_document_ms":12.97,"open_ms":2.05,"t_loaded_ms":36.51,"t_first_draw_ms":44.06,"t_first_frame_ms":69.09,"t_editable_ms":69.09,"rss_mb":22.17,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.23,"settings_ms":0.31,"session_ms":0.01,"t_window_ms":36.67,"t_first_redraw_ms":36.59,"t_fonts_ms":17.98,"fonts_ms":6.33,"t_document_ms":13.70,"open_ms":2.36,"t_loaded_ms":33.98,"t_first_draw_ms":40.48,"t_first_frame_ms":62.02,"t_editable_ms":62.02,"rss_mb":22.14,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":10.71,"settings_ms":0.32,"session_ms":0.01,"t_window_ms":36.40,"t_first_redraw_ms":36.33,"t_fonts_ms":19.81,"fonts_ms":6.26,"t_document_ms":15.57,"open_ms":2.42,"t_loaded_ms":33.77,"t_first_draw_ms":39.53,"t_first_frame_ms":57.30,"t_editable_ms":57.30,"rss_mb":22.16,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.41,"settings_ms":0.22,"session_ms":0.00,"t_window_ms":30.98,"t_first_redraw_ms":30.91,"t_fonts_ms":15.28,"fonts_ms":5.65,"t_document_ms":11.75,"open_ms":2.50,"t_loaded_ms":28.50,"t_first_draw_ms":34.04,"t_first_frame_ms":51.39,"t_editable_ms":51.39,"rss_mb":22.06,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.17,"settings_ms":0.23,"session_ms":0.01,"t_window_ms":31.51,"t_first_redraw_ms":31.42,"t_fonts_ms":16.65,"fonts_ms":6.02,"t_document_ms":12.31,"open_ms":2.14,"t_loaded_ms":28.69,"t_first_draw_ms":35.82,"t_first_frame_ms":61.14,"t_editable_ms":61.14,"rss_mb":22.33,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.51,"settings_ms":0.27,"session_ms":0.01,"t_window_ms":41.96,"t_first_redraw_ms":41.88,"t_fonts_ms":21.06,"fonts_ms":9.01,"t_document_ms":13.43,"open_ms":1.74,"t_loaded_ms":38.28,"t_first_draw_ms":46.09,"t_first_frame_ms":70.69,"t_editable_ms":70.69,"rss_mb":22.14,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":6.74,"settings_ms":0.19,"session_ms":0.00,"t_window_ms":28.51,"t_first_redraw_ms":28.45,"t_fonts_ms":14.13,"fonts_ms":5.35,"t_document_ms":10.34,"open_ms":1.88,"t_loaded_ms":26.10,"t_first_draw_ms":31.62,"t_first_frame_ms":48.34,"t_editable_ms":48.34,"rss_mb":22.05,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.71,"settings_ms":0.31,"session_ms":0.01,"t_window_ms":36.11,"t_first_redraw_ms":36.02,"t_fonts_ms":17.09,"fonts_ms":5.09,"t_document_ms":13.31,"open_ms":1.68,"t_loaded_ms":33.93,"t_first_draw_ms":38.89,"t_first_frame_ms":56.57,"t_editable_ms":56.57,"rss_mb":22.13,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.71,"settings_ms":0.24,"session_ms":0.01,"t_window_ms":30.46,"t_first_redraw_ms":30.41,"t_fonts_ms":15.31,"fonts_ms":5.48,"t_document_ms":11.11,"open_ms":1.66,"t_loaded_ms":28.22,"t_first_draw_ms":33.59,"t_first_frame_ms":50.92,"t_editable_ms":50.92,"rss_mb":22.04,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.44,"settings_ms":0.27,"session_ms":0.01,"t_window_ms":32.38,"t_first_redraw_ms":32.28,"t_fonts_ms":16.15,"fonts_ms":5.44,"t_document_ms":12.52,"open_ms":2.13,"t_loaded_ms":29.68,"t_first_draw_ms":35.73,"t_first_frame_ms":53.31,"t_editable_ms":53.31,"rss_mb":22.09,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.44,"settings_ms":0.31,"session_ms":0.01,"t_window_ms":39.21,"t_first_redraw_ms":39.12,"t_fonts_ms":20.94,"fonts_ms":6.57,"t_document_ms":16.35,"open_ms":2.33,"t_loaded_ms":36.22,"t_first_draw_ms":43.47,"t_first_frame_ms":67.84,"t_editable_ms":67.84,"rss_mb":22.19,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.89,"settings_ms":0.39,"session_ms":0.00,"t_window_ms":36.98,"t_first_redraw_ms":36.92,"t_fonts_ms":17.93,"fonts_ms":6.36,"t_document_ms":13.53,"open_ms":1.93,"t_loaded_ms":34.14,"t_first_draw_ms":40.81,"t_first_frame_ms":63.81,"t_editable_ms":63.81,"rss_mb":22.08,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.92,"settings_ms":0.24,"session_ms":0.01,"t_window_ms":31.28,"t_first_redraw_ms":31.21,"t_fonts_ms":15.89,"fonts_ms":5.06,"t_document_ms":13.55,"open_ms":2.34,"t_loaded_ms":28.89,"t_first_draw_ms":34.30,"t_first_frame_ms":54.09,"t_editable_ms":54.09,"rss_mb":22.12,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":10.40,"settings_ms":0.32,"session_ms":0.01,"t_window_ms":35.87,"t_first_redraw_ms":35.81,"t_fonts_ms":18.71,"fonts_ms":5.74,"t_document_ms":14.71,"open_ms":1.99,"t_loaded_ms":33.28,"t_first_draw_ms":39.11,"t_first_frame_ms":58.45,"t_editable_ms":58.45,"rss_mb":22.05,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.45,"settings_ms":0.24,"session_ms":0.01,"t_window_ms":33.25,"t_first_redraw_ms":33.17,"t_fonts_ms":17.70,"fonts_ms":6.08,"t_document_ms":13.63,"open_ms":2.29,"t_loaded_ms":30.49,"t_first_draw_ms":36.69,"t_first_frame_ms":55.08,"t_editable_ms":55.08,"rss_mb":22.09,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.60,"settings_ms":0.35,"session_ms":0.01,"t_window_ms":42.84,"t_first_redraw_ms":42.76,"t_fonts_ms":20.70,"fonts_ms":6.24,"t_document_ms":16.37,"open_ms":2.31,"t_loaded_ms":39.48,"t_first_draw_ms":47.19,"t_first_frame_ms":73.35,"t_editable_ms":73.35,"rss_mb":22.04,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.43,"settings_ms":0.42,"session_ms":0.01,"t_window_ms":36.62,"t_first_redraw_ms":36.54,"t_fonts_ms":19.31,"fonts_ms":5.27,"t_document_ms":15.71,"open_ms":1.94,"t_loaded_ms":33.91,"t_first_draw_ms":40.52,"t_first_frame_ms":62.28,"t_editable_ms":62.28,"rss_mb":22.10,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.30,"settings_ms":0.38,"session_ms":0.01,"t_window_ms":36.86,"t_first_redraw_ms":36.78,"t_fonts_ms":18.47,"fonts_ms":6.35,"t_document_ms":13.95,"open_ms":2.20,"t_loaded_ms":33.82,"t_first_draw_ms":41.72,"t_first_frame_ms":62.37,"t_editable_ms":62.37,"rss_mb":22.25,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
```

</details>
