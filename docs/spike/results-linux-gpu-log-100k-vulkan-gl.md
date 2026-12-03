# Startzeit: linux / gpu

Erzeugt mit `cargo xtask bench-startup --renderer gpu --runs 10 --file testdata/generated/log-100k.log --label vulkan-gl` mit `WGPU_BACKEND=vulkan,gl`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Läufe | 10 |
| Programm | 10582264 Bytes, Commit 44d1640 (mit lokalen Änderungen) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.6 | 1.6 | 1.6 | 1.6 | 1.6 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.1 | 2.1 | 2.0 | 2.1 | 2.1 |
| `t_fonts_ms` | Schriftdatenbank fertig (eigener Thread) | 22.9 | 23.6 | 22.6 | 23.6 | 22.8 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 92.6 | 97.5 | 90.3 | 97.5 | 94.2 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 94.7 | 99.5 | 92.0 | 99.5 | 96.0 |
| `t_loaded_ms` | Dokument in der Oberfläche | 94.7 | 99.5 | 92.0 | 99.5 | 96.0 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 106.2 | 122.7 | 101.5 | 122.7 | 107.6 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 122.7 | 142.2 | 110.2 | 142.2 | 125.6 |
| `t_editable_ms` | editierbar | 122.7 | 142.2 | 110.2 | 142.2 | 125.6 |
| `fonts_ms` | Dauer Schriftsuche (Systemschriften einlesen) | 21.2 | 22.0 | 20.9 | 22.0 | 21.2 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.2 | 0.3 | 0.2 | 0.3 | 0.2 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 108.3 | 108.5 | 108.2 | 108.5 | 108.4 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 122.7 ms – erreicht; p95 142.2 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.57,"t_window_ms":95.98,"t_first_redraw_ms":94.21,"t_fonts_ms":22.83,"fonts_ms":21.16,"t_document_ms":2.08,"open_ms":0.25,"t_loaded_ms":95.98,"t_first_draw_ms":107.58,"t_first_frame_ms":125.60,"t_editable_ms":125.60,"rss_mb":108.38,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.56,"t_window_ms":99.50,"t_first_redraw_ms":97.46,"t_fonts_ms":22.65,"fonts_ms":20.99,"t_document_ms":2.09,"open_ms":0.25,"t_loaded_ms":99.50,"t_first_draw_ms":122.72,"t_first_frame_ms":142.18,"t_editable_ms":142.18,"rss_mb":108.29,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.56,"t_window_ms":92.98,"t_first_redraw_ms":91.15,"t_fonts_ms":22.82,"fonts_ms":21.14,"t_document_ms":2.10,"open_ms":0.25,"t_loaded_ms":92.98,"t_first_draw_ms":109.01,"t_first_frame_ms":122.17,"t_editable_ms":122.17,"rss_mb":108.27,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.61,"t_window_ms":97.90,"t_first_redraw_ms":96.05,"t_fonts_ms":23.61,"fonts_ms":21.90,"t_document_ms":2.05,"open_ms":0.32,"t_loaded_ms":97.90,"t_first_draw_ms":107.19,"t_first_frame_ms":123.07,"t_editable_ms":123.07,"rss_mb":108.33,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.61,"t_window_ms":93.87,"t_first_redraw_ms":92.16,"t_fonts_ms":22.61,"fonts_ms":20.91,"t_document_ms":2.03,"open_ms":0.31,"t_loaded_ms":93.87,"t_first_draw_ms":107.22,"t_first_frame_ms":117.06,"t_editable_ms":117.06,"rss_mb":108.32,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.56,"t_window_ms":92.16,"t_first_redraw_ms":90.48,"t_fonts_ms":22.82,"fonts_ms":21.16,"t_document_ms":2.09,"open_ms":0.25,"t_loaded_ms":92.16,"t_first_draw_ms":101.92,"t_first_frame_ms":122.41,"t_editable_ms":122.41,"rss_mb":108.50,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.56,"t_window_ms":92.24,"t_first_redraw_ms":90.50,"t_fonts_ms":23.18,"fonts_ms":21.52,"t_document_ms":2.06,"open_ms":0.25,"t_loaded_ms":92.24,"t_first_draw_ms":101.70,"t_first_frame_ms":110.22,"t_editable_ms":110.22,"rss_mb":108.34,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.60,"t_window_ms":95.58,"t_first_redraw_ms":93.13,"t_fonts_ms":22.91,"fonts_ms":21.22,"t_document_ms":2.11,"open_ms":0.25,"t_loaded_ms":95.58,"t_first_draw_ms":104.39,"t_first_frame_ms":127.19,"t_editable_ms":127.19,"rss_mb":108.34,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.58,"t_window_ms":92.00,"t_first_redraw_ms":90.34,"t_fonts_ms":23.64,"fonts_ms":21.96,"t_document_ms":2.01,"open_ms":0.32,"t_loaded_ms":92.00,"t_first_draw_ms":101.47,"t_first_frame_ms":121.04,"t_editable_ms":121.04,"rss_mb":108.19,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":1.55,"t_window_ms":95.91,"t_first_redraw_ms":94.24,"t_fonts_ms":23.12,"fonts_ms":21.47,"t_document_ms":2.07,"open_ms":0.26,"t_loaded_ms":95.91,"t_first_draw_ms":105.23,"t_first_frame_ms":128.29,"t_editable_ms":128.29,"rss_mb":108.29,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
```

</details>
