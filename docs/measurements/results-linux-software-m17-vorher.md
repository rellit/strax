# Startzeit: linux / software

> **Stand vor M17, Commit b49395d**, als Release-Build aus einem eigenen Arbeitsordner mit `--binary` gemessen. Vergleich: `results-linux-software-m17*.md`. Warmstarts in der Reihenfolge A-B-B-A (`m17-vorher`, `m17`, `m17-2`, `m17-vorher-2`), danach kalt `m17-vorher-kalt` und `m17-kalt`.

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m17-vorher`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| `t_main_ms` | Prozessstart → `main` | 3.4 | 3.8 | 2.8 | 4.1 | 3.6 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.0 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 5.1 | 5.7 | 4.2 | 6.0 | 5.0 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 5.8 | 6.3 | 4.7 | 6.8 | 6.3 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 15.6 | 17.7 | 13.1 | 18.9 | 17.7 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 15.7 | 17.8 | 13.1 | 18.9 | 17.8 |
| `t_loaded_ms` | Dokument in der Oberfläche | 14.9 | 16.9 | 12.2 | 17.7 | 16.6 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 17.8 | 20.3 | 15.1 | 21.8 | 19.8 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 34.8 | 40.9 | 31.8 | 44.0 | 35.5 |
| `t_editable_ms` | editierbar | 34.8 | 40.9 | 31.8 | 44.0 | 35.5 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 2.1 | 2.3 | 1.0 | 2.3 | 2.3 |
| `open_ms` | Dauer Datei laden und dekodieren | 1.3 | 1.6 | 0.6 | 1.8 | 1.0 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.5 | 24.6 | 23.6 | 24.7 | 24.5 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 34.8 ms – erreicht; p95 40.9 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.61,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":17.76,"t_first_redraw_ms":17.68,"t_fonts_ms":6.27,"fonts_ms":2.31,"t_document_ms":4.99,"open_ms":1.00,"t_loaded_ms":16.61,"t_first_draw_ms":19.75,"t_first_frame_ms":35.53,"t_editable_ms":35.53,"rss_mb":24.46,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.26,"settings_ms":0.09,"session_ms":0.00,"t_window_ms":14.95,"t_first_redraw_ms":14.90,"t_fonts_ms":5.80,"fonts_ms":2.16,"t_document_ms":4.99,"open_ms":1.33,"t_loaded_ms":14.15,"t_first_draw_ms":17.37,"t_first_frame_ms":34.09,"t_editable_ms":34.09,"rss_mb":24.46,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.60,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":17.57,"t_first_redraw_ms":17.49,"t_fonts_ms":5.98,"fonts_ms":2.04,"t_document_ms":5.41,"open_ms":1.45,"t_loaded_ms":16.45,"t_first_draw_ms":20.33,"t_first_frame_ms":37.21,"t_editable_ms":37.21,"rss_mb":24.43,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.69,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":18.93,"t_first_redraw_ms":18.85,"t_fonts_ms":6.22,"fonts_ms":2.14,"t_document_ms":5.36,"open_ms":1.26,"t_loaded_ms":17.73,"t_first_draw_ms":21.82,"t_first_frame_ms":44.01,"t_editable_ms":44.01,"rss_mb":24.32,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.21,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":17.36,"t_first_redraw_ms":17.27,"t_fonts_ms":5.78,"fonts_ms":2.18,"t_document_ms":5.11,"open_ms":1.51,"t_loaded_ms":16.35,"t_first_draw_ms":20.12,"t_first_frame_ms":39.40,"t_editable_ms":39.40,"rss_mb":24.57,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.00,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":14.12,"t_first_redraw_ms":14.07,"t_fonts_ms":5.04,"fonts_ms":1.74,"t_document_ms":4.43,"open_ms":1.12,"t_loaded_ms":13.25,"t_first_draw_ms":16.05,"t_first_frame_ms":34.77,"t_editable_ms":34.77,"rss_mb":24.28,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.31,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":15.41,"t_first_redraw_ms":15.36,"t_fonts_ms":5.84,"fonts_ms":2.18,"t_document_ms":5.15,"open_ms":1.49,"t_loaded_ms":14.59,"t_first_draw_ms":17.41,"t_first_frame_ms":34.40,"t_editable_ms":34.40,"rss_mb":24.47,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.94,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":14.04,"t_first_redraw_ms":13.99,"t_fonts_ms":5.04,"fonts_ms":1.81,"t_document_ms":4.43,"open_ms":1.17,"t_loaded_ms":13.24,"t_first_draw_ms":16.02,"t_first_frame_ms":31.82,"t_editable_ms":31.82,"rss_mb":24.66,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.73,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":17.19,"t_first_redraw_ms":17.14,"t_fonts_ms":6.02,"fonts_ms":1.93,"t_document_ms":5.46,"open_ms":1.35,"t_loaded_ms":16.37,"t_first_draw_ms":19.13,"t_first_frame_ms":34.68,"t_editable_ms":34.68,"rss_mb":24.62,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.32,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":15.93,"t_first_redraw_ms":15.88,"t_fonts_ms":5.93,"fonts_ms":2.24,"t_document_ms":5.13,"open_ms":1.40,"t_loaded_ms":15.18,"t_first_draw_ms":18.00,"t_first_frame_ms":36.64,"t_editable_ms":36.64,"rss_mb":24.45,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.84,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":15.41,"t_first_redraw_ms":15.36,"t_fonts_ms":4.72,"fonts_ms":1.54,"t_document_ms":4.60,"open_ms":0.64,"t_loaded_ms":14.60,"t_first_draw_ms":17.37,"t_first_frame_ms":36.07,"t_editable_ms":36.07,"rss_mb":24.36,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.46,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":14.81,"t_first_redraw_ms":14.72,"t_fonts_ms":5.72,"fonts_ms":1.87,"t_document_ms":5.41,"open_ms":1.56,"t_loaded_ms":13.80,"t_first_draw_ms":17.60,"t_first_frame_ms":38.82,"t_editable_ms":38.82,"rss_mb":24.44,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.83,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":13.13,"t_first_redraw_ms":13.08,"t_fonts_ms":4.87,"fonts_ms":1.70,"t_document_ms":4.24,"open_ms":1.08,"t_loaded_ms":12.17,"t_first_draw_ms":15.07,"t_first_frame_ms":31.75,"t_editable_ms":31.75,"rss_mb":24.49,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.80,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":14.11,"t_first_redraw_ms":14.03,"t_fonts_ms":4.88,"fonts_ms":0.98,"t_document_ms":4.15,"open_ms":1.08,"t_loaded_ms":12.93,"t_first_draw_ms":16.88,"t_first_frame_ms":32.80,"t_editable_ms":32.80,"rss_mb":24.44,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":4.06,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":17.71,"t_first_redraw_ms":17.66,"t_fonts_ms":6.75,"fonts_ms":2.26,"t_document_ms":5.69,"open_ms":1.15,"t_loaded_ms":16.85,"t_first_draw_ms":19.70,"t_first_frame_ms":35.57,"t_editable_ms":35.57,"rss_mb":24.50,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.62,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":17.65,"t_first_redraw_ms":17.59,"t_fonts_ms":6.27,"fonts_ms":2.22,"t_document_ms":5.71,"open_ms":1.65,"t_loaded_ms":16.81,"t_first_draw_ms":19.55,"t_first_frame_ms":34.85,"t_editable_ms":34.85,"rss_mb":23.62,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.61,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":17.05,"t_first_redraw_ms":16.98,"t_fonts_ms":6.13,"fonts_ms":2.15,"t_document_ms":5.46,"open_ms":1.49,"t_loaded_ms":15.99,"t_first_draw_ms":19.69,"t_first_frame_ms":40.92,"t_editable_ms":40.92,"rss_mb":23.67,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.78,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":16.07,"t_first_redraw_ms":16.02,"t_fonts_ms":6.35,"fonts_ms":2.12,"t_document_ms":6.01,"open_ms":1.80,"t_loaded_ms":15.23,"t_first_draw_ms":18.01,"t_first_frame_ms":32.69,"t_editable_ms":32.69,"rss_mb":24.52,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.62,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":14.79,"t_first_redraw_ms":14.75,"t_fonts_ms":5.75,"fonts_ms":1.77,"t_document_ms":4.80,"open_ms":0.81,"t_loaded_ms":14.04,"t_first_draw_ms":17.24,"t_first_frame_ms":32.50,"t_editable_ms":32.50,"rss_mb":24.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.84,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":14.76,"t_first_redraw_ms":14.70,"t_fonts_ms":5.17,"fonts_ms":1.47,"t_document_ms":4.57,"open_ms":0.95,"t_loaded_ms":13.54,"t_first_draw_ms":17.37,"t_first_frame_ms":34.46,"t_editable_ms":34.46,"rss_mb":24.36,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
```

</details>
