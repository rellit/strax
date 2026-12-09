# Startzeit: linux / software

> **Stand vor M18, Commit 4631425**, als Release-Build aus einem eigenen Arbeitsordner mit `--binary` gemessen. Vergleich: `results-linux-software-m18*.md`. Warmstarts in der Reihenfolge A-B-B-A (`m18-vorher`, `m18`, `m18-2`, `m18-vorher-2`), danach kalt `m18-vorher-kalt` und `m18-kalt`.

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m18-vorher-2`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| `t_main_ms` | Prozessstart → `main` | 3.6 | 5.2 | 2.8 | 5.2 | 3.5 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.0 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 5.2 | 7.0 | 4.5 | 8.0 | 5.1 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 6.0 | 8.0 | 4.8 | 8.1 | 5.8 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 17.5 | 21.3 | 14.3 | 22.7 | 17.6 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 17.5 | 21.4 | 14.3 | 22.8 | 17.7 |
| `t_loaded_ms` | Dokument in der Oberfläche | 16.1 | 20.5 | 13.4 | 21.7 | 16.5 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 19.9 | 23.4 | 16.2 | 27.0 | 20.9 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 36.9 | 45.9 | 32.6 | 54.2 | 43.6 |
| `t_editable_ms` | editierbar | 36.9 | 45.9 | 32.6 | 54.2 | 43.6 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 2.0 | 2.7 | 1.1 | 3.2 | 1.8 |
| `open_ms` | Dauer Datei laden und dekodieren | 1.3 | 2.0 | 0.9 | 2.3 | 1.2 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.2 | 24.4 | 23.3 | 24.4 | 24.4 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 36.9 ms – erreicht; p95 45.9 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.53,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":17.74,"t_first_redraw_ms":17.65,"t_fonts_ms":5.75,"fonts_ms":1.81,"t_document_ms":5.13,"open_ms":1.20,"t_loaded_ms":16.50,"t_first_draw_ms":20.95,"t_first_frame_ms":43.65,"t_editable_ms":43.65,"rss_mb":24.36,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.74,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":18.82,"t_first_redraw_ms":18.75,"t_fonts_ms":5.91,"fonts_ms":1.81,"t_document_ms":5.31,"open_ms":1.12,"t_loaded_ms":17.67,"t_first_draw_ms":21.85,"t_first_frame_ms":45.94,"t_editable_ms":45.94,"rss_mb":24.07,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":4.28,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":17.75,"t_first_redraw_ms":17.68,"t_fonts_ms":7.98,"fonts_ms":1.14,"t_document_ms":5.66,"open_ms":0.91,"t_loaded_ms":15.76,"t_first_draw_ms":20.63,"t_first_frame_ms":35.84,"t_editable_ms":35.84,"rss_mb":23.42,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.85,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":15.17,"t_first_redraw_ms":15.11,"t_fonts_ms":4.79,"fonts_ms":1.62,"t_document_ms":4.47,"open_ms":1.29,"t_loaded_ms":14.15,"t_first_draw_ms":17.84,"t_first_frame_ms":37.44,"t_editable_ms":37.44,"rss_mb":24.19,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.78,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":15.89,"t_first_redraw_ms":15.80,"t_fonts_ms":5.87,"fonts_ms":2.71,"t_document_ms":5.43,"open_ms":2.29,"t_loaded_ms":14.80,"t_first_draw_ms":18.32,"t_first_frame_ms":36.55,"t_editable_ms":36.55,"rss_mb":24.30,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.08,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":15.85,"t_first_redraw_ms":15.79,"t_fonts_ms":5.50,"fonts_ms":2.04,"t_document_ms":4.96,"open_ms":1.53,"t_loaded_ms":14.97,"t_first_draw_ms":18.08,"t_first_frame_ms":35.69,"t_editable_ms":35.69,"rss_mb":24.31,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.05,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":14.54,"t_first_redraw_ms":14.49,"t_fonts_ms":5.29,"fonts_ms":1.90,"t_document_ms":4.61,"open_ms":1.23,"t_loaded_ms":13.76,"t_first_draw_ms":16.52,"t_first_frame_ms":32.56,"t_editable_ms":32.56,"rss_mb":24.05,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.74,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":17.99,"t_first_redraw_ms":17.91,"t_fonts_ms":6.13,"fonts_ms":1.97,"t_document_ms":5.78,"open_ms":1.65,"t_loaded_ms":16.83,"t_first_draw_ms":21.00,"t_first_frame_ms":45.00,"t_editable_ms":45.00,"rss_mb":24.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":5.23,"settings_ms":0.12,"session_ms":0.00,"t_window_ms":22.80,"t_first_redraw_ms":22.72,"t_fonts_ms":8.08,"fonts_ms":2.40,"t_document_ms":7.02,"open_ms":1.31,"t_loaded_ms":21.73,"t_first_draw_ms":27.01,"t_first_frame_ms":54.20,"t_editable_ms":54.20,"rss_mb":24.27,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":5.15,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":21.37,"t_first_redraw_ms":21.31,"t_fonts_ms":7.64,"fonts_ms":2.12,"t_document_ms":6.74,"open_ms":1.09,"t_loaded_ms":20.47,"t_first_draw_ms":23.39,"t_first_frame_ms":39.68,"t_editable_ms":39.68,"rss_mb":24.20,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.97,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":14.80,"t_first_redraw_ms":14.75,"t_fonts_ms":5.06,"fonts_ms":1.71,"t_document_ms":4.65,"open_ms":1.30,"t_loaded_ms":13.96,"t_first_draw_ms":16.68,"t_first_frame_ms":36.20,"t_editable_ms":36.20,"rss_mb":24.34,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.84,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":14.54,"t_first_redraw_ms":14.48,"t_fonts_ms":5.29,"fonts_ms":2.11,"t_document_ms":4.82,"open_ms":1.55,"t_loaded_ms":13.53,"t_first_draw_ms":16.73,"t_first_frame_ms":33.84,"t_editable_ms":33.84,"rss_mb":23.34,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":4.31,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":17.85,"t_first_redraw_ms":17.80,"t_fonts_ms":7.97,"fonts_ms":3.18,"t_document_ms":7.99,"open_ms":1.73,"t_loaded_ms":16.84,"t_first_draw_ms":19.90,"t_first_frame_ms":37.23,"t_editable_ms":37.23,"rss_mb":24.29,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.65,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":17.34,"t_first_redraw_ms":17.28,"t_fonts_ms":5.72,"fonts_ms":1.67,"t_document_ms":5.05,"open_ms":0.97,"t_loaded_ms":16.49,"t_first_draw_ms":19.89,"t_first_frame_ms":35.78,"t_editable_ms":35.78,"rss_mb":23.40,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.80,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":18.67,"t_first_redraw_ms":18.58,"t_fonts_ms":6.36,"fonts_ms":2.13,"t_document_ms":5.54,"open_ms":1.27,"t_loaded_ms":17.30,"t_first_draw_ms":21.62,"t_first_frame_ms":44.03,"t_editable_ms":44.03,"rss_mb":24.21,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":4.00,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":19.44,"t_first_redraw_ms":19.36,"t_fonts_ms":6.83,"fonts_ms":2.47,"t_document_ms":6.37,"open_ms":2.01,"t_loaded_ms":18.32,"t_first_draw_ms":22.58,"t_first_frame_ms":45.61,"t_editable_ms":45.61,"rss_mb":24.25,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.21,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":14.31,"t_first_redraw_ms":14.26,"t_fonts_ms":6.31,"fonts_ms":1.98,"t_document_ms":4.87,"open_ms":1.31,"t_loaded_ms":13.43,"t_first_draw_ms":16.24,"t_first_frame_ms":35.11,"t_editable_ms":35.11,"rss_mb":24.12,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.53,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":18.86,"t_first_redraw_ms":18.79,"t_fonts_ms":6.17,"fonts_ms":2.20,"t_document_ms":4.93,"open_ms":0.97,"t_loaded_ms":17.69,"t_first_draw_ms":21.79,"t_first_frame_ms":44.23,"t_editable_ms":44.23,"rss_mb":24.13,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.87,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":16.41,"t_first_redraw_ms":16.36,"t_fonts_ms":6.48,"fonts_ms":2.20,"t_document_ms":5.38,"open_ms":1.09,"t_loaded_ms":15.61,"t_first_draw_ms":18.41,"t_first_frame_ms":33.83,"t_editable_ms":33.83,"rss_mb":24.14,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.03,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":15.37,"t_first_redraw_ms":15.30,"t_fonts_ms":5.06,"fonts_ms":1.14,"t_document_ms":4.90,"open_ms":1.00,"t_loaded_ms":14.54,"t_first_draw_ms":17.36,"t_first_frame_ms":34.23,"t_editable_ms":34.23,"rss_mb":24.35,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"DejaVu Sans","os":"linux","version":"0.1.0"}
```

</details>
