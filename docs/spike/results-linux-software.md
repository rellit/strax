# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Datei | `testdata/generated/utf8-100k.txt` (102402 Bytes, 1475 Zeilen) |
| Läufe | 20 |
| Programm | 10582264 Bytes, Commit b250f38 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.5 | 2.0 | 1.5 | 2.1 | 1.6 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.1 | 3.0 | 2.1 | 4.3 | 2.2 |
| `t_fonts_ms` | Schriftdatenbank fertig (eigener Thread) | 23.0 | 35.4 | 22.4 | 391.0 | 391.0 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 29.9 | 53.4 | 28.3 | 58.4 | 32.8 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 32.8 | 57.2 | 31.1 | 63.4 | 35.8 |
| `t_loaded_ms` | Dokument in der Oberfläche | 32.8 | 63.4 | 31.1 | 391.1 | 391.1 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 171.3 | 266.6 | 162.1 | 520.7 | 520.7 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 191.9 | 285.4 | 174.3 | 533.6 | 533.6 |
| `t_editable_ms` | editierbar | 191.9 | 285.4 | 174.3 | 533.6 | 533.6 |
| `fonts_ms` | Dauer Schriftsuche (Systemschriften einlesen) | 21.3 | 33.2 | 20.8 | 389.3 | 389.3 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.3 | 0.5 | 0.3 | 0.7 | 0.3 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 109.4 | 109.6 | 109.0 | 109.6 | 109.3 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 191.9 ms – verfehlt; p95 285.4 ms – verfehlt. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.60,"t_window_ms":35.80,"t_first_redraw_ms":32.83,"t_fonts_ms":390.99,"fonts_ms":389.30,"t_document_ms":2.18,"open_ms":0.33,"t_loaded_ms":391.07,"t_first_draw_ms":520.74,"t_first_frame_ms":533.62,"t_editable_ms":533.62,"rss_mb":109.28,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.53,"t_window_ms":33.51,"t_first_redraw_ms":30.69,"t_fonts_ms":23.19,"fonts_ms":21.56,"t_document_ms":2.11,"open_ms":0.32,"t_loaded_ms":33.51,"t_first_draw_ms":170.93,"t_first_frame_ms":193.60,"t_editable_ms":193.60,"rss_mb":109.43,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.62,"t_window_ms":32.40,"t_first_redraw_ms":29.62,"t_fonts_ms":22.65,"fonts_ms":20.93,"t_document_ms":2.19,"open_ms":0.31,"t_loaded_ms":32.40,"t_first_draw_ms":164.85,"t_first_frame_ms":186.02,"t_editable_ms":186.02,"rss_mb":109.01,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.53,"t_window_ms":32.50,"t_first_redraw_ms":29.76,"t_fonts_ms":22.92,"fonts_ms":21.30,"t_document_ms":2.10,"open_ms":0.33,"t_loaded_ms":32.50,"t_first_draw_ms":171.08,"t_first_frame_ms":194.32,"t_editable_ms":194.32,"rss_mb":109.14,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.51,"t_window_ms":32.14,"t_first_redraw_ms":29.28,"t_fonts_ms":22.47,"fonts_ms":20.87,"t_document_ms":2.09,"open_ms":0.32,"t_loaded_ms":32.13,"t_first_draw_ms":172.02,"t_first_frame_ms":187.32,"t_editable_ms":187.32,"rss_mb":109.47,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.57,"t_window_ms":33.89,"t_first_redraw_ms":31.06,"t_fonts_ms":22.59,"fonts_ms":20.91,"t_document_ms":2.15,"open_ms":0.32,"t_loaded_ms":33.89,"t_first_draw_ms":178.59,"t_first_frame_ms":190.28,"t_editable_ms":190.28,"rss_mb":109.61,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.52,"t_window_ms":32.16,"t_first_redraw_ms":29.41,"t_fonts_ms":22.90,"fonts_ms":21.13,"t_document_ms":2.10,"open_ms":0.32,"t_loaded_ms":32.16,"t_first_draw_ms":169.27,"t_first_frame_ms":188.23,"t_editable_ms":188.23,"rss_mb":109.61,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.53,"t_window_ms":33.77,"t_first_redraw_ms":30.99,"t_fonts_ms":23.71,"fonts_ms":21.94,"t_document_ms":2.10,"open_ms":0.33,"t_loaded_ms":33.76,"t_first_draw_ms":172.69,"t_first_frame_ms":186.03,"t_editable_ms":186.03,"rss_mb":109.50,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.71,"t_window_ms":53.27,"t_first_redraw_ms":49.20,"t_fonts_ms":29.06,"fonts_ms":27.23,"t_document_ms":2.59,"open_ms":0.48,"t_loaded_ms":52.92,"t_first_draw_ms":244.75,"t_first_frame_ms":273.57,"t_editable_ms":273.57,"rss_mb":109.49,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.66,"t_window_ms":57.16,"t_first_redraw_ms":53.37,"t_fonts_ms":30.42,"fonts_ms":28.68,"t_document_ms":2.23,"open_ms":0.32,"t_loaded_ms":56.57,"t_first_draw_ms":219.50,"t_first_frame_ms":235.53,"t_editable_ms":235.53,"rss_mb":109.40,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.07,"t_window_ms":53.67,"t_first_redraw_ms":49.76,"t_fonts_ms":29.09,"fonts_ms":26.13,"t_document_ms":2.95,"open_ms":0.73,"t_loaded_ms":53.67,"t_first_draw_ms":228.56,"t_first_frame_ms":256.99,"t_editable_ms":256.99,"rss_mb":109.44,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.55,"t_window_ms":37.56,"t_first_redraw_ms":34.79,"t_fonts_ms":28.45,"fonts_ms":26.65,"t_document_ms":2.12,"open_ms":0.32,"t_loaded_ms":37.56,"t_first_draw_ms":191.56,"t_first_frame_ms":220.70,"t_editable_ms":220.70,"rss_mb":109.11,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.05,"t_window_ms":63.43,"t_first_redraw_ms":58.41,"t_fonts_ms":35.37,"fonts_ms":33.21,"t_document_ms":4.34,"open_ms":0.48,"t_loaded_ms":63.43,"t_first_draw_ms":266.57,"t_first_frame_ms":285.44,"t_editable_ms":285.44,"rss_mb":109.26,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.54,"t_window_ms":32.70,"t_first_redraw_ms":29.45,"t_fonts_ms":23.00,"fonts_ms":21.21,"t_document_ms":2.11,"open_ms":0.32,"t_loaded_ms":32.70,"t_first_draw_ms":171.53,"t_first_frame_ms":195.80,"t_editable_ms":195.80,"rss_mb":109.36,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.54,"t_window_ms":32.31,"t_first_redraw_ms":29.53,"t_fonts_ms":22.40,"fonts_ms":20.77,"t_document_ms":2.11,"open_ms":0.31,"t_loaded_ms":32.31,"t_first_draw_ms":167.99,"t_first_frame_ms":189.22,"t_editable_ms":189.22,"rss_mb":109.54,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.55,"t_window_ms":31.10,"t_first_redraw_ms":28.26,"t_fonts_ms":22.99,"fonts_ms":21.34,"t_document_ms":2.12,"open_ms":0.31,"t_loaded_ms":31.10,"t_first_draw_ms":166.81,"t_first_frame_ms":185.16,"t_editable_ms":185.16,"rss_mb":109.17,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.53,"t_window_ms":32.94,"t_first_redraw_ms":30.03,"t_fonts_ms":22.42,"fonts_ms":20.80,"t_document_ms":2.10,"open_ms":0.32,"t_loaded_ms":32.94,"t_first_draw_ms":168.96,"t_first_frame_ms":191.00,"t_editable_ms":191.00,"rss_mb":109.52,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.52,"t_window_ms":32.42,"t_first_redraw_ms":29.57,"t_fonts_ms":22.36,"fonts_ms":20.75,"t_document_ms":2.10,"open_ms":0.33,"t_loaded_ms":32.42,"t_first_draw_ms":163.62,"t_first_frame_ms":185.78,"t_editable_ms":185.78,"rss_mb":109.29,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.50,"t_window_ms":32.63,"t_first_redraw_ms":29.86,"t_fonts_ms":22.39,"fonts_ms":20.79,"t_document_ms":2.07,"open_ms":0.31,"t_loaded_ms":32.63,"t_first_draw_ms":169.16,"t_first_frame_ms":192.79,"t_editable_ms":192.79,"rss_mb":109.20,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.51,"t_window_ms":31.71,"t_first_redraw_ms":28.91,"t_fonts_ms":22.65,"fonts_ms":20.90,"t_document_ms":2.08,"open_ms":0.33,"t_loaded_ms":31.71,"t_first_draw_ms":162.09,"t_first_frame_ms":174.34,"t_editable_ms":174.34,"rss_mb":109.02,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
```

</details>
