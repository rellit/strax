# Startzeit: linux / software

> **Stand M17 (Terminal je Tab)**: Arbeitsstand des Commits „[app/terminal] Show a terminal below each tab's text“, mit `--binary` gemessen. Vergleich: `results-linux-software-m17-vorher*.md`. Warmstarts in der Reihenfolge A-B-B-A (`m17-vorher`, `m17`, `m17-2`, `m17-vorher-2`), danach kalt `m17-vorher-kalt` und `m17-kalt`.

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m17-kalt --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| `t_main_ms` | Prozessstart → `main` | 8.6 | 10.7 | 6.5 | 10.8 | 7.4 |
| `settings_ms` | Dauer settings.toml lesen | 0.5 | 0.6 | 0.3 | 0.6 | 0.5 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 13.4 | 15.2 | 10.2 | 15.7 | 11.1 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 16.5 | 18.8 | 13.3 | 20.1 | 14.2 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 31.2 | 36.0 | 24.9 | 36.4 | 27.4 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 31.4 | 36.2 | 25.0 | 36.6 | 27.6 |
| `t_loaded_ms` | Dokument in der Oberfläche | 28.5 | 32.6 | 22.6 | 34.1 | 25.0 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 34.1 | 39.0 | 28.9 | 39.4 | 30.3 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 52.3 | 58.7 | 47.9 | 64.0 | 54.4 |
| `t_editable_ms` | editierbar | 52.3 | 58.7 | 47.9 | 64.0 | 54.4 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 5.2 | 6.2 | 4.2 | 6.7 | 4.4 |
| `open_ms` | Dauer Datei laden und dekodieren | 2.1 | 2.5 | 1.6 | 2.8 | 1.7 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 22.1 | 22.2 | 21.9 | 22.3 | 22.0 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 52.3 ms – erreicht; p95 58.7 ms – erreicht. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.38,"settings_ms":0.48,"session_ms":0.01,"t_window_ms":27.58,"t_first_redraw_ms":27.43,"t_fonts_ms":14.21,"fonts_ms":4.38,"t_document_ms":11.14,"open_ms":1.67,"t_loaded_ms":25.01,"t_first_draw_ms":30.33,"t_first_frame_ms":54.42,"t_editable_ms":54.42,"rss_mb":22.02,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":10.76,"settings_ms":0.49,"session_ms":0.03,"t_window_ms":34.02,"t_first_redraw_ms":33.85,"t_fonts_ms":18.55,"fonts_ms":5.22,"t_document_ms":15.18,"open_ms":2.05,"t_loaded_ms":30.81,"t_first_draw_ms":36.96,"t_first_frame_ms":54.33,"t_editable_ms":54.33,"rss_mb":22.12,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.26,"settings_ms":0.43,"session_ms":0.00,"t_window_ms":33.96,"t_first_redraw_ms":33.82,"t_fonts_ms":17.10,"fonts_ms":5.37,"t_document_ms":13.76,"open_ms":2.40,"t_loaded_ms":31.22,"t_first_draw_ms":36.65,"t_first_frame_ms":54.10,"t_editable_ms":54.10,"rss_mb":22.08,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.59,"settings_ms":0.42,"session_ms":0.00,"t_window_ms":34.30,"t_first_redraw_ms":34.16,"t_fonts_ms":18.18,"fonts_ms":6.67,"t_document_ms":13.47,"open_ms":2.54,"t_loaded_ms":31.39,"t_first_draw_ms":36.98,"t_first_frame_ms":54.05,"t_editable_ms":54.05,"rss_mb":21.93,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":10.70,"settings_ms":0.50,"session_ms":0.01,"t_window_ms":36.59,"t_first_redraw_ms":36.42,"t_fonts_ms":17.52,"fonts_ms":4.27,"t_document_ms":14.61,"open_ms":1.59,"t_loaded_ms":34.12,"t_first_draw_ms":39.40,"t_first_frame_ms":57.29,"t_editable_ms":57.29,"rss_mb":22.21,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.57,"settings_ms":0.47,"session_ms":0.00,"t_window_ms":30.58,"t_first_redraw_ms":30.43,"t_fonts_ms":15.97,"fonts_ms":4.98,"t_document_ms":13.02,"open_ms":2.29,"t_loaded_ms":28.31,"t_first_draw_ms":33.42,"t_first_frame_ms":50.82,"t_editable_ms":50.82,"rss_mb":22.04,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.75,"settings_ms":0.55,"session_ms":0.01,"t_window_ms":28.81,"t_first_redraw_ms":28.57,"t_fonts_ms":15.24,"fonts_ms":4.99,"t_document_ms":11.62,"open_ms":1.66,"t_loaded_ms":26.13,"t_first_draw_ms":31.81,"t_first_frame_ms":48.45,"t_editable_ms":48.45,"rss_mb":21.96,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.66,"settings_ms":0.43,"session_ms":0.00,"t_window_ms":28.35,"t_first_redraw_ms":28.19,"t_fonts_ms":15.11,"fonts_ms":5.00,"t_document_ms":11.63,"open_ms":1.93,"t_loaded_ms":26.01,"t_first_draw_ms":31.06,"t_first_frame_ms":47.92,"t_editable_ms":47.92,"rss_mb":22.09,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.96,"settings_ms":0.53,"session_ms":0.01,"t_window_ms":30.32,"t_first_redraw_ms":30.19,"t_fonts_ms":16.12,"fonts_ms":5.27,"t_document_ms":13.03,"open_ms":2.27,"t_loaded_ms":28.16,"t_first_draw_ms":32.91,"t_first_frame_ms":48.93,"t_editable_ms":48.93,"rss_mb":22.08,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.61,"settings_ms":0.45,"session_ms":0.00,"t_window_ms":36.25,"t_first_redraw_ms":36.05,"t_fonts_ms":16.13,"fonts_ms":4.25,"t_document_ms":13.52,"open_ms":1.79,"t_loaded_ms":29.65,"t_first_draw_ms":39.04,"t_first_frame_ms":55.37,"t_editable_ms":55.37,"rss_mb":22.09,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":6.54,"settings_ms":0.34,"session_ms":0.00,"t_window_ms":24.98,"t_first_redraw_ms":24.85,"t_fonts_ms":13.30,"fonts_ms":4.61,"t_document_ms":10.25,"open_ms":1.98,"t_loaded_ms":22.56,"t_first_draw_ms":28.88,"t_first_frame_ms":48.71,"t_editable_ms":48.71,"rss_mb":22.07,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.59,"settings_ms":0.48,"session_ms":0.01,"t_window_ms":34.93,"t_first_redraw_ms":34.73,"t_fonts_ms":17.53,"fonts_ms":6.15,"t_document_ms":13.27,"open_ms":2.34,"t_loaded_ms":31.50,"t_first_draw_ms":37.96,"t_first_frame_ms":54.76,"t_editable_ms":54.76,"rss_mb":22.07,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":10.12,"settings_ms":0.57,"session_ms":0.01,"t_window_ms":35.01,"t_first_redraw_ms":34.89,"t_fonts_ms":18.84,"fonts_ms":5.67,"t_document_ms":14.68,"open_ms":1.78,"t_loaded_ms":32.56,"t_first_draw_ms":37.55,"t_first_frame_ms":53.65,"t_editable_ms":53.65,"rss_mb":22.08,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.26,"settings_ms":0.53,"session_ms":0.01,"t_window_ms":31.81,"t_first_redraw_ms":31.59,"t_fonts_ms":16.11,"fonts_ms":5.18,"t_document_ms":12.69,"open_ms":2.16,"t_loaded_ms":28.07,"t_first_draw_ms":35.96,"t_first_frame_ms":64.03,"t_editable_ms":64.03,"rss_mb":22.10,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.64,"settings_ms":0.47,"session_ms":0.00,"t_window_ms":31.72,"t_first_redraw_ms":31.58,"t_fonts_ms":17.60,"fonts_ms":5.48,"t_document_ms":14.09,"open_ms":2.16,"t_loaded_ms":29.19,"t_first_draw_ms":34.51,"t_first_frame_ms":50.99,"t_editable_ms":50.99,"rss_mb":21.98,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.34,"settings_ms":0.60,"session_ms":0.01,"t_window_ms":29.92,"t_first_redraw_ms":29.73,"t_fonts_ms":15.53,"fonts_ms":4.59,"t_document_ms":12.40,"open_ms":1.88,"t_loaded_ms":27.14,"t_first_draw_ms":32.73,"t_first_frame_ms":49.91,"t_editable_ms":49.91,"rss_mb":22.06,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.54,"settings_ms":0.50,"session_ms":0.00,"t_window_ms":30.75,"t_first_redraw_ms":30.59,"t_fonts_ms":16.85,"fonts_ms":5.45,"t_document_ms":13.69,"open_ms":2.76,"t_loaded_ms":28.11,"t_first_draw_ms":33.55,"t_first_frame_ms":50.85,"t_editable_ms":50.85,"rss_mb":22.14,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.59,"settings_ms":0.55,"session_ms":0.01,"t_window_ms":31.00,"t_first_redraw_ms":30.85,"t_fonts_ms":17.94,"fonts_ms":5.35,"t_document_ms":14.48,"open_ms":2.31,"t_loaded_ms":28.65,"t_first_draw_ms":33.79,"t_first_frame_ms":50.55,"t_editable_ms":50.55,"rss_mb":22.19,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":10.74,"settings_ms":0.55,"session_ms":0.00,"t_window_ms":35.24,"t_first_redraw_ms":35.08,"t_fonts_ms":20.06,"fonts_ms":6.17,"t_document_ms":15.71,"open_ms":2.08,"t_loaded_ms":32.17,"t_first_draw_ms":38.63,"t_first_frame_ms":58.68,"t_editable_ms":58.68,"rss_mb":22.09,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.53,"settings_ms":0.43,"session_ms":0.01,"t_window_ms":29.03,"t_first_redraw_ms":28.89,"t_fonts_ms":16.05,"fonts_ms":5.21,"t_document_ms":12.43,"open_ms":1.76,"t_loaded_ms":26.57,"t_first_draw_ms":31.72,"t_first_frame_ms":48.39,"t_editable_ms":48.39,"rss_mb":22.32,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
```

</details>
