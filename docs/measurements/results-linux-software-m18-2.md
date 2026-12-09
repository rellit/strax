# Startzeit: linux / software

> **Stand M18 (Hex-Ansicht als Extension)**: Stand von Commit 74cfc86, mit `--binary` gemessen. Vergleich: `results-linux-software-m18-vorher*.md`. Warmstarts in der Reihenfolge A-B-B-A (`m18-vorher`, `m18`, `m18-2`, `m18-vorher-2`), danach kalt `m18-vorher-kalt` und `m18-kalt`.

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m18-2`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| `t_main_ms` | Prozessstart → `main` | 3.2 | 3.9 | 2.8 | 4.0 | 2.8 |
| `settings_ms` | Dauer settings.toml lesen | 0.0 | 0.1 | 0.0 | 0.1 | 0.0 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 5.2 | 5.6 | 4.2 | 6.5 | 4.2 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 5.6 | 6.1 | 4.9 | 6.2 | 4.9 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 15.7 | 18.4 | 13.6 | 18.4 | 13.9 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 15.7 | 18.4 | 13.7 | 18.5 | 13.9 |
| `t_loaded_ms` | Dokument in der Oberfläche | 14.8 | 17.3 | 12.9 | 17.3 | 13.1 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 18.6 | 21.5 | 15.8 | 21.6 | 16.3 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 35.5 | 44.2 | 32.1 | 44.9 | 32.9 |
| `t_editable_ms` | editierbar | 35.5 | 44.2 | 32.1 | 44.9 | 32.9 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.9 | 2.2 | 1.0 | 2.3 | 1.0 |
| `open_ms` | Dauer Datei laden und dekodieren | 1.3 | 1.9 | 0.8 | 1.9 | 1.1 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.5 | 24.6 | 24.3 | 24.7 | 24.5 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 35.5 ms – erreicht; p95 44.2 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.83,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":13.92,"t_first_redraw_ms":13.87,"t_fonts_ms":4.87,"fonts_ms":0.97,"t_document_ms":4.20,"open_ms":1.07,"t_loaded_ms":13.09,"t_first_draw_ms":16.33,"t_first_frame_ms":32.86,"t_editable_ms":32.86,"rss_mb":24.48,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.13,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":15.66,"t_first_redraw_ms":15.42,"t_fonts_ms":5.68,"fonts_ms":2.25,"t_document_ms":5.44,"open_ms":1.93,"t_loaded_ms":14.52,"t_first_draw_ms":20.12,"t_first_frame_ms":35.51,"t_editable_ms":35.51,"rss_mb":24.60,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.99,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":16.99,"t_first_redraw_ms":16.93,"t_fonts_ms":5.13,"fonts_ms":1.81,"t_document_ms":4.68,"open_ms":1.27,"t_loaded_ms":15.28,"t_first_draw_ms":19.59,"t_first_frame_ms":36.08,"t_editable_ms":36.08,"rss_mb":24.32,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.63,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":18.39,"t_first_redraw_ms":18.32,"t_fonts_ms":6.02,"fonts_ms":1.99,"t_document_ms":5.61,"open_ms":1.56,"t_loaded_ms":17.28,"t_first_draw_ms":21.43,"t_first_frame_ms":44.91,"t_editable_ms":44.91,"rss_mb":24.52,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.77,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":14.93,"t_first_redraw_ms":14.88,"t_fonts_ms":5.94,"fonts_ms":1.81,"t_document_ms":5.63,"open_ms":1.46,"t_loaded_ms":14.01,"t_first_draw_ms":16.86,"t_first_frame_ms":32.39,"t_editable_ms":32.39,"rss_mb":24.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.82,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":13.68,"t_first_redraw_ms":13.61,"t_fonts_ms":4.86,"fonts_ms":1.68,"t_document_ms":4.43,"open_ms":1.26,"t_loaded_ms":12.90,"t_first_draw_ms":15.85,"t_first_frame_ms":37.83,"t_editable_ms":37.83,"rss_mb":24.49,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.59,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":17.18,"t_first_redraw_ms":17.12,"t_fonts_ms":6.23,"fonts_ms":2.24,"t_document_ms":5.39,"open_ms":1.43,"t_loaded_ms":16.15,"t_first_draw_ms":19.87,"t_first_frame_ms":41.74,"t_editable_ms":41.74,"rss_mb":24.51,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.59,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":17.67,"t_first_redraw_ms":17.62,"t_fonts_ms":6.03,"fonts_ms":2.08,"t_document_ms":6.45,"open_ms":1.06,"t_loaded_ms":16.83,"t_first_draw_ms":19.72,"t_first_frame_ms":35.49,"t_editable_ms":35.49,"rss_mb":24.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.97,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":14.98,"t_first_redraw_ms":14.89,"t_fonts_ms":5.44,"fonts_ms":2.09,"t_document_ms":4.76,"open_ms":1.42,"t_loaded_ms":14.16,"t_first_draw_ms":16.94,"t_first_frame_ms":33.79,"t_editable_ms":33.79,"rss_mb":24.48,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.01,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":13.90,"t_first_redraw_ms":13.82,"t_fonts_ms":5.46,"fonts_ms":1.06,"t_document_ms":4.72,"open_ms":1.34,"t_loaded_ms":13.06,"t_first_draw_ms":16.01,"t_first_frame_ms":32.13,"t_editable_ms":32.13,"rss_mb":24.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.01,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":14.68,"t_first_redraw_ms":14.59,"t_fonts_ms":5.35,"fonts_ms":1.98,"t_document_ms":4.75,"open_ms":1.35,"t_loaded_ms":13.58,"t_first_draw_ms":17.91,"t_first_frame_ms":34.74,"t_editable_ms":34.74,"rss_mb":24.73,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.56,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":17.24,"t_first_redraw_ms":17.18,"t_fonts_ms":5.98,"fonts_ms":2.01,"t_document_ms":5.37,"open_ms":1.40,"t_loaded_ms":16.30,"t_first_draw_ms":19.20,"t_first_frame_ms":35.16,"t_editable_ms":35.16,"rss_mb":24.54,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.99,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":14.92,"t_first_redraw_ms":14.84,"t_fonts_ms":5.31,"fonts_ms":1.95,"t_document_ms":4.66,"open_ms":1.31,"t_loaded_ms":13.85,"t_first_draw_ms":16.93,"t_first_frame_ms":34.71,"t_editable_ms":34.71,"rss_mb":24.61,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.19,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":15.80,"t_first_redraw_ms":15.75,"t_fonts_ms":5.89,"fonts_ms":2.34,"t_document_ms":5.46,"open_ms":1.86,"t_loaded_ms":14.89,"t_first_draw_ms":17.95,"t_first_frame_ms":35.02,"t_editable_ms":35.02,"rss_mb":24.46,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.61,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":16.40,"t_first_redraw_ms":16.33,"t_fonts_ms":5.61,"fonts_ms":1.68,"t_document_ms":5.16,"open_ms":1.17,"t_loaded_ms":15.36,"t_first_draw_ms":19.19,"t_first_frame_ms":38.83,"t_editable_ms":38.83,"rss_mb":24.61,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.89,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":18.03,"t_first_redraw_ms":17.96,"t_fonts_ms":6.08,"fonts_ms":1.75,"t_document_ms":5.26,"open_ms":0.93,"t_loaded_ms":16.91,"t_first_draw_ms":21.04,"t_first_frame_ms":44.20,"t_editable_ms":44.20,"rss_mb":24.40,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.02,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":15.67,"t_first_redraw_ms":15.61,"t_fonts_ms":5.34,"fonts_ms":1.89,"t_document_ms":5.10,"open_ms":0.75,"t_loaded_ms":14.80,"t_first_draw_ms":17.61,"t_first_frame_ms":33.87,"t_editable_ms":33.87,"rss_mb":24.47,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.78,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":14.47,"t_first_redraw_ms":14.39,"t_fonts_ms":5.17,"fonts_ms":2.09,"t_document_ms":4.66,"open_ms":1.58,"t_loaded_ms":13.66,"t_first_draw_ms":16.97,"t_first_frame_ms":42.28,"t_editable_ms":42.28,"rss_mb":24.41,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.87,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":18.45,"t_first_redraw_ms":18.35,"t_fonts_ms":6.00,"fonts_ms":1.80,"t_document_ms":5.16,"open_ms":0.89,"t_loaded_ms":17.28,"t_first_draw_ms":21.46,"t_first_frame_ms":43.28,"t_editable_ms":43.28,"rss_mb":24.28,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":4.02,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":18.46,"t_first_redraw_ms":18.39,"t_fonts_ms":6.00,"fonts_ms":1.68,"t_document_ms":5.35,"open_ms":1.01,"t_loaded_ms":17.33,"t_first_draw_ms":21.55,"t_first_frame_ms":43.89,"t_editable_ms":43.89,"rss_mb":24.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
```

</details>
