# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 10 --file testdata/generated/scripts-cjk.txt`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-03 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über Wayland |
| Renderer | tiny-skia (angefordert: software) |
| wgpu-Backend | – |
| Adapter | – (Quelle: –) |
| Schrift | JetBrains Mono |
| t0-Quelle | harness |
| Datei | `testdata/generated/scripts-cjk.txt` (102443 Bytes, 1530 Zeilen) |
| Läufe | 10 |
| Programm | 10582264 Bytes, Commit b250f38 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.8 | 2.0 | 1.6 | 2.0 | 1.8 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.4 | 4.4 | 2.3 | 4.4 | 2.4 |
| `t_fonts_ms` | Schriftdatenbank fertig (eigener Thread) | 28.6 | 31.4 | 23.2 | 31.4 | 27.9 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 46.9 | 55.9 | 29.7 | 55.9 | 55.9 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 50.1 | 61.2 | 32.6 | 61.2 | 61.2 |
| `t_loaded_ms` | Dokument in der Oberfläche | 50.1 | 61.2 | 32.6 | 61.2 | 61.2 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 877.2 | 961.4 | 789.5 | 961.4 | 961.4 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 892.1 | 972.9 | 797.6 | 972.9 | 972.9 |
| `t_editable_ms` | editierbar | 892.1 | 972.9 | 797.6 | 972.9 | 972.9 |
| `fonts_ms` | Dauer Schriftsuche (Systemschriften einlesen) | 26.6 | 29.2 | 21.4 | 29.2 | 25.8 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.3 | 0.6 | 0.3 | 0.6 | 0.3 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 108.6 | 109.1 | 108.1 | 109.1 | 108.8 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 892.1 ms – verfehlt; p95 972.9 ms – verfehlt. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.80,"t_window_ms":61.23,"t_first_redraw_ms":55.85,"t_fonts_ms":27.86,"fonts_ms":25.81,"t_document_ms":2.40,"open_ms":0.34,"t_loaded_ms":61.16,"t_first_draw_ms":961.38,"t_first_frame_ms":972.93,"t_editable_ms":972.93,"rss_mb":108.83,"file_bytes":102443.00,"lines":1530.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.69,"t_window_ms":49.49,"t_first_redraw_ms":45.02,"t_fonts_ms":28.51,"fonts_ms":26.58,"t_document_ms":2.27,"open_ms":0.33,"t_loaded_ms":48.46,"t_first_draw_ms":914.80,"t_first_frame_ms":934.73,"t_editable_ms":934.73,"rss_mb":108.44,"file_bytes":102443.00,"lines":1530.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.01,"t_window_ms":49.47,"t_first_redraw_ms":46.55,"t_fonts_ms":28.66,"fonts_ms":26.54,"t_document_ms":4.03,"open_ms":0.50,"t_loaded_ms":49.46,"t_first_draw_ms":789.53,"t_first_frame_ms":797.65,"t_editable_ms":797.65,"rss_mb":108.68,"file_bytes":102443.00,"lines":1530.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.64,"t_window_ms":39.09,"t_first_redraw_ms":36.18,"t_fonts_ms":24.47,"fonts_ms":22.71,"t_document_ms":2.26,"open_ms":0.32,"t_loaded_ms":39.09,"t_first_draw_ms":840.33,"t_first_frame_ms":848.72,"t_editable_ms":848.72,"rss_mb":108.41,"file_bytes":102443.00,"lines":1530.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.63,"t_window_ms":32.56,"t_first_redraw_ms":29.72,"t_fonts_ms":23.17,"fonts_ms":21.45,"t_document_ms":2.28,"open_ms":0.39,"t_loaded_ms":32.56,"t_first_draw_ms":849.91,"t_first_frame_ms":862.60,"t_editable_ms":862.60,"rss_mb":108.98,"file_bytes":102443.00,"lines":1530.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.70,"t_window_ms":53.82,"t_first_redraw_ms":49.60,"t_fonts_ms":28.83,"fonts_ms":27.03,"t_document_ms":2.28,"open_ms":0.33,"t_loaded_ms":53.82,"t_first_draw_ms":881.15,"t_first_frame_ms":895.05,"t_editable_ms":895.05,"rss_mb":108.37,"file_bytes":102443.00,"lines":1530.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.02,"t_window_ms":52.13,"t_first_redraw_ms":48.31,"t_fonts_ms":29.75,"fonts_ms":27.60,"t_document_ms":4.06,"open_ms":0.50,"t_loaded_ms":52.13,"t_first_draw_ms":900.55,"t_first_frame_ms":912.13,"t_editable_ms":912.13,"rss_mb":108.12,"file_bytes":102443.00,"lines":1530.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.78,"t_window_ms":49.35,"t_first_redraw_ms":46.44,"t_fonts_ms":29.71,"fonts_ms":27.68,"t_document_ms":2.35,"open_ms":0.32,"t_loaded_ms":49.35,"t_first_draw_ms":873.26,"t_first_frame_ms":889.23,"t_editable_ms":889.23,"rss_mb":109.01,"file_bytes":102443.00,"lines":1530.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.03,"t_window_ms":53.58,"t_first_redraw_ms":50.01,"t_fonts_ms":31.39,"fonts_ms":29.24,"t_document_ms":4.40,"open_ms":0.56,"t_loaded_ms":53.53,"t_first_draw_ms":868.48,"t_first_frame_ms":880.64,"t_editable_ms":880.64,"rss_mb":109.06,"file_bytes":102443.00,"lines":1530.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.02,"t_window_ms":50.75,"t_first_redraw_ms":47.17,"t_fonts_ms":28.39,"fonts_ms":26.25,"t_document_ms":2.63,"open_ms":0.32,"t_loaded_ms":50.75,"t_first_draw_ms":887.13,"t_first_frame_ms":895.63,"t_editable_ms":895.63,"rss_mb":108.39,"file_bytes":102443.00,"lines":1530.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
```

</details>
