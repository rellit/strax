# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 10 --file testdata/generated/scripts-emoji.txt`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Datei | `testdata/generated/scripts-emoji.txt` (102439 Bytes, 1152 Zeilen) |
| Läufe | 10 |
| Programm | 10582264 Bytes, Commit b250f38 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.9 | 3.0 | 1.6 | 3.0 | 2.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.8 | 5.3 | 2.3 | 5.3 | 2.6 |
| `t_fonts_ms` | Schriftdatenbank fertig (eigener Thread) | 28.9 | 31.7 | 23.4 | 31.7 | 28.8 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 45.3 | 48.7 | 32.0 | 48.7 | 48.7 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 49.7 | 52.7 | 35.4 | 52.7 | 52.5 |
| `t_loaded_ms` | Dokument in der Oberfläche | 49.7 | 52.6 | 35.4 | 52.6 | 52.5 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 73.8 | 86.6 | 55.3 | 86.6 | 76.3 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 91.7 | 109.2 | 70.7 | 109.2 | 92.1 |
| `t_editable_ms` | editierbar | 91.7 | 109.2 | 70.7 | 109.2 | 92.1 |
| `fonts_ms` | Dauer Schriftsuche (Systemschriften einlesen) | 26.8 | 28.4 | 21.6 | 28.4 | 26.7 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.5 | 0.5 | 0.3 | 0.5 | 0.3 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 25.7 | 25.9 | 25.6 | 25.9 | 25.7 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 91.7 ms – erreicht; p95 109.2 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.97,"t_window_ms":52.49,"t_first_redraw_ms":48.72,"t_fonts_ms":28.81,"fonts_ms":26.73,"t_document_ms":2.58,"open_ms":0.34,"t_loaded_ms":52.49,"t_first_draw_ms":76.27,"t_first_frame_ms":92.12,"t_editable_ms":92.12,"rss_mb":25.71,"file_bytes":102439.00,"lines":1152.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.87,"t_window_ms":40.42,"t_first_redraw_ms":36.72,"t_fonts_ms":26.91,"fonts_ms":24.92,"t_document_ms":2.74,"open_ms":0.51,"t_loaded_ms":40.37,"t_first_draw_ms":59.07,"t_first_frame_ms":78.87,"t_editable_ms":78.87,"rss_mb":25.76,"file_bytes":102439.00,"lines":1152.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.62,"t_window_ms":35.37,"t_first_redraw_ms":31.96,"t_fonts_ms":23.35,"fonts_ms":21.64,"t_document_ms":2.27,"open_ms":0.38,"t_loaded_ms":35.37,"t_first_draw_ms":55.32,"t_first_frame_ms":70.66,"t_editable_ms":70.66,"rss_mb":25.77,"file_bytes":102439.00,"lines":1152.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.08,"t_window_ms":51.09,"t_first_redraw_ms":44.65,"t_fonts_ms":30.93,"fonts_ms":28.41,"t_document_ms":5.31,"open_ms":0.52,"t_loaded_ms":51.09,"t_first_draw_ms":74.26,"t_first_frame_ms":93.36,"t_editable_ms":93.36,"rss_mb":25.82,"file_bytes":102439.00,"lines":1152.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.83,"t_window_ms":48.40,"t_first_redraw_ms":43.81,"t_fonts_ms":29.69,"fonts_ms":27.73,"t_document_ms":2.76,"open_ms":0.52,"t_loaded_ms":47.78,"t_first_draw_ms":69.44,"t_first_frame_ms":91.30,"t_editable_ms":91.30,"rss_mb":25.88,"file_bytes":102439.00,"lines":1152.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.01,"t_window_ms":50.38,"t_first_redraw_ms":46.75,"t_fonts_ms":28.82,"fonts_ms":25.70,"t_document_ms":3.74,"open_ms":0.39,"t_loaded_ms":50.31,"t_first_draw_ms":73.33,"t_first_frame_ms":88.90,"t_editable_ms":88.90,"rss_mb":25.71,"file_bytes":102439.00,"lines":1152.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.89,"t_window_ms":50.21,"t_first_redraw_ms":46.55,"t_fonts_ms":28.63,"fonts_ms":26.63,"t_document_ms":2.82,"open_ms":0.53,"t_loaded_ms":50.21,"t_first_draw_ms":86.57,"t_first_frame_ms":109.21,"t_editable_ms":109.21,"rss_mb":25.76,"file_bytes":102439.00,"lines":1152.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.78,"t_window_ms":52.70,"t_first_redraw_ms":48.71,"t_fonts_ms":29.16,"fonts_ms":27.26,"t_document_ms":4.11,"open_ms":0.51,"t_loaded_ms":52.63,"t_first_draw_ms":77.22,"t_first_frame_ms":102.95,"t_editable_ms":102.95,"rss_mb":25.56,"file_bytes":102439.00,"lines":1152.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.56,"t_window_ms":49.19,"t_first_redraw_ms":45.99,"t_fonts_ms":31.74,"fonts_ms":27.13,"t_document_ms":5.12,"open_ms":0.52,"t_loaded_ms":49.19,"t_first_draw_ms":74.27,"t_first_frame_ms":93.05,"t_editable_ms":93.05,"rss_mb":25.69,"file_bytes":102439.00,"lines":1152.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.95,"t_window_ms":46.25,"t_first_redraw_ms":42.74,"t_fonts_ms":28.92,"fonts_ms":26.85,"t_document_ms":2.68,"open_ms":0.41,"t_loaded_ms":46.25,"t_first_draw_ms":59.18,"t_first_frame_ms":81.50,"t_editable_ms":81.50,"rss_mb":25.68,"file_bytes":102439.00,"lines":1152.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
```

</details>
