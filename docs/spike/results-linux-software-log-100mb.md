# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --file testdata/generated/log-100mb.log`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Datei | `testdata/generated/log-100mb.log` (104857644 Bytes, 1023828 Zeilen) |
| Läufe | 20 |
| Programm | 10582264 Bytes, Commit b250f38 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 2.0 | 2.7 | 1.6 | 3.1 | 3.1 |
| `t_document_ms` | Datei geladen (eigener Thread) | 258.7 | 270.3 | 204.0 | 272.6 | 263.1 |
| `t_fonts_ms` | Schriftdatenbank fertig (eigener Thread) | 31.2 | 37.4 | 24.7 | 41.1 | 31.3 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 50.7 | 58.7 | 37.1 | 60.3 | 47.0 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 54.6 | 62.9 | 39.8 | 63.9 | 50.1 |
| `t_loaded_ms` | Dokument in der Oberfläche | 259.1 | 270.4 | 204.0 | 272.6 | 263.1 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 260.6 | 271.5 | 205.2 | 274.4 | 264.4 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 278.4 | 291.4 | 225.7 | 301.0 | 291.4 |
| `t_editable_ms` | editierbar | 278.4 | 291.4 | 225.7 | 301.0 | 291.4 |
| `fonts_ms` | Dauer Schriftsuche (Systemschriften einlesen) | 28.5 | 35.3 | 23.0 | 39.0 | 27.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 255.7 | 267.9 | 202.0 | 269.5 | 259.6 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 138.2 | 138.3 | 137.9 | 138.4 | 138.2 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 278.4 ms – verfehlt; p95 291.4 ms – verfehlt. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.08,"t_window_ms":50.08,"t_first_redraw_ms":47.00,"t_fonts_ms":31.28,"fonts_ms":27.85,"t_document_ms":263.06,"open_ms":259.63,"t_loaded_ms":263.11,"t_first_draw_ms":264.37,"t_first_frame_ms":291.38,"t_editable_ms":291.38,"rss_mb":138.17,"file_bytes":104857644.00,"lines":1023828.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.96,"t_window_ms":50.80,"t_first_redraw_ms":47.24,"t_fonts_ms":28.82,"fonts_ms":26.75,"t_document_ms":259.64,"open_ms":257.40,"t_loaded_ms":259.71,"t_first_draw_ms":261.21,"t_first_frame_ms":274.82,"t_editable_ms":274.82,"rss_mb":138.18,"file_bytes":104857644.00,"lines":1023828.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.80,"t_window_ms":45.08,"t_first_redraw_ms":41.03,"t_fonts_ms":29.08,"fonts_ms":26.92,"t_document_ms":225.89,"open_ms":223.72,"t_loaded_ms":225.93,"t_first_draw_ms":227.16,"t_first_frame_ms":301.03,"t_editable_ms":301.03,"rss_mb":137.88,"file_bytes":104857644.00,"lines":1023828.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.11,"t_window_ms":63.91,"t_first_redraw_ms":60.26,"t_fonts_ms":33.80,"fonts_ms":31.56,"t_document_ms":254.45,"open_ms":251.74,"t_loaded_ms":254.49,"t_first_draw_ms":255.67,"t_first_frame_ms":265.85,"t_editable_ms":265.85,"rss_mb":138.32,"file_bytes":104857644.00,"lines":1023828.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.55,"t_window_ms":51.68,"t_first_redraw_ms":47.62,"t_fonts_ms":31.24,"fonts_ms":29.46,"t_document_ms":259.50,"open_ms":257.71,"t_loaded_ms":259.54,"t_first_draw_ms":260.74,"t_first_frame_ms":279.19,"t_editable_ms":279.19,"rss_mb":138.02,"file_bytes":104857644.00,"lines":1023828.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.61,"t_window_ms":56.54,"t_first_redraw_ms":52.95,"t_fonts_ms":29.45,"fonts_ms":27.74,"t_document_ms":264.52,"open_ms":262.61,"t_loaded_ms":264.57,"t_first_draw_ms":266.39,"t_first_frame_ms":289.81,"t_editable_ms":289.81,"rss_mb":138.10,"file_bytes":104857644.00,"lines":1023828.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.01,"t_window_ms":54.74,"t_first_redraw_ms":51.18,"t_fonts_ms":29.88,"fonts_ms":27.75,"t_document_ms":263.47,"open_ms":261.06,"t_loaded_ms":263.53,"t_first_draw_ms":265.30,"t_first_frame_ms":281.36,"t_editable_ms":281.36,"rss_mb":138.24,"file_bytes":104857644.00,"lines":1023828.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.00,"t_window_ms":56.29,"t_first_redraw_ms":50.84,"t_fonts_ms":32.85,"fonts_ms":29.98,"t_document_ms":240.72,"open_ms":237.03,"t_loaded_ms":240.76,"t_first_draw_ms":241.96,"t_first_frame_ms":271.93,"t_editable_ms":271.93,"rss_mb":138.23,"file_bytes":104857644.00,"lines":1023828.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.07,"t_window_ms":44.35,"t_first_redraw_ms":41.59,"t_fonts_ms":34.19,"fonts_ms":31.65,"t_document_ms":249.55,"open_ms":246.99,"t_loaded_ms":249.76,"t_first_draw_ms":251.28,"t_first_frame_ms":273.24,"t_editable_ms":273.24,"rss_mb":138.14,"file_bytes":104857644.00,"lines":1023828.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.68,"t_window_ms":57.24,"t_first_redraw_ms":53.39,"t_fonts_ms":34.66,"fonts_ms":32.86,"t_document_ms":255.66,"open_ms":253.69,"t_loaded_ms":255.72,"t_first_draw_ms":257.44,"t_first_frame_ms":277.51,"t_editable_ms":277.51,"rss_mb":138.16,"file_bytes":104857644.00,"lines":1023828.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.02,"t_window_ms":62.90,"t_first_redraw_ms":58.67,"t_fonts_ms":41.11,"fonts_ms":38.98,"t_document_ms":257.93,"open_ms":254.08,"t_loaded_ms":258.65,"t_first_draw_ms":260.37,"t_first_frame_ms":275.97,"t_editable_ms":275.97,"rss_mb":137.89,"file_bytes":104857644.00,"lines":1023828.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.73,"t_window_ms":56.01,"t_first_redraw_ms":52.17,"t_fonts_ms":30.90,"fonts_ms":28.06,"t_document_ms":272.58,"open_ms":269.49,"t_loaded_ms":272.63,"t_first_draw_ms":274.38,"t_first_frame_ms":285.63,"t_editable_ms":285.63,"rss_mb":137.97,"file_bytes":104857644.00,"lines":1023828.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.65,"t_window_ms":39.82,"t_first_redraw_ms":37.11,"t_fonts_ms":24.74,"fonts_ms":23.00,"t_document_ms":203.96,"open_ms":202.04,"t_loaded_ms":204.00,"t_first_draw_ms":205.22,"t_first_frame_ms":225.70,"t_editable_ms":225.70,"rss_mb":138.30,"file_bytes":104857644.00,"lines":1023828.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.59,"t_window_ms":41.95,"t_first_redraw_ms":38.46,"t_fonts_ms":27.08,"fonts_ms":25.19,"t_document_ms":245.20,"open_ms":243.31,"t_loaded_ms":245.25,"t_first_draw_ms":246.98,"t_first_frame_ms":264.75,"t_editable_ms":264.75,"rss_mb":138.25,"file_bytes":104857644.00,"lines":1023828.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.12,"t_window_ms":62.16,"t_first_redraw_ms":57.37,"t_fonts_ms":35.13,"fonts_ms":32.89,"t_document_ms":261.27,"open_ms":258.87,"t_loaded_ms":261.32,"t_first_draw_ms":262.93,"t_first_frame_ms":284.53,"t_editable_ms":284.53,"rss_mb":138.21,"file_bytes":104857644.00,"lines":1023828.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.99,"t_window_ms":61.89,"t_first_redraw_ms":58.44,"t_fonts_ms":37.43,"fonts_ms":35.28,"t_document_ms":250.94,"open_ms":248.82,"t_loaded_ms":251.02,"t_first_draw_ms":252.77,"t_first_frame_ms":271.08,"t_editable_ms":271.08,"rss_mb":138.14,"file_bytes":104857644.00,"lines":1023828.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.95,"t_window_ms":54.46,"t_first_redraw_ms":50.49,"t_fonts_ms":30.42,"fonts_ms":28.36,"t_document_ms":270.31,"open_ms":267.95,"t_loaded_ms":270.35,"t_first_draw_ms":271.54,"t_first_frame_ms":288.60,"t_editable_ms":288.60,"rss_mb":138.16,"file_bytes":104857644.00,"lines":1023828.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.08,"t_window_ms":49.79,"t_first_redraw_ms":46.02,"t_fonts_ms":31.14,"fonts_ms":28.65,"t_document_ms":260.67,"open_ms":258.09,"t_loaded_ms":260.72,"t_first_draw_ms":261.92,"t_first_frame_ms":282.76,"t_editable_ms":282.76,"rss_mb":138.11,"file_bytes":104857644.00,"lines":1023828.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.76,"t_window_ms":60.84,"t_first_redraw_ms":56.85,"t_fonts_ms":35.46,"fonts_ms":33.60,"t_document_ms":266.76,"open_ms":264.71,"t_loaded_ms":268.12,"t_first_draw_ms":269.90,"t_first_frame_ms":288.41,"t_editable_ms":288.41,"rss_mb":138.31,"file_bytes":104857644.00,"lines":1023828.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.61,"t_window_ms":51.19,"t_first_redraw_ms":48.32,"t_fonts_ms":28.51,"fonts_ms":26.76,"t_document_ms":251.89,"open_ms":249.97,"t_loaded_ms":251.94,"t_first_draw_ms":253.33,"t_first_frame_ms":272.86,"t_editable_ms":272.86,"rss_mb":138.41,"file_bytes":104857644.00,"lines":1023828.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
```

</details>
