# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 10 --file testdata/generated/scripts-greek-cyrillic.txt`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Datei | `testdata/generated/scripts-greek-cyrillic.txt` (102480 Bytes, 841 Zeilen) |
| Läufe | 10 |
| Programm | 10582264 Bytes, Commit b250f38 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 2.0 | 4.4 | 1.5 | 4.4 | 4.4 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.9 | 5.4 | 2.1 | 5.4 | 5.4 |
| `t_fonts_ms` | Schriftdatenbank fertig (eigener Thread) | 29.7 | 31.6 | 23.2 | 31.6 | 31.2 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 46.9 | 53.7 | 30.0 | 53.7 | 45.5 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 51.2 | 57.6 | 32.8 | 57.6 | 49.3 |
| `t_loaded_ms` | Dokument in der Oberfläche | 50.4 | 56.9 | 32.8 | 56.9 | 49.3 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 66.0 | 82.9 | 43.7 | 82.9 | 71.4 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 92.1 | 103.4 | 69.3 | 103.4 | 94.9 |
| `t_editable_ms` | editierbar | 92.1 | 103.4 | 69.3 | 103.4 | 94.9 |
| `fonts_ms` | Dauer Schriftsuche (Systemschriften einlesen) | 26.8 | 29.5 | 21.4 | 29.5 | 26.6 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.4 | 0.6 | 0.3 | 0.6 | 0.5 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.1 | 24.3 | 23.8 | 24.3 | 24.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 92.1 ms – erreicht; p95 103.4 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":4.44,"t_window_ms":49.34,"t_first_redraw_ms":45.51,"t_fonts_ms":31.18,"fonts_ms":26.61,"t_document_ms":5.42,"open_ms":0.46,"t_loaded_ms":49.34,"t_first_draw_ms":71.44,"t_first_frame_ms":94.87,"t_editable_ms":94.87,"rss_mb":24.04,"file_bytes":102480.00,"lines":841.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.56,"t_window_ms":50.63,"t_first_redraw_ms":45.97,"t_fonts_ms":30.68,"fonts_ms":28.87,"t_document_ms":2.14,"open_ms":0.33,"t_loaded_ms":49.88,"t_first_draw_ms":55.83,"t_first_frame_ms":70.17,"t_editable_ms":70.17,"rss_mb":24.25,"file_bytes":102480.00,"lines":841.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.97,"t_window_ms":52.88,"t_first_redraw_ms":48.96,"t_fonts_ms":31.60,"fonts_ms":29.53,"t_document_ms":2.91,"open_ms":0.55,"t_loaded_ms":52.36,"t_first_draw_ms":66.78,"t_first_frame_ms":94.37,"t_editable_ms":94.37,"rss_mb":23.97,"file_bytes":102480.00,"lines":841.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.59,"t_window_ms":55.72,"t_first_redraw_ms":52.88,"t_fonts_ms":28.64,"fonts_ms":26.94,"t_document_ms":2.30,"open_ms":0.40,"t_loaded_ms":55.72,"t_first_draw_ms":71.36,"t_first_frame_ms":92.98,"t_editable_ms":92.98,"rss_mb":23.77,"file_bytes":102480.00,"lines":841.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.04,"t_window_ms":53.58,"t_first_redraw_ms":49.77,"t_fonts_ms":28.25,"fonts_ms":25.78,"t_document_ms":2.96,"open_ms":0.45,"t_loaded_ms":53.58,"t_first_draw_ms":58.51,"t_first_frame_ms":74.25,"t_editable_ms":74.25,"rss_mb":24.11,"file_bytes":102480.00,"lines":841.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.02,"t_window_ms":51.40,"t_first_redraw_ms":46.41,"t_fonts_ms":27.71,"fonts_ms":25.55,"t_document_ms":2.90,"open_ms":0.46,"t_loaded_ms":49.54,"t_first_draw_ms":65.32,"t_first_frame_ms":93.28,"t_editable_ms":93.28,"rss_mb":24.27,"file_bytes":102480.00,"lines":841.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.33,"t_window_ms":51.01,"t_first_redraw_ms":47.38,"t_fonts_ms":31.24,"fonts_ms":28.80,"t_document_ms":3.01,"open_ms":0.38,"t_loaded_ms":51.01,"t_first_draw_ms":68.43,"t_first_frame_ms":91.12,"t_editable_ms":91.12,"rss_mb":23.77,"file_bytes":102480.00,"lines":841.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.81,"t_window_ms":57.61,"t_first_redraw_ms":53.68,"t_fonts_ms":30.68,"fonts_ms":28.61,"t_document_ms":2.40,"open_ms":0.33,"t_loaded_ms":56.86,"t_first_draw_ms":82.87,"t_first_frame_ms":103.37,"t_editable_ms":103.37,"rss_mb":24.10,"file_bytes":102480.00,"lines":841.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.54,"t_window_ms":32.75,"t_first_redraw_ms":29.98,"t_fonts_ms":23.19,"fonts_ms":21.40,"t_document_ms":2.12,"open_ms":0.32,"t_loaded_ms":32.75,"t_first_draw_ms":43.72,"t_first_frame_ms":69.29,"t_editable_ms":69.29,"rss_mb":24.12,"file_bytes":102480.00,"lines":841.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.05,"t_window_ms":45.91,"t_first_redraw_ms":42.35,"t_fonts_ms":28.62,"fonts_ms":26.15,"t_document_ms":3.53,"open_ms":0.49,"t_loaded_ms":45.91,"t_first_draw_ms":59.50,"t_first_frame_ms":86.16,"t_editable_ms":86.16,"rss_mb":23.98,"file_bytes":102480.00,"lines":841.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
```

</details>
