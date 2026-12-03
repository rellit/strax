# Startzeit: linux / gpu

Erzeugt mit `cargo xtask bench-startup --renderer gpu --runs 20 --file testdata/generated/log-100k.log --label nur-editorschrift` mit `FONTCONFIG_FILE=testdata/generated/editor-font.conf`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| `t_main_ms` | Prozessstart → `main` | 1.6 | 3.7 | 1.4 | 4.5 | 1.6 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.1 | 5.0 | 1.8 | 5.7 | 2.1 |
| `t_fonts_ms` | Schriftdatenbank fertig (eigener Thread) | 1.8 | 4.8 | 1.6 | 5.3 | 1.9 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 57.8 | 79.4 | 56.4 | 105.5 | 57.6 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 59.6 | 81.2 | 58.1 | 113.0 | 59.4 |
| `t_loaded_ms` | Dokument in der Oberfläche | 59.6 | 81.2 | 58.1 | 107.8 | 59.4 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 65.5 | 87.3 | 63.8 | 123.5 | 65.5 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 88.0 | 107.2 | 71.9 | 152.6 | 85.0 |
| `t_editable_ms` | editierbar | 88.0 | 107.2 | 71.9 | 152.6 | 85.0 |
| `fonts_ms` | Dauer Schriftsuche (Systemschriften einlesen) | 0.2 | 0.2 | 0.1 | 0.2 | 0.2 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.2 | 0.3 | 0.2 | 0.4 | 0.2 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 81.1 | 81.2 | 80.9 | 81.4 | 81.2 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 88.0 ms – erreicht; p95 107.2 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.56,"t_window_ms":59.44,"t_first_redraw_ms":57.63,"t_fonts_ms":1.85,"fonts_ms":0.18,"t_document_ms":2.07,"open_ms":0.24,"t_loaded_ms":59.44,"t_first_draw_ms":65.52,"t_first_frame_ms":84.99,"t_editable_ms":84.99,"rss_mb":81.21,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":4.49,"t_window_ms":112.97,"t_first_redraw_ms":105.54,"t_fonts_ms":4.76,"fonts_ms":0.17,"t_document_ms":5.04,"open_ms":0.26,"t_loaded_ms":107.78,"t_first_draw_ms":123.47,"t_first_frame_ms":152.59,"t_editable_ms":152.59,"rss_mb":81.17,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.56,"t_window_ms":60.99,"t_first_redraw_ms":59.20,"t_fonts_ms":1.85,"fonts_ms":0.19,"t_document_ms":2.09,"open_ms":0.25,"t_loaded_ms":60.98,"t_first_draw_ms":68.20,"t_first_frame_ms":90.54,"t_editable_ms":90.54,"rss_mb":81.06,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":3.67,"t_window_ms":81.20,"t_first_redraw_ms":79.44,"t_fonts_ms":5.28,"fonts_ms":0.21,"t_document_ms":5.72,"open_ms":0.40,"t_loaded_ms":81.20,"t_first_draw_ms":87.26,"t_first_frame_ms":107.24,"t_editable_ms":107.24,"rss_mb":80.93,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.57,"t_window_ms":59.43,"t_first_redraw_ms":57.75,"t_fonts_ms":1.81,"fonts_ms":0.15,"t_document_ms":2.08,"open_ms":0.25,"t_loaded_ms":59.43,"t_first_draw_ms":65.10,"t_first_frame_ms":87.00,"t_editable_ms":87.00,"rss_mb":81.13,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.54,"t_window_ms":58.90,"t_first_redraw_ms":57.22,"t_fonts_ms":1.94,"fonts_ms":0.14,"t_document_ms":2.06,"open_ms":0.27,"t_loaded_ms":58.90,"t_first_draw_ms":64.63,"t_first_frame_ms":87.64,"t_editable_ms":87.64,"rss_mb":81.25,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.36,"t_window_ms":59.90,"t_first_redraw_ms":58.22,"t_fonts_ms":1.59,"fonts_ms":0.15,"t_document_ms":1.84,"open_ms":0.24,"t_loaded_ms":59.90,"t_first_draw_ms":65.83,"t_first_frame_ms":88.37,"t_editable_ms":88.37,"rss_mb":81.04,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.55,"t_window_ms":59.42,"t_first_redraw_ms":57.73,"t_fonts_ms":1.84,"fonts_ms":0.19,"t_document_ms":2.10,"open_ms":0.25,"t_loaded_ms":59.42,"t_first_draw_ms":65.44,"t_first_frame_ms":89.16,"t_editable_ms":89.16,"rss_mb":81.12,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.49,"t_window_ms":59.69,"t_first_redraw_ms":57.89,"t_fonts_ms":1.87,"fonts_ms":0.14,"t_document_ms":2.00,"open_ms":0.27,"t_loaded_ms":59.69,"t_first_draw_ms":65.49,"t_first_frame_ms":73.18,"t_editable_ms":73.18,"rss_mb":81.11,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.53,"t_window_ms":58.67,"t_first_redraw_ms":56.97,"t_fonts_ms":1.77,"fonts_ms":0.15,"t_document_ms":2.03,"open_ms":0.25,"t_loaded_ms":58.67,"t_first_draw_ms":64.81,"t_first_frame_ms":72.36,"t_editable_ms":72.36,"rss_mb":80.96,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.57,"t_window_ms":59.80,"t_first_redraw_ms":58.12,"t_fonts_ms":1.82,"fonts_ms":0.16,"t_document_ms":2.11,"open_ms":0.25,"t_loaded_ms":59.80,"t_first_draw_ms":65.60,"t_first_frame_ms":87.99,"t_editable_ms":87.99,"rss_mb":81.09,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.56,"t_window_ms":60.52,"t_first_redraw_ms":58.75,"t_fonts_ms":1.80,"fonts_ms":0.16,"t_document_ms":2.00,"open_ms":0.33,"t_loaded_ms":60.52,"t_first_draw_ms":66.29,"t_first_frame_ms":88.75,"t_editable_ms":88.75,"rss_mb":81.06,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.56,"t_window_ms":59.51,"t_first_redraw_ms":57.83,"t_fonts_ms":1.98,"fonts_ms":0.15,"t_document_ms":1.98,"open_ms":0.32,"t_loaded_ms":59.51,"t_first_draw_ms":65.49,"t_first_frame_ms":89.18,"t_editable_ms":89.18,"rss_mb":81.10,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.55,"t_window_ms":58.13,"t_first_redraw_ms":56.43,"t_fonts_ms":1.95,"fonts_ms":0.15,"t_document_ms":2.07,"open_ms":0.26,"t_loaded_ms":58.13,"t_first_draw_ms":63.77,"t_first_frame_ms":73.33,"t_editable_ms":73.33,"rss_mb":81.12,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.55,"t_window_ms":60.48,"t_first_redraw_ms":58.67,"t_fonts_ms":1.83,"fonts_ms":0.18,"t_document_ms":2.09,"open_ms":0.27,"t_loaded_ms":60.48,"t_first_draw_ms":66.38,"t_first_frame_ms":89.06,"t_editable_ms":89.06,"rss_mb":81.01,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.40,"t_window_ms":59.67,"t_first_redraw_ms":58.00,"t_fonts_ms":1.64,"fonts_ms":0.15,"t_document_ms":1.89,"open_ms":0.25,"t_loaded_ms":59.67,"t_first_draw_ms":65.61,"t_first_frame_ms":72.97,"t_editable_ms":72.97,"rss_mb":81.08,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.50,"t_window_ms":58.44,"t_first_redraw_ms":56.75,"t_fonts_ms":1.76,"fonts_ms":0.16,"t_document_ms":2.00,"open_ms":0.24,"t_loaded_ms":58.44,"t_first_draw_ms":64.21,"t_first_frame_ms":71.94,"t_editable_ms":71.94,"rss_mb":81.38,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.51,"t_window_ms":59.62,"t_first_redraw_ms":57.83,"t_fonts_ms":1.76,"fonts_ms":0.15,"t_document_ms":2.05,"open_ms":0.25,"t_loaded_ms":59.62,"t_first_draw_ms":65.38,"t_first_frame_ms":87.80,"t_editable_ms":87.80,"rss_mb":81.00,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.57,"t_window_ms":59.05,"t_first_redraw_ms":57.29,"t_fonts_ms":1.82,"fonts_ms":0.16,"t_document_ms":2.07,"open_ms":0.24,"t_loaded_ms":59.05,"t_first_draw_ms":64.59,"t_first_frame_ms":87.94,"t_editable_ms":87.94,"rss_mb":80.95,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.55,"t_window_ms":58.94,"t_first_redraw_ms":57.26,"t_fonts_ms":1.81,"fonts_ms":0.17,"t_document_ms":2.08,"open_ms":0.26,"t_loaded_ms":58.94,"t_first_draw_ms":64.52,"t_first_frame_ms":88.56,"t_editable_ms":88.56,"rss_mb":81.01,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
```

</details>
