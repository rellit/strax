# Startzeit: linux / gpu

Erzeugt mit `cargo xtask bench-startup --renderer gpu --runs 20`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Datei | `testdata/generated/utf8-100k.txt` (102402 Bytes, 1475 Zeilen) |
| Läufe | 20 |
| Programm | 10582264 Bytes, Commit b250f38 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.5 | 1.6 | 1.5 | 1.7 | 1.6 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.1 | 2.3 | 2.1 | 2.5 | 2.1 |
| `t_fonts_ms` | Schriftdatenbank fertig (eigener Thread) | 23.0 | 23.4 | 22.6 | 24.4 | 22.9 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 64.8 | 67.9 | 63.0 | 79.9 | 79.9 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 66.6 | 69.5 | 64.7 | 82.9 | 82.9 |
| `t_loaded_ms` | Dokument in der Oberfläche | 66.6 | 69.5 | 64.7 | 82.9 | 82.9 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 204.0 | 206.7 | 198.4 | 219.1 | 219.1 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 217.6 | 221.7 | 215.0 | 231.3 | 231.3 |
| `t_editable_ms` | editierbar | 217.6 | 221.7 | 215.0 | 231.3 | 231.3 |
| `fonts_ms` | Dauer Schriftsuche (Systemschriften einlesen) | 21.3 | 21.7 | 20.9 | 22.7 | 21.3 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.3 | 0.3 | 0.3 | 0.5 | 0.3 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 167.2 | 167.7 | 166.6 | 167.9 | 166.9 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 217.6 ms – verfehlt; p95 221.7 ms – verfehlt. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.58,"t_window_ms":82.93,"t_first_redraw_ms":79.94,"t_fonts_ms":22.94,"fonts_ms":21.27,"t_document_ms":2.15,"open_ms":0.32,"t_loaded_ms":82.93,"t_first_draw_ms":219.13,"t_first_frame_ms":231.35,"t_editable_ms":231.35,"rss_mb":166.89,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.52,"t_window_ms":64.66,"t_first_redraw_ms":62.99,"t_fonts_ms":22.85,"fonts_ms":21.23,"t_document_ms":2.09,"open_ms":0.32,"t_loaded_ms":64.66,"t_first_draw_ms":202.64,"t_first_frame_ms":221.67,"t_editable_ms":221.67,"rss_mb":167.92,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.53,"t_window_ms":66.85,"t_first_redraw_ms":64.94,"t_fonts_ms":22.58,"fonts_ms":20.96,"t_document_ms":2.10,"open_ms":0.32,"t_loaded_ms":66.85,"t_first_draw_ms":203.85,"t_first_frame_ms":220.04,"t_editable_ms":220.04,"rss_mb":166.57,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.50,"t_window_ms":66.38,"t_first_redraw_ms":64.52,"t_fonts_ms":24.45,"fonts_ms":22.70,"t_document_ms":2.07,"open_ms":0.32,"t_loaded_ms":66.38,"t_first_draw_ms":204.06,"t_first_frame_ms":218.06,"t_editable_ms":218.06,"rss_mb":166.91,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.49,"t_window_ms":67.97,"t_first_redraw_ms":66.28,"t_fonts_ms":23.39,"fonts_ms":21.66,"t_document_ms":2.06,"open_ms":0.32,"t_loaded_ms":67.97,"t_first_draw_ms":204.61,"t_first_frame_ms":215.91,"t_editable_ms":215.91,"rss_mb":166.64,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.52,"t_window_ms":67.66,"t_first_redraw_ms":65.96,"t_fonts_ms":23.18,"fonts_ms":21.41,"t_document_ms":2.09,"open_ms":0.32,"t_loaded_ms":67.66,"t_first_draw_ms":205.72,"t_first_frame_ms":219.01,"t_editable_ms":219.01,"rss_mb":167.52,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.54,"t_window_ms":66.58,"t_first_redraw_ms":64.80,"t_fonts_ms":22.63,"fonts_ms":20.99,"t_document_ms":2.13,"open_ms":0.32,"t_loaded_ms":66.58,"t_first_draw_ms":203.45,"t_first_frame_ms":216.59,"t_editable_ms":216.59,"rss_mb":167.70,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.57,"t_window_ms":66.54,"t_first_redraw_ms":64.84,"t_fonts_ms":23.07,"fonts_ms":21.41,"t_document_ms":2.17,"open_ms":0.32,"t_loaded_ms":66.54,"t_first_draw_ms":203.03,"t_first_frame_ms":219.56,"t_editable_ms":219.56,"rss_mb":167.48,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.55,"t_window_ms":65.86,"t_first_redraw_ms":64.17,"t_fonts_ms":22.95,"fonts_ms":21.15,"t_document_ms":2.12,"open_ms":0.32,"t_loaded_ms":65.86,"t_first_draw_ms":198.40,"t_first_frame_ms":217.33,"t_editable_ms":217.33,"rss_mb":167.18,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.68,"t_window_ms":66.97,"t_first_redraw_ms":65.07,"t_fonts_ms":22.95,"fonts_ms":21.18,"t_document_ms":2.26,"open_ms":0.32,"t_loaded_ms":66.97,"t_first_draw_ms":204.42,"t_first_frame_ms":215.03,"t_editable_ms":215.03,"rss_mb":167.17,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.53,"t_window_ms":67.37,"t_first_redraw_ms":65.70,"t_fonts_ms":23.22,"fonts_ms":21.60,"t_document_ms":2.09,"open_ms":0.31,"t_loaded_ms":67.37,"t_first_draw_ms":203.57,"t_first_frame_ms":217.51,"t_editable_ms":217.51,"rss_mb":167.29,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.55,"t_window_ms":68.19,"t_first_redraw_ms":66.53,"t_fonts_ms":23.09,"fonts_ms":21.44,"t_document_ms":2.12,"open_ms":0.32,"t_loaded_ms":68.19,"t_first_draw_ms":204.97,"t_first_frame_ms":220.02,"t_editable_ms":220.02,"rss_mb":167.23,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.52,"t_window_ms":67.19,"t_first_redraw_ms":65.52,"t_fonts_ms":23.14,"fonts_ms":21.52,"t_document_ms":2.09,"open_ms":0.31,"t_loaded_ms":67.19,"t_first_draw_ms":205.22,"t_first_frame_ms":217.63,"t_editable_ms":217.63,"rss_mb":167.34,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.52,"t_window_ms":66.36,"t_first_redraw_ms":64.60,"t_fonts_ms":23.08,"fonts_ms":21.31,"t_document_ms":2.10,"open_ms":0.33,"t_loaded_ms":66.36,"t_first_draw_ms":200.73,"t_first_frame_ms":215.03,"t_editable_ms":215.03,"rss_mb":167.31,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.56,"t_window_ms":65.51,"t_first_redraw_ms":63.83,"t_fonts_ms":22.74,"fonts_ms":20.90,"t_document_ms":2.17,"open_ms":0.32,"t_loaded_ms":65.51,"t_first_draw_ms":202.39,"t_first_frame_ms":217.65,"t_editable_ms":217.65,"rss_mb":167.66,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.56,"t_window_ms":66.40,"t_first_redraw_ms":64.55,"t_fonts_ms":22.93,"fonts_ms":21.12,"t_document_ms":2.14,"open_ms":0.32,"t_loaded_ms":66.40,"t_first_draw_ms":202.31,"t_first_frame_ms":215.37,"t_editable_ms":215.37,"rss_mb":166.91,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.56,"t_window_ms":69.55,"t_first_redraw_ms":67.87,"t_fonts_ms":23.00,"fonts_ms":21.35,"t_document_ms":2.14,"open_ms":0.32,"t_loaded_ms":69.55,"t_first_draw_ms":205.18,"t_first_frame_ms":218.31,"t_editable_ms":218.31,"rss_mb":167.21,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.53,"t_window_ms":66.27,"t_first_redraw_ms":64.44,"t_fonts_ms":23.23,"fonts_ms":21.60,"t_document_ms":2.55,"open_ms":0.51,"t_loaded_ms":66.27,"t_first_draw_ms":206.68,"t_first_frame_ms":216.29,"t_editable_ms":216.29,"rss_mb":166.66,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.52,"t_window_ms":65.77,"t_first_redraw_ms":64.10,"t_fonts_ms":22.71,"fonts_ms":21.11,"t_document_ms":2.10,"open_ms":0.34,"t_loaded_ms":65.77,"t_first_draw_ms":202.45,"t_first_frame_ms":219.22,"t_editable_ms":219.22,"rss_mb":167.42,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.49,"t_window_ms":66.06,"t_first_redraw_ms":64.24,"t_fonts_ms":22.61,"fonts_ms":20.87,"t_document_ms":2.06,"open_ms":0.32,"t_loaded_ms":66.06,"t_first_draw_ms":205.77,"t_first_frame_ms":216.81,"t_editable_ms":216.81,"rss_mb":167.12,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
```

</details>
