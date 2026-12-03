# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 10 --file testdata/generated/scripts-latin.txt`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Datei | `testdata/generated/scripts-latin.txt` (102455 Bytes, 662 Zeilen) |
| Läufe | 10 |
| Programm | 10582264 Bytes, Commit b250f38 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.9 | 4.0 | 1.4 | 4.0 | 2.2 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.9 | 9.3 | 2.0 | 9.3 | 3.0 |
| `t_fonts_ms` | Schriftdatenbank fertig (eigener Thread) | 29.4 | 34.1 | 26.4 | 34.1 | 29.4 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 49.8 | 69.2 | 39.9 | 69.2 | 51.5 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 54.6 | 72.1 | 44.0 | 72.1 | 56.4 |
| `t_loaded_ms` | Dokument in der Oberfläche | 54.5 | 72.1 | 44.0 | 72.1 | 54.4 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 71.0 | 90.0 | 56.8 | 90.0 | 73.3 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 91.0 | 114.2 | 72.5 | 114.2 | 99.1 |
| `t_editable_ms` | editierbar | 91.0 | 114.2 | 72.5 | 114.2 | 99.1 |
| `fonts_ms` | Dauer Schriftsuche (Systemschriften einlesen) | 27.4 | 31.2 | 25.0 | 31.2 | 27.2 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.5 | 0.7 | 0.3 | 0.7 | 0.3 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.5 | 24.7 | 24.4 | 24.7 | 24.5 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 91.0 ms – erreicht; p95 114.2 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.18,"t_window_ms":56.38,"t_first_redraw_ms":51.54,"t_fonts_ms":29.45,"fonts_ms":27.16,"t_document_ms":2.99,"open_ms":0.35,"t_loaded_ms":54.42,"t_first_draw_ms":73.30,"t_first_frame_ms":99.10,"t_editable_ms":99.10,"rss_mb":24.46,"file_bytes":102455.00,"lines":662.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.99,"t_window_ms":50.57,"t_first_redraw_ms":47.04,"t_fonts_ms":28.18,"fonts_ms":26.08,"t_document_ms":2.93,"open_ms":0.53,"t_loaded_ms":50.57,"t_first_draw_ms":64.91,"t_first_frame_ms":84.83,"t_editable_ms":84.83,"rss_mb":24.45,"file_bytes":102455.00,"lines":662.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.68,"t_window_ms":54.50,"t_first_redraw_ms":48.45,"t_fonts_ms":31.62,"fonts_ms":29.81,"t_document_ms":2.47,"open_ms":0.66,"t_loaded_ms":54.50,"t_first_draw_ms":66.41,"t_first_frame_ms":88.43,"t_editable_ms":88.43,"rss_mb":24.66,"file_bytes":102455.00,"lines":662.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.12,"t_window_ms":44.50,"t_first_redraw_ms":41.71,"t_fonts_ms":28.83,"fonts_ms":26.27,"t_document_ms":3.43,"open_ms":0.44,"t_loaded_ms":44.50,"t_first_draw_ms":56.75,"t_first_frame_ms":72.49,"t_editable_ms":72.49,"rss_mb":24.65,"file_bytes":102455.00,"lines":662.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.65,"t_window_ms":56.09,"t_first_redraw_ms":52.21,"t_fonts_ms":29.27,"fonts_ms":27.52,"t_document_ms":2.27,"open_ms":0.35,"t_loaded_ms":56.09,"t_first_draw_ms":73.84,"t_first_frame_ms":92.16,"t_editable_ms":92.16,"rss_mb":24.52,"file_bytes":102455.00,"lines":662.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.87,"t_window_ms":72.08,"t_first_redraw_ms":69.20,"t_fonts_ms":29.25,"fonts_ms":27.26,"t_document_ms":2.82,"open_ms":0.53,"t_loaded_ms":72.08,"t_first_draw_ms":90.00,"t_first_frame_ms":114.25,"t_editable_ms":114.25,"rss_mb":24.45,"file_bytes":102455.00,"lines":662.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.37,"t_window_ms":44.02,"t_first_redraw_ms":39.91,"t_fonts_ms":26.44,"fonts_ms":24.98,"t_document_ms":1.98,"open_ms":0.34,"t_loaded_ms":44.02,"t_first_draw_ms":60.24,"t_first_frame_ms":84.66,"t_editable_ms":84.66,"rss_mb":24.39,"file_bytes":102455.00,"lines":662.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.15,"t_window_ms":68.49,"t_first_redraw_ms":64.63,"t_fonts_ms":33.75,"fonts_ms":31.22,"t_document_ms":3.77,"open_ms":0.53,"t_loaded_ms":68.49,"t_first_draw_ms":88.00,"t_first_frame_ms":105.60,"t_editable_ms":105.60,"rss_mb":24.49,"file_bytes":102455.00,"lines":662.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":4.05,"t_window_ms":54.68,"t_first_redraw_ms":50.84,"t_fonts_ms":34.11,"fonts_ms":29.96,"t_document_ms":9.28,"open_ms":0.53,"t_loaded_ms":54.68,"t_first_draw_ms":74.82,"t_first_frame_ms":97.20,"t_editable_ms":97.20,"rss_mb":24.48,"file_bytes":102455.00,"lines":662.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.80,"t_window_ms":53.02,"t_first_redraw_ms":48.66,"t_fonts_ms":31.21,"fonts_ms":29.30,"t_document_ms":2.50,"open_ms":0.52,"t_loaded_ms":51.90,"t_first_draw_ms":68.77,"t_first_frame_ms":89.81,"t_editable_ms":89.81,"rss_mb":24.50,"file_bytes":102455.00,"lines":662.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
```

</details>
