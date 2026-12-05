# Startzeit: linux / software

> **Stand vor M17, Commit b49395d**, als Release-Build aus einem eigenen Arbeitsordner mit `--binary` gemessen. Vergleich: `results-linux-software-m17*.md`. Warmstarts in der Reihenfolge A-B-B-A (`m17-vorher`, `m17`, `m17-2`, `m17-vorher-2`), danach kalt `m17-vorher-kalt` und `m17-kalt`.

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m17-vorher-2`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| `t_main_ms` | Prozessstart → `main` | 3.1 | 3.8 | 2.7 | 5.7 | 5.7 |
| `settings_ms` | Dauer settings.toml lesen | 0.0 | 0.1 | 0.0 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 4.8 | 5.8 | 4.2 | 7.2 | 7.2 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 5.4 | 6.0 | 4.7 | 8.4 | 8.4 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 14.8 | 18.4 | 12.7 | 18.6 | 18.6 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 14.8 | 18.4 | 12.8 | 18.6 | 18.6 |
| `t_loaded_ms` | Dokument in der Oberfläche | 14.1 | 17.1 | 12.1 | 17.2 | 17.1 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 16.9 | 21.3 | 14.7 | 21.4 | 20.9 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 35.1 | 44.3 | 29.6 | 45.0 | 44.1 |
| `t_editable_ms` | editierbar | 35.1 | 44.3 | 29.6 | 45.0 | 44.1 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.9 | 2.2 | 1.1 | 2.3 | 2.3 |
| `open_ms` | Dauer Datei laden und dekodieren | 1.4 | 1.8 | 0.9 | 1.8 | 1.2 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.4 | 24.6 | 23.6 | 24.6 | 24.6 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 35.1 ms – erreicht; p95 44.3 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":5.66,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":18.61,"t_first_redraw_ms":18.55,"t_fonts_ms":8.40,"fonts_ms":2.34,"t_document_ms":7.25,"open_ms":1.21,"t_loaded_ms":17.12,"t_first_draw_ms":20.89,"t_first_frame_ms":44.08,"t_editable_ms":44.08,"rss_mb":24.57,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.71,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":18.26,"t_first_redraw_ms":18.19,"t_fonts_ms":5.96,"fonts_ms":1.82,"t_document_ms":5.50,"open_ms":1.37,"t_loaded_ms":17.12,"t_first_draw_ms":21.38,"t_first_frame_ms":44.30,"t_editable_ms":44.30,"rss_mb":24.39,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.11,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":16.20,"t_first_redraw_ms":16.15,"t_fonts_ms":5.18,"fonts_ms":1.12,"t_document_ms":4.84,"open_ms":1.04,"t_loaded_ms":15.35,"t_first_draw_ms":18.05,"t_first_frame_ms":39.81,"t_editable_ms":39.81,"rss_mb":24.42,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.76,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":18.42,"t_first_redraw_ms":18.35,"t_fonts_ms":6.04,"fonts_ms":1.97,"t_document_ms":5.20,"open_ms":1.08,"t_loaded_ms":17.25,"t_first_draw_ms":21.34,"t_first_frame_ms":44.08,"t_editable_ms":44.08,"rss_mb":24.48,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.19,"settings_ms":0.09,"session_ms":0.00,"t_window_ms":16.92,"t_first_redraw_ms":16.84,"t_fonts_ms":5.67,"fonts_ms":2.01,"t_document_ms":4.76,"open_ms":1.10,"t_loaded_ms":15.84,"t_first_draw_ms":19.66,"t_first_frame_ms":40.67,"t_editable_ms":40.67,"rss_mb":24.44,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.68,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":14.98,"t_first_redraw_ms":14.93,"t_fonts_ms":5.73,"fonts_ms":1.73,"t_document_ms":4.97,"open_ms":0.91,"t_loaded_ms":14.23,"t_first_draw_ms":16.94,"t_first_frame_ms":33.13,"t_editable_ms":33.13,"rss_mb":24.34,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.03,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":13.84,"t_first_redraw_ms":13.79,"t_fonts_ms":5.51,"fonts_ms":2.12,"t_document_ms":4.66,"open_ms":1.27,"t_loaded_ms":12.85,"t_first_draw_ms":15.84,"t_first_frame_ms":31.34,"t_editable_ms":31.34,"rss_mb":24.34,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.64,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":17.24,"t_first_redraw_ms":17.16,"t_fonts_ms":5.90,"fonts_ms":1.91,"t_document_ms":5.84,"open_ms":1.81,"t_loaded_ms":16.17,"t_first_draw_ms":20.05,"t_first_frame_ms":42.08,"t_editable_ms":42.08,"rss_mb":24.33,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.54,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":14.43,"t_first_redraw_ms":14.38,"t_fonts_ms":5.83,"fonts_ms":1.88,"t_document_ms":5.48,"open_ms":1.52,"t_loaded_ms":13.65,"t_first_draw_ms":16.27,"t_first_frame_ms":31.50,"t_editable_ms":31.50,"rss_mb":24.41,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.76,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":13.47,"t_first_redraw_ms":13.42,"t_fonts_ms":4.94,"fonts_ms":1.88,"t_document_ms":4.56,"open_ms":1.45,"t_loaded_ms":12.69,"t_first_draw_ms":15.48,"t_first_frame_ms":30.83,"t_editable_ms":30.83,"rss_mb":23.62,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.74,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":12.79,"t_first_redraw_ms":12.74,"t_fonts_ms":4.72,"fonts_ms":1.71,"t_document_ms":4.82,"open_ms":1.80,"t_loaded_ms":12.05,"t_first_draw_ms":14.67,"t_first_frame_ms":29.56,"t_editable_ms":29.56,"rss_mb":24.56,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.38,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":16.03,"t_first_redraw_ms":15.98,"t_fonts_ms":5.38,"fonts_ms":1.68,"t_document_ms":5.15,"open_ms":1.44,"t_loaded_ms":15.08,"t_first_draw_ms":18.69,"t_first_frame_ms":38.07,"t_editable_ms":38.07,"rss_mb":24.41,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.33,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":17.82,"t_first_redraw_ms":17.72,"t_fonts_ms":6.00,"fonts_ms":2.24,"t_document_ms":5.23,"open_ms":1.47,"t_loaded_ms":16.61,"t_first_draw_ms":20.43,"t_first_frame_ms":41.22,"t_editable_ms":41.22,"rss_mb":24.42,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.91,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":14.28,"t_first_redraw_ms":14.23,"t_fonts_ms":5.32,"fonts_ms":2.10,"t_document_ms":4.62,"open_ms":1.37,"t_loaded_ms":13.49,"t_first_draw_ms":16.46,"t_first_frame_ms":32.31,"t_editable_ms":32.31,"rss_mb":24.50,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.81,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":14.06,"t_first_redraw_ms":14.00,"t_fonts_ms":5.11,"fonts_ms":1.92,"t_document_ms":4.37,"open_ms":1.14,"t_loaded_ms":13.27,"t_first_draw_ms":16.02,"t_first_frame_ms":45.00,"t_editable_ms":45.00,"rss_mb":24.39,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.87,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":14.66,"t_first_redraw_ms":14.60,"t_fonts_ms":5.27,"fonts_ms":1.97,"t_document_ms":4.32,"open_ms":1.18,"t_loaded_ms":13.87,"t_first_draw_ms":16.79,"t_first_frame_ms":33.69,"t_editable_ms":33.69,"rss_mb":24.37,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.82,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":13.15,"t_first_redraw_ms":13.10,"t_fonts_ms":5.34,"fonts_ms":2.20,"t_document_ms":4.80,"open_ms":1.66,"t_loaded_ms":12.35,"t_first_draw_ms":15.03,"t_first_frame_ms":29.99,"t_editable_ms":29.99,"rss_mb":24.36,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.57,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":16.33,"t_first_redraw_ms":16.27,"t_fonts_ms":5.79,"fonts_ms":1.89,"t_document_ms":5.32,"open_ms":1.41,"t_loaded_ms":15.32,"t_first_draw_ms":18.98,"t_first_frame_ms":36.51,"t_editable_ms":36.51,"rss_mb":24.56,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.74,"settings_ms":0.03,"session_ms":0.01,"t_window_ms":13.03,"t_first_redraw_ms":12.98,"t_fonts_ms":4.85,"fonts_ms":1.80,"t_document_ms":4.46,"open_ms":1.39,"t_loaded_ms":12.27,"t_first_draw_ms":14.96,"t_first_frame_ms":30.77,"t_editable_ms":30.77,"rss_mb":24.44,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.78,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":13.14,"t_first_redraw_ms":13.10,"t_fonts_ms":4.82,"fonts_ms":1.71,"t_document_ms":4.18,"open_ms":1.06,"t_loaded_ms":12.43,"t_first_draw_ms":15.12,"t_first_frame_ms":30.93,"t_editable_ms":30.93,"rss_mb":24.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
```

</details>
