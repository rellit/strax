# Startzeit: linux / gpu

Erzeugt mit `cargo xtask bench-startup --renderer gpu --runs 20 --file testdata/generated/log-100k.log --label vulkan-gl` mit `WGPU_BACKEND=vulkan,gl`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-03 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über Wayland |
| Renderer | wgpu (angefordert: gpu) |
| wgpu-Backend | vulkan (erlaubt: `WGPU_BACKEND=vulkan,gl`) |
| Adapter | AMD Radeon RX 480 Graphics (RADV POLARIS10) (Quelle: probe) |
| Schrift | JetBrains Mono |
| t0-Quelle | harness |
| Datei | `testdata/generated/log-100k.log` (102433 Bytes, 996 Zeilen) |
| Läufe | 20 |
| Programm | 10582264 Bytes, Commit b250f38 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.8 | 3.3 | 1.5 | 4.9 | 2.1 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.6 | 4.5 | 2.0 | 6.0 | 4.5 |
| `t_fonts_ms` | Schriftdatenbank fertig (eigener Thread) | 29.7 | 32.7 | 22.6 | 33.5 | 31.5 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 130.0 | 157.7 | 93.7 | 160.6 | 129.3 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 131.8 | 159.8 | 95.9 | 163.3 | 131.1 |
| `t_loaded_ms` | Dokument in der Oberfläche | 131.8 | 159.8 | 95.9 | 163.2 | 131.1 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 145.4 | 176.3 | 107.8 | 181.7 | 141.6 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 168.8 | 205.4 | 123.9 | 206.7 | 174.2 |
| `t_editable_ms` | editierbar | 168.8 | 205.4 | 123.9 | 206.7 | 174.2 |
| `fonts_ms` | Dauer Schriftsuche (Systemschriften einlesen) | 27.3 | 29.6 | 21.0 | 30.5 | 29.0 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.3 | 0.4 | 0.2 | 0.4 | 0.4 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 108.4 | 108.5 | 108.2 | 108.6 | 108.2 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 168.8 ms – verfehlt; p95 205.4 ms – verfehlt. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":2.07,"t_window_ms":131.08,"t_first_redraw_ms":129.35,"t_fonts_ms":31.49,"fonts_ms":29.00,"t_document_ms":4.45,"open_ms":0.36,"t_loaded_ms":131.08,"t_first_draw_ms":141.55,"t_first_frame_ms":174.24,"t_editable_ms":174.24,"rss_mb":108.25,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":2.06,"t_window_ms":152.80,"t_first_redraw_ms":150.81,"t_fonts_ms":30.54,"fonts_ms":28.06,"t_document_ms":3.17,"open_ms":0.39,"t_loaded_ms":152.80,"t_first_draw_ms":169.47,"t_first_frame_ms":205.36,"t_editable_ms":205.36,"rss_mb":108.33,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.86,"t_window_ms":125.24,"t_first_redraw_ms":123.56,"t_fonts_ms":29.51,"fonts_ms":27.27,"t_document_ms":4.02,"open_ms":0.35,"t_loaded_ms":125.24,"t_first_draw_ms":136.25,"t_first_frame_ms":169.93,"t_editable_ms":169.93,"rss_mb":108.41,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":2.05,"t_window_ms":159.83,"t_first_redraw_ms":157.65,"t_fonts_ms":32.74,"fonts_ms":30.53,"t_document_ms":4.27,"open_ms":0.35,"t_loaded_ms":159.83,"t_first_draw_ms":176.27,"t_first_frame_ms":203.69,"t_editable_ms":203.69,"rss_mb":108.41,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.61,"t_window_ms":98.12,"t_first_redraw_ms":96.42,"t_fonts_ms":22.99,"fonts_ms":21.28,"t_document_ms":2.15,"open_ms":0.25,"t_loaded_ms":98.12,"t_first_draw_ms":107.76,"t_first_frame_ms":123.88,"t_editable_ms":123.88,"rss_mb":108.34,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.53,"t_window_ms":95.91,"t_first_redraw_ms":93.73,"t_fonts_ms":22.65,"fonts_ms":21.03,"t_document_ms":2.04,"open_ms":0.24,"t_loaded_ms":95.91,"t_first_draw_ms":115.14,"t_first_frame_ms":145.02,"t_editable_ms":145.02,"rss_mb":108.20,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":3.30,"t_window_ms":139.96,"t_first_redraw_ms":137.64,"t_fonts_ms":29.97,"fonts_ms":26.35,"t_document_ms":3.94,"open_ms":0.32,"t_loaded_ms":139.84,"t_first_draw_ms":161.62,"t_first_frame_ms":182.78,"t_editable_ms":182.78,"rss_mb":108.37,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":2.29,"t_window_ms":104.20,"t_first_redraw_ms":102.50,"t_fonts_ms":29.35,"fonts_ms":26.96,"t_document_ms":2.82,"open_ms":0.25,"t_loaded_ms":104.20,"t_first_draw_ms":115.07,"t_first_frame_ms":137.49,"t_editable_ms":137.49,"rss_mb":108.30,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.62,"t_window_ms":146.67,"t_first_redraw_ms":144.95,"t_fonts_ms":31.18,"fonts_ms":29.47,"t_document_ms":2.85,"open_ms":0.36,"t_loaded_ms":146.67,"t_first_draw_ms":158.31,"t_first_frame_ms":177.06,"t_editable_ms":177.06,"rss_mb":108.40,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.99,"t_window_ms":138.73,"t_first_redraw_ms":136.64,"t_fonts_ms":31.75,"fonts_ms":29.64,"t_document_ms":2.78,"open_ms":0.36,"t_loaded_ms":138.68,"t_first_draw_ms":156.80,"t_first_frame_ms":173.26,"t_editable_ms":173.26,"rss_mb":108.34,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.58,"t_window_ms":132.50,"t_first_redraw_ms":130.72,"t_fonts_ms":30.70,"fonts_ms":29.02,"t_document_ms":1.99,"open_ms":0.29,"t_loaded_ms":132.50,"t_first_draw_ms":145.46,"t_first_frame_ms":158.40,"t_editable_ms":158.40,"rss_mb":108.21,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.70,"t_window_ms":150.16,"t_first_redraw_ms":147.95,"t_fonts_ms":31.03,"fonts_ms":29.23,"t_document_ms":2.23,"open_ms":0.25,"t_loaded_ms":150.16,"t_first_draw_ms":163.54,"t_first_frame_ms":175.95,"t_editable_ms":175.95,"rss_mb":108.50,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.57,"t_window_ms":130.20,"t_first_redraw_ms":127.79,"t_fonts_ms":28.53,"fonts_ms":26.87,"t_document_ms":2.08,"open_ms":0.24,"t_loaded_ms":130.20,"t_first_draw_ms":145.41,"t_first_frame_ms":158.07,"t_editable_ms":158.07,"rss_mb":108.33,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.61,"t_window_ms":131.03,"t_first_redraw_ms":128.74,"t_fonts_ms":28.76,"fonts_ms":27.03,"t_document_ms":2.31,"open_ms":0.37,"t_loaded_ms":130.95,"t_first_draw_ms":141.73,"t_first_frame_ms":167.73,"t_editable_ms":167.73,"rss_mb":108.40,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.65,"t_window_ms":133.54,"t_first_redraw_ms":131.26,"t_fonts_ms":30.61,"fonts_ms":28.65,"t_document_ms":2.24,"open_ms":0.28,"t_loaded_ms":133.54,"t_first_draw_ms":145.93,"t_first_frame_ms":157.21,"t_editable_ms":157.21,"rss_mb":108.37,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.91,"t_window_ms":124.09,"t_first_redraw_ms":122.46,"t_fonts_ms":29.40,"fonts_ms":27.37,"t_document_ms":4.08,"open_ms":0.35,"t_loaded_ms":124.09,"t_first_draw_ms":133.14,"t_first_frame_ms":159.63,"t_editable_ms":159.63,"rss_mb":108.49,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":4.87,"t_window_ms":163.29,"t_first_redraw_ms":160.61,"t_fonts_ms":33.46,"fonts_ms":27.80,"t_document_ms":5.96,"open_ms":0.31,"t_loaded_ms":163.24,"t_first_draw_ms":181.70,"t_first_frame_ms":206.72,"t_editable_ms":206.72,"rss_mb":108.36,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.84,"t_window_ms":124.91,"t_first_redraw_ms":123.21,"t_fonts_ms":29.02,"fonts_ms":26.93,"t_document_ms":2.34,"open_ms":0.24,"t_loaded_ms":124.91,"t_first_draw_ms":134.83,"t_first_frame_ms":159.62,"t_editable_ms":159.62,"rss_mb":108.47,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.66,"t_window_ms":133.60,"t_first_redraw_ms":131.85,"t_fonts_ms":28.86,"fonts_ms":27.08,"t_document_ms":2.43,"open_ms":0.35,"t_loaded_ms":133.60,"t_first_draw_ms":149.36,"t_first_frame_ms":170.17,"t_editable_ms":170.17,"rss_mb":108.60,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.74,"t_window_ms":119.23,"t_first_redraw_ms":117.07,"t_fonts_ms":27.75,"fonts_ms":25.77,"t_document_ms":2.24,"open_ms":0.26,"t_loaded_ms":119.23,"t_first_draw_ms":132.15,"t_first_frame_ms":160.65,"t_editable_ms":160.65,"rss_mb":108.35,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
```

</details>
