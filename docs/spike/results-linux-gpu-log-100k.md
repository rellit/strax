# Startzeit: linux / gpu

Erzeugt mit `cargo xtask bench-startup --renderer gpu --runs 10 --file testdata/generated/log-100k.log`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Läufe | 10 |
| Programm | 10582264 Bytes, Commit 44d1640 (mit lokalen Änderungen) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.6 | 1.7 | 1.6 | 1.7 | 1.6 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.1 | 2.3 | 2.0 | 2.3 | 2.1 |
| `t_fonts_ms` | Schriftdatenbank fertig (eigener Thread) | 22.9 | 23.9 | 22.6 | 23.9 | 22.6 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 65.8 | 70.2 | 64.1 | 70.2 | 67.3 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 67.5 | 72.3 | 65.8 | 72.3 | 70.3 |
| `t_loaded_ms` | Dokument in der Oberfläche | 67.5 | 72.3 | 65.8 | 72.3 | 70.3 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 77.8 | 93.6 | 76.5 | 93.6 | 85.1 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 89.8 | 108.7 | 86.4 | 108.7 | 108.7 |
| `t_editable_ms` | editierbar | 89.8 | 108.7 | 86.4 | 108.7 | 108.7 |
| `fonts_ms` | Dauer Schriftsuche (Systemschriften einlesen) | 21.2 | 22.1 | 20.9 | 22.1 | 20.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.2 | 0.3 | 0.2 | 0.3 | 0.2 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 81.8 | 82.0 | 81.7 | 82.0 | 81.8 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 89.8 ms – erreicht; p95 108.7 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.62,"t_window_ms":70.33,"t_first_redraw_ms":67.32,"t_fonts_ms":22.63,"fonts_ms":20.90,"t_document_ms":2.14,"open_ms":0.24,"t_loaded_ms":70.33,"t_first_draw_ms":85.12,"t_first_frame_ms":108.72,"t_editable_ms":108.72,"rss_mb":81.80,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.56,"t_window_ms":65.85,"t_first_redraw_ms":64.14,"t_fonts_ms":22.88,"fonts_ms":21.22,"t_document_ms":2.08,"open_ms":0.24,"t_loaded_ms":65.85,"t_first_draw_ms":77.56,"t_first_frame_ms":105.92,"t_editable_ms":105.92,"rss_mb":81.65,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.63,"t_window_ms":66.73,"t_first_redraw_ms":65.05,"t_fonts_ms":23.05,"fonts_ms":21.32,"t_document_ms":2.15,"open_ms":0.24,"t_loaded_ms":66.73,"t_first_draw_ms":77.89,"t_first_frame_ms":86.61,"t_editable_ms":86.61,"rss_mb":81.84,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.60,"t_window_ms":72.29,"t_first_redraw_ms":70.20,"t_fonts_ms":23.45,"fonts_ms":21.76,"t_document_ms":2.02,"open_ms":0.31,"t_loaded_ms":72.29,"t_first_draw_ms":93.58,"t_first_frame_ms":104.49,"t_editable_ms":104.49,"rss_mb":81.88,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.56,"t_window_ms":69.34,"t_first_redraw_ms":67.56,"t_fonts_ms":22.78,"fonts_ms":21.11,"t_document_ms":2.09,"open_ms":0.25,"t_loaded_ms":69.34,"t_first_draw_ms":79.13,"t_first_frame_ms":90.42,"t_editable_ms":90.42,"rss_mb":81.85,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.63,"t_window_ms":66.69,"t_first_redraw_ms":64.96,"t_fonts_ms":23.87,"fonts_ms":22.14,"t_document_ms":2.15,"open_ms":0.25,"t_loaded_ms":66.69,"t_first_draw_ms":76.48,"t_first_frame_ms":86.43,"t_editable_ms":86.43,"rss_mb":81.81,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.74,"t_window_ms":67.53,"t_first_redraw_ms":65.80,"t_fonts_ms":23.25,"fonts_ms":21.41,"t_document_ms":2.27,"open_ms":0.25,"t_loaded_ms":67.53,"t_first_draw_ms":77.58,"t_first_frame_ms":87.69,"t_editable_ms":87.69,"rss_mb":81.96,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.59,"t_window_ms":67.52,"t_first_redraw_ms":65.73,"t_fonts_ms":22.75,"fonts_ms":21.05,"t_document_ms":2.01,"open_ms":0.30,"t_loaded_ms":67.52,"t_first_draw_ms":77.61,"t_first_frame_ms":88.30,"t_editable_ms":88.30,"rss_mb":81.74,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.58,"t_window_ms":70.85,"t_first_redraw_ms":69.16,"t_fonts_ms":22.89,"fonts_ms":21.22,"t_document_ms":1.97,"open_ms":0.29,"t_loaded_ms":70.85,"t_first_draw_ms":84.30,"t_first_frame_ms":105.26,"t_editable_ms":105.26,"rss_mb":81.89,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.60,"t_window_ms":66.75,"t_first_redraw_ms":64.75,"t_fonts_ms":22.73,"fonts_ms":21.05,"t_document_ms":2.12,"open_ms":0.25,"t_loaded_ms":66.75,"t_first_draw_ms":77.39,"t_first_frame_ms":89.26,"t_editable_ms":89.26,"rss_mb":81.96,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
```

</details>
