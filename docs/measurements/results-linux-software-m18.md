# Startzeit: linux / software

> **Stand M18 (Hex-Ansicht als Extension)**: Stand von Commit 74cfc86, mit `--binary` gemessen. Vergleich: `results-linux-software-m18-vorher*.md`. Warmstarts in der Reihenfolge A-B-B-A (`m18-vorher`, `m18`, `m18-2`, `m18-vorher-2`), danach kalt `m18-vorher-kalt` und `m18-kalt`.

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m18`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| `t_main_ms` | Prozessstart → `main` | 3.4 | 4.4 | 2.8 | 4.7 | 3.5 |
| `settings_ms` | Dauer settings.toml lesen | 0.0 | 0.1 | 0.0 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 5.4 | 6.1 | 4.7 | 7.2 | 5.5 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 6.1 | 7.0 | 5.1 | 8.0 | 6.5 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 16.2 | 20.7 | 13.9 | 23.5 | 18.0 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 16.2 | 20.8 | 14.1 | 23.6 | 18.1 |
| `t_loaded_ms` | Dokument in der Oberfläche | 15.4 | 19.9 | 13.2 | 22.3 | 16.8 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 18.3 | 23.9 | 16.1 | 26.8 | 21.2 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 39.1 | 48.8 | 32.2 | 49.8 | 45.4 |
| `t_editable_ms` | editierbar | 39.1 | 48.8 | 32.2 | 49.8 | 45.4 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 2.1 | 3.2 | 1.2 | 3.3 | 2.5 |
| `open_ms` | Dauer Datei laden und dekodieren | 1.3 | 2.0 | 0.8 | 2.4 | 1.6 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.5 | 24.6 | 24.3 | 24.6 | 24.4 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 39.1 ms – erreicht; p95 48.8 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.52,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":18.08,"t_first_redraw_ms":17.99,"t_fonts_ms":6.46,"fonts_ms":2.53,"t_document_ms":5.54,"open_ms":1.61,"t_loaded_ms":16.84,"t_first_draw_ms":21.21,"t_first_frame_ms":45.36,"t_editable_ms":45.36,"rss_mb":24.35,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.94,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":14.09,"t_first_redraw_ms":14.03,"t_fonts_ms":5.36,"fonts_ms":2.05,"t_document_ms":5.49,"open_ms":1.09,"t_loaded_ms":13.17,"t_first_draw_ms":16.08,"t_first_frame_ms":32.38,"t_editable_ms":32.38,"rss_mb":24.42,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.47,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":16.39,"t_first_redraw_ms":16.34,"t_fonts_ms":6.03,"fonts_ms":2.22,"t_document_ms":5.04,"open_ms":1.20,"t_loaded_ms":15.56,"t_first_draw_ms":18.52,"t_first_frame_ms":37.10,"t_editable_ms":37.10,"rss_mb":24.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.76,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":18.56,"t_first_redraw_ms":18.49,"t_fonts_ms":6.08,"fonts_ms":1.97,"t_document_ms":5.57,"open_ms":1.40,"t_loaded_ms":17.43,"t_first_draw_ms":21.30,"t_first_frame_ms":40.69,"t_editable_ms":40.69,"rss_mb":24.52,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.11,"settings_ms":0.04,"session_ms":0.03,"t_window_ms":15.81,"t_first_redraw_ms":15.76,"t_fonts_ms":6.76,"fonts_ms":3.26,"t_document_ms":5.65,"open_ms":2.05,"t_loaded_ms":15.02,"t_first_draw_ms":17.81,"t_first_frame_ms":35.14,"t_editable_ms":35.14,"rss_mb":24.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.95,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":14.18,"t_first_redraw_ms":13.95,"t_fonts_ms":5.11,"fonts_ms":1.80,"t_document_ms":4.66,"open_ms":1.39,"t_loaded_ms":13.22,"t_first_draw_ms":16.45,"t_first_frame_ms":32.25,"t_editable_ms":32.25,"rss_mb":24.51,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.08,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":20.77,"t_first_redraw_ms":20.72,"t_fonts_ms":5.35,"fonts_ms":1.91,"t_document_ms":5.08,"open_ms":0.76,"t_loaded_ms":19.95,"t_first_draw_ms":23.00,"t_first_frame_ms":39.85,"t_editable_ms":39.85,"rss_mb":24.39,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.00,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":14.74,"t_first_redraw_ms":14.69,"t_fonts_ms":5.49,"fonts_ms":2.13,"t_document_ms":4.76,"open_ms":1.36,"t_loaded_ms":13.87,"t_first_draw_ms":16.79,"t_first_frame_ms":33.28,"t_editable_ms":33.28,"rss_mb":24.47,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.28,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":15.08,"t_first_redraw_ms":15.03,"t_fonts_ms":5.47,"fonts_ms":1.83,"t_document_ms":4.87,"open_ms":1.21,"t_loaded_ms":14.26,"t_first_draw_ms":16.97,"t_first_frame_ms":32.65,"t_editable_ms":32.65,"rss_mb":24.57,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.98,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":14.80,"t_first_redraw_ms":14.75,"t_fonts_ms":5.41,"fonts_ms":2.10,"t_document_ms":5.34,"open_ms":2.00,"t_loaded_ms":13.99,"t_first_draw_ms":16.81,"t_first_frame_ms":35.09,"t_editable_ms":35.09,"rss_mb":24.34,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.02,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":16.09,"t_first_redraw_ms":16.04,"t_fonts_ms":5.85,"fonts_ms":2.45,"t_document_ms":4.76,"open_ms":1.43,"t_loaded_ms":15.28,"t_first_draw_ms":18.13,"t_first_frame_ms":34.78,"t_editable_ms":34.78,"rss_mb":24.64,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":4.06,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":16.08,"t_first_redraw_ms":16.03,"t_fonts_ms":6.76,"fonts_ms":1.92,"t_document_ms":5.76,"open_ms":0.98,"t_loaded_ms":15.25,"t_first_draw_ms":18.10,"t_first_frame_ms":40.53,"t_editable_ms":40.53,"rss_mb":24.42,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":4.02,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":23.57,"t_first_redraw_ms":23.49,"t_fonts_ms":6.74,"fonts_ms":1.25,"t_document_ms":5.53,"open_ms":1.01,"t_loaded_ms":22.32,"t_first_draw_ms":26.79,"t_first_frame_ms":49.82,"t_editable_ms":49.82,"rss_mb":24.34,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.82,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":18.77,"t_first_redraw_ms":18.70,"t_fonts_ms":6.67,"fonts_ms":2.43,"t_document_ms":5.34,"open_ms":1.07,"t_loaded_ms":17.67,"t_first_draw_ms":21.80,"t_first_frame_ms":45.04,"t_editable_ms":45.04,"rss_mb":24.48,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":4.36,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":19.49,"t_first_redraw_ms":19.44,"t_fonts_ms":7.97,"fonts_ms":3.22,"t_document_ms":7.22,"open_ms":2.39,"t_loaded_ms":18.70,"t_first_draw_ms":21.73,"t_first_frame_ms":38.31,"t_editable_ms":38.31,"rss_mb":24.30,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":4.71,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":20.70,"t_first_redraw_ms":20.62,"t_fonts_ms":7.03,"fonts_ms":1.90,"t_document_ms":6.08,"open_ms":0.93,"t_loaded_ms":19.47,"t_first_draw_ms":23.85,"t_first_frame_ms":48.80,"t_editable_ms":48.80,"rss_mb":24.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.10,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":14.30,"t_first_redraw_ms":14.25,"t_fonts_ms":5.13,"fonts_ms":1.70,"t_document_ms":5.36,"open_ms":1.09,"t_loaded_ms":13.46,"t_first_draw_ms":16.22,"t_first_frame_ms":32.18,"t_editable_ms":32.18,"rss_mb":24.60,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.99,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":19.38,"t_first_redraw_ms":19.30,"t_fonts_ms":7.04,"fonts_ms":2.57,"t_document_ms":5.76,"open_ms":1.30,"t_loaded_ms":18.12,"t_first_draw_ms":22.67,"t_first_frame_ms":47.29,"t_editable_ms":47.29,"rss_mb":24.48,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.50,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":19.79,"t_first_redraw_ms":19.72,"t_fonts_ms":6.23,"fonts_ms":2.30,"t_document_ms":5.85,"open_ms":1.91,"t_loaded_ms":18.75,"t_first_draw_ms":22.60,"t_first_frame_ms":43.35,"t_editable_ms":43.35,"rss_mb":24.60,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.79,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":15.75,"t_first_redraw_ms":15.70,"t_fonts_ms":5.09,"fonts_ms":1.94,"t_document_ms":4.81,"open_ms":1.60,"t_loaded_ms":14.86,"t_first_draw_ms":17.81,"t_first_frame_ms":40.01,"t_editable_ms":40.01,"rss_mb":24.37,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
```

</details>
