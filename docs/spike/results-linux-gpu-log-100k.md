# Startzeit: linux / gpu

Erzeugt mit `cargo xtask bench-startup --renderer gpu --runs 20 --file testdata/generated/log-100k.log`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-03 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über Wayland |
| Renderer | wgpu (angefordert: gpu) |
| wgpu-Backend | vulkan |
| Adapter | AMD Radeon RX 480 Graphics (RADV POLARIS10) (Quelle: probe) |
| Schrift | JetBrains Mono |
| t0-Quelle | harness |
| Datei | `testdata/generated/log-100k.log` (102433 Bytes, 996 Zeilen) |
| Läufe | 20 |
| Programm | 10582264 Bytes, Commit b250f38 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.5 | 2.0 | 1.5 | 4.8 | 1.5 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.0 | 2.8 | 2.0 | 5.9 | 2.0 |
| `t_fonts_ms` | Schriftdatenbank fertig (eigener Thread) | 22.9 | 30.9 | 22.2 | 31.8 | 22.8 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 64.7 | 101.7 | 63.6 | 111.4 | 64.0 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 66.5 | 105.7 | 65.3 | 114.2 | 65.8 |
| `t_loaded_ms` | Dokument in der Oberfläche | 66.5 | 103.8 | 65.3 | 114.1 | 65.8 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 76.3 | 126.6 | 74.5 | 146.6 | 75.5 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 88.6 | 149.1 | 83.3 | 162.1 | 83.3 |
| `t_editable_ms` | editierbar | 88.6 | 149.1 | 83.3 | 162.1 | 83.3 |
| `fonts_ms` | Dauer Schriftsuche (Systemschriften einlesen) | 21.2 | 26.4 | 20.5 | 30.1 | 21.2 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.2 | 0.4 | 0.2 | 0.4 | 0.2 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 82.1 | 82.2 | 81.9 | 82.2 | 82.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 88.6 ms – erreicht; p95 149.1 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.54,"t_window_ms":65.78,"t_first_redraw_ms":64.04,"t_fonts_ms":22.80,"fonts_ms":21.17,"t_document_ms":2.02,"open_ms":0.24,"t_loaded_ms":65.78,"t_first_draw_ms":75.46,"t_first_frame_ms":83.27,"t_editable_ms":83.27,"rss_mb":82.01,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.51,"t_window_ms":66.62,"t_first_redraw_ms":64.66,"t_fonts_ms":23.57,"fonts_ms":21.96,"t_document_ms":2.02,"open_ms":0.25,"t_loaded_ms":66.62,"t_first_draw_ms":76.49,"t_first_frame_ms":90.30,"t_editable_ms":90.30,"rss_mb":82.08,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.51,"t_window_ms":66.75,"t_first_redraw_ms":65.08,"t_fonts_ms":22.69,"fonts_ms":20.94,"t_document_ms":2.00,"open_ms":0.25,"t_loaded_ms":66.75,"t_first_draw_ms":76.09,"t_first_frame_ms":84.47,"t_editable_ms":84.47,"rss_mb":82.07,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.52,"t_window_ms":66.36,"t_first_redraw_ms":64.56,"t_fonts_ms":22.60,"fonts_ms":20.99,"t_document_ms":2.03,"open_ms":0.25,"t_loaded_ms":66.36,"t_first_draw_ms":75.72,"t_first_frame_ms":91.04,"t_editable_ms":91.04,"rss_mb":81.99,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.58,"t_window_ms":65.88,"t_first_redraw_ms":64.16,"t_fonts_ms":22.50,"fonts_ms":20.83,"t_document_ms":2.01,"open_ms":0.31,"t_loaded_ms":65.88,"t_first_draw_ms":75.63,"t_first_frame_ms":98.55,"t_editable_ms":98.55,"rss_mb":81.96,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.53,"t_window_ms":66.47,"t_first_redraw_ms":64.78,"t_fonts_ms":23.51,"fonts_ms":21.88,"t_document_ms":2.03,"open_ms":0.24,"t_loaded_ms":66.47,"t_first_draw_ms":75.92,"t_first_frame_ms":89.01,"t_editable_ms":89.01,"rss_mb":81.97,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.55,"t_window_ms":66.30,"t_first_redraw_ms":64.58,"t_fonts_ms":22.75,"fonts_ms":21.11,"t_document_ms":2.07,"open_ms":0.25,"t_loaded_ms":66.30,"t_first_draw_ms":75.95,"t_first_frame_ms":85.45,"t_editable_ms":85.45,"rss_mb":82.15,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.53,"t_window_ms":66.24,"t_first_redraw_ms":64.31,"t_fonts_ms":23.14,"fonts_ms":21.36,"t_document_ms":2.16,"open_ms":0.37,"t_loaded_ms":66.24,"t_first_draw_ms":76.78,"t_first_frame_ms":86.11,"t_editable_ms":86.11,"rss_mb":81.98,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.59,"t_window_ms":65.30,"t_first_redraw_ms":63.58,"t_fonts_ms":22.88,"fonts_ms":21.18,"t_document_ms":1.99,"open_ms":0.28,"t_loaded_ms":65.30,"t_first_draw_ms":77.12,"t_first_frame_ms":86.34,"t_editable_ms":86.34,"rss_mb":82.10,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.52,"t_window_ms":66.46,"t_first_redraw_ms":64.72,"t_fonts_ms":22.37,"fonts_ms":20.61,"t_document_ms":2.01,"open_ms":0.25,"t_loaded_ms":66.46,"t_first_draw_ms":76.61,"t_first_frame_ms":86.88,"t_editable_ms":86.88,"rss_mb":82.13,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.51,"t_window_ms":67.73,"t_first_redraw_ms":66.03,"t_fonts_ms":23.72,"fonts_ms":21.97,"t_document_ms":1.99,"open_ms":0.24,"t_loaded_ms":67.73,"t_first_draw_ms":77.25,"t_first_frame_ms":87.89,"t_editable_ms":87.89,"rss_mb":82.18,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.56,"t_window_ms":66.47,"t_first_redraw_ms":64.70,"t_fonts_ms":22.94,"fonts_ms":21.27,"t_document_ms":2.12,"open_ms":0.24,"t_loaded_ms":66.47,"t_first_draw_ms":75.98,"t_first_frame_ms":88.09,"t_editable_ms":88.09,"rss_mb":81.96,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.55,"t_window_ms":66.66,"t_first_redraw_ms":64.99,"t_fonts_ms":23.02,"fonts_ms":21.38,"t_document_ms":2.06,"open_ms":0.25,"t_loaded_ms":66.66,"t_first_draw_ms":76.06,"t_first_frame_ms":89.24,"t_editable_ms":89.24,"rss_mb":82.07,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.52,"t_window_ms":65.72,"t_first_redraw_ms":64.01,"t_fonts_ms":22.84,"fonts_ms":21.09,"t_document_ms":2.00,"open_ms":0.24,"t_loaded_ms":65.72,"t_first_draw_ms":75.67,"t_first_frame_ms":89.99,"t_editable_ms":89.99,"rss_mb":82.02,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.58,"t_window_ms":65.38,"t_first_redraw_ms":63.69,"t_fonts_ms":22.19,"fonts_ms":20.53,"t_document_ms":2.08,"open_ms":0.24,"t_loaded_ms":65.38,"t_first_draw_ms":74.55,"t_first_frame_ms":85.50,"t_editable_ms":85.50,"rss_mb":82.06,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.47,"t_window_ms":66.44,"t_first_redraw_ms":64.53,"t_fonts_ms":23.98,"fonts_ms":22.41,"t_document_ms":2.01,"open_ms":0.28,"t_loaded_ms":66.44,"t_first_draw_ms":77.16,"t_first_frame_ms":86.21,"t_editable_ms":86.21,"rss_mb":81.92,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.53,"t_window_ms":86.44,"t_first_redraw_ms":81.75,"t_fonts_ms":22.55,"fonts_ms":20.91,"t_document_ms":2.04,"open_ms":0.24,"t_loaded_ms":83.80,"t_first_draw_ms":97.85,"t_first_frame_ms":111.30,"t_editable_ms":111.30,"rss_mb":81.98,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.98,"t_window_ms":114.15,"t_first_redraw_ms":111.42,"t_fonts_ms":28.47,"fonts_ms":26.37,"t_document_ms":2.77,"open_ms":0.36,"t_loaded_ms":114.09,"t_first_draw_ms":146.57,"t_first_frame_ms":162.10,"t_editable_ms":162.10,"rss_mb":82.07,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":4.84,"t_window_ms":95.42,"t_first_redraw_ms":93.20,"t_fonts_ms":30.90,"fonts_ms":25.65,"t_document_ms":5.89,"open_ms":0.32,"t_loaded_ms":95.36,"t_first_draw_ms":112.70,"t_first_frame_ms":139.73,"t_editable_ms":139.73,"rss_mb":82.06,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.67,"t_window_ms":105.71,"t_first_redraw_ms":101.68,"t_fonts_ms":31.82,"fonts_ms":30.06,"t_document_ms":2.23,"open_ms":0.30,"t_loaded_ms":103.79,"t_first_draw_ms":126.60,"t_first_frame_ms":149.11,"t_editable_ms":149.11,"rss_mb":82.05,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
```

</details>
