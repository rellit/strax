# Startzeit: linux / software

> **Stand vor M18, Commit 4631425**, als Release-Build aus einem eigenen Arbeitsordner mit `--binary` gemessen. Vergleich: `results-linux-software-m18*.md`. Warmstarts in der Reihenfolge A-B-B-A (`m18-vorher`, `m18`, `m18-2`, `m18-vorher-2`), danach kalt `m18-vorher-kalt` und `m18-kalt`.

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m18-vorher`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| `t_main_ms` | Prozessstart → `main` | 3.6 | 4.1 | 2.8 | 4.2 | 3.6 |
| `settings_ms` | Dauer settings.toml lesen | 0.0 | 0.1 | 0.0 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 5.5 | 6.2 | 4.4 | 8.1 | 4.9 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 6.0 | 7.0 | 4.9 | 8.4 | 5.8 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 15.9 | 19.1 | 14.6 | 19.8 | 15.4 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 16.0 | 19.2 | 14.7 | 19.9 | 15.5 |
| `t_loaded_ms` | Dokument in der Oberfläche | 15.1 | 18.0 | 13.7 | 18.6 | 14.7 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 18.7 | 22.4 | 16.6 | 23.2 | 17.4 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 35.1 | 46.8 | 32.2 | 47.9 | 33.3 |
| `t_editable_ms` | editierbar | 35.1 | 46.8 | 32.2 | 47.9 | 33.3 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 2.2 | 2.5 | 1.7 | 4.4 | 1.8 |
| `open_ms` | Dauer Datei laden und dekodieren | 1.3 | 2.3 | 0.9 | 4.1 | 0.9 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.2 | 24.5 | 23.4 | 24.5 | 24.2 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 35.1 ms – erreicht; p95 46.8 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.63,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":15.52,"t_first_redraw_ms":15.45,"t_fonts_ms":5.81,"fonts_ms":1.82,"t_document_ms":4.93,"open_ms":0.91,"t_loaded_ms":14.73,"t_first_draw_ms":17.43,"t_first_frame_ms":33.27,"t_editable_ms":33.27,"rss_mb":24.22,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.02,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":15.07,"t_first_redraw_ms":15.02,"t_fonts_ms":5.85,"fonts_ms":2.42,"t_document_ms":5.11,"open_ms":1.68,"t_loaded_ms":14.24,"t_first_draw_ms":17.31,"t_first_frame_ms":33.46,"t_editable_ms":33.46,"rss_mb":24.21,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.19,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":17.51,"t_first_redraw_ms":17.43,"t_fonts_ms":5.61,"fonts_ms":2.03,"t_document_ms":5.86,"open_ms":2.30,"t_loaded_ms":16.20,"t_first_draw_ms":21.55,"t_first_frame_ms":45.14,"t_editable_ms":45.14,"rss_mb":24.23,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.62,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":15.90,"t_first_redraw_ms":15.85,"t_fonts_ms":6.05,"fonts_ms":2.14,"t_document_ms":5.65,"open_ms":1.56,"t_loaded_ms":15.04,"t_first_draw_ms":18.20,"t_first_frame_ms":34.28,"t_editable_ms":34.28,"rss_mb":24.47,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.97,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":18.74,"t_first_redraw_ms":18.68,"t_fonts_ms":6.50,"fonts_ms":2.18,"t_document_ms":6.23,"open_ms":1.84,"t_loaded_ms":17.96,"t_first_draw_ms":20.63,"t_first_frame_ms":36.08,"t_editable_ms":36.08,"rss_mb":24.17,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":4.24,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":18.00,"t_first_redraw_ms":17.93,"t_fonts_ms":7.02,"fonts_ms":2.33,"t_document_ms":5.92,"open_ms":1.21,"t_loaded_ms":16.99,"t_first_draw_ms":20.58,"t_first_frame_ms":40.22,"t_editable_ms":40.22,"rss_mb":24.05,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.60,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":17.22,"t_first_redraw_ms":17.13,"t_fonts_ms":6.36,"fonts_ms":2.38,"t_document_ms":5.16,"open_ms":1.18,"t_loaded_ms":15.94,"t_first_draw_ms":20.77,"t_first_frame_ms":44.17,"t_editable_ms":44.17,"rss_mb":24.26,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.34,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":14.68,"t_first_redraw_ms":14.60,"t_fonts_ms":6.04,"fonts_ms":2.31,"t_document_ms":5.88,"open_ms":2.15,"t_loaded_ms":13.76,"t_first_draw_ms":16.61,"t_first_frame_ms":32.22,"t_editable_ms":32.22,"rss_mb":24.19,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.78,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":16.06,"t_first_redraw_ms":16.00,"t_fonts_ms":4.90,"fonts_ms":1.74,"t_document_ms":4.42,"open_ms":1.23,"t_loaded_ms":15.07,"t_first_draw_ms":18.02,"t_first_frame_ms":35.60,"t_editable_ms":35.60,"rss_mb":24.51,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":4.12,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":18.00,"t_first_redraw_ms":17.95,"t_fonts_ms":6.51,"fonts_ms":1.97,"t_document_ms":5.56,"open_ms":1.04,"t_loaded_ms":17.21,"t_first_draw_ms":19.98,"t_first_frame_ms":34.97,"t_editable_ms":34.97,"rss_mb":24.47,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.04,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":15.03,"t_first_redraw_ms":14.98,"t_fonts_ms":5.62,"fonts_ms":2.21,"t_document_ms":4.54,"open_ms":1.15,"t_loaded_ms":14.25,"t_first_draw_ms":17.01,"t_first_frame_ms":32.22,"t_editable_ms":32.22,"rss_mb":23.41,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.30,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":15.51,"t_first_redraw_ms":15.46,"t_fonts_ms":6.16,"fonts_ms":2.51,"t_document_ms":5.62,"open_ms":1.90,"t_loaded_ms":14.71,"t_first_draw_ms":17.50,"t_first_frame_ms":35.08,"t_editable_ms":35.08,"rss_mb":24.20,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":4.00,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":19.87,"t_first_redraw_ms":19.78,"t_fonts_ms":6.65,"fonts_ms":2.19,"t_document_ms":5.64,"open_ms":1.17,"t_loaded_ms":18.62,"t_first_draw_ms":23.18,"t_first_frame_ms":47.86,"t_editable_ms":47.86,"rss_mb":24.32,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.84,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":15.77,"t_first_redraw_ms":15.69,"t_fonts_ms":5.28,"fonts_ms":2.10,"t_document_ms":4.41,"open_ms":1.25,"t_loaded_ms":14.85,"t_first_draw_ms":17.80,"t_first_frame_ms":33.79,"t_editable_ms":33.79,"rss_mb":24.09,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.77,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":18.59,"t_first_redraw_ms":18.52,"t_fonts_ms":6.05,"fonts_ms":1.91,"t_document_ms":5.73,"open_ms":1.50,"t_loaded_ms":17.45,"t_first_draw_ms":21.46,"t_first_frame_ms":43.98,"t_editable_ms":43.98,"rss_mb":24.17,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.85,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":15.68,"t_first_redraw_ms":15.61,"t_fonts_ms":5.97,"fonts_ms":1.76,"t_document_ms":5.33,"open_ms":1.04,"t_loaded_ms":14.69,"t_first_draw_ms":19.19,"t_first_frame_ms":35.12,"t_editable_ms":35.12,"rss_mb":24.16,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.95,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":15.31,"t_first_redraw_ms":15.25,"t_fonts_ms":5.42,"fonts_ms":2.17,"t_document_ms":5.01,"open_ms":1.77,"t_loaded_ms":14.44,"t_first_draw_ms":17.29,"t_first_frame_ms":33.70,"t_editable_ms":33.70,"rss_mb":24.17,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.64,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":19.18,"t_first_redraw_ms":19.10,"t_fonts_ms":8.36,"fonts_ms":4.44,"t_document_ms":8.08,"open_ms":4.11,"t_loaded_ms":17.94,"t_first_draw_ms":22.36,"t_first_frame_ms":46.78,"t_editable_ms":46.78,"rss_mb":24.08,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.93,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":14.77,"t_first_redraw_ms":14.69,"t_fonts_ms":5.19,"fonts_ms":1.98,"t_document_ms":4.51,"open_ms":1.26,"t_loaded_ms":13.71,"t_first_draw_ms":16.77,"t_first_frame_ms":33.35,"t_editable_ms":33.35,"rss_mb":23.39,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.85,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":18.45,"t_first_redraw_ms":18.37,"t_fonts_ms":6.10,"fonts_ms":1.85,"t_document_ms":5.39,"open_ms":1.11,"t_loaded_ms":17.27,"t_first_draw_ms":21.43,"t_first_frame_ms":45.46,"t_editable_ms":45.46,"rss_mb":24.13,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
```

</details>
