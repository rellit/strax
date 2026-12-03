# Startzeit: linux / gpu

Erzeugt mit `cargo xtask bench-startup --renderer gpu --runs 10 --file testdata/generated/log-100k.log --label kalt-nur-editorschrift --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'` mit `FONTCONFIG_FILE=testdata/generated/editor-font.conf`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Programm | 10582264 Bytes, Commit b250f38 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 8.2 | 20.6 | 7.4 | 20.6 | 7.9 |
| `t_document_ms` | Datei geladen (eigener Thread) | 9.3 | 21.4 | 8.3 | 21.4 | 8.8 |
| `t_fonts_ms` | Schriftdatenbank fertig (eigener Thread) | 8.8 | 21.4 | 7.9 | 21.4 | 8.8 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 111.0 | 145.4 | 84.3 | 145.4 | 84.3 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 115.2 | 150.1 | 87.2 | 150.1 | 87.2 |
| `t_loaded_ms` | Dokument in der Oberfläche | 114.5 | 149.9 | 87.2 | 149.9 | 87.2 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 125.5 | 158.6 | 93.6 | 158.6 | 93.6 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 145.6 | 172.0 | 106.8 | 172.0 | 106.8 |
| `t_editable_ms` | editierbar | 145.6 | 172.0 | 106.8 | 172.0 | 106.8 |
| `fonts_ms` | Dauer Schriftsuche (Systemschriften einlesen) | 0.5 | 0.9 | 0.4 | 0.9 | 0.4 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.5 | 3.2 | 0.4 | 3.2 | 0.5 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 81.0 | 81.1 | 80.7 | 81.1 | 80.7 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 145.6 ms – erreicht; p95 172.0 ms – verfehlt. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":7.87,"t_window_ms":87.15,"t_first_redraw_ms":84.32,"t_fonts_ms":8.78,"fonts_ms":0.43,"t_document_ms":8.80,"open_ms":0.45,"t_loaded_ms":87.15,"t_first_draw_ms":93.58,"t_first_frame_ms":106.76,"t_editable_ms":106.76,"rss_mb":80.70,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":7.37,"t_window_ms":91.46,"t_first_redraw_ms":88.48,"t_fonts_ms":7.94,"fonts_ms":0.46,"t_document_ms":8.35,"open_ms":0.42,"t_loaded_ms":91.46,"t_first_draw_ms":100.56,"t_first_frame_ms":118.31,"t_editable_ms":118.31,"rss_mb":80.68,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":11.88,"t_window_ms":150.12,"t_first_redraw_ms":145.38,"t_fonts_ms":12.52,"fonts_ms":0.52,"t_document_ms":15.72,"open_ms":3.23,"t_loaded_ms":149.95,"t_first_draw_ms":158.59,"t_first_frame_ms":172.02,"t_editable_ms":172.02,"rss_mb":81.09,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":15.34,"t_window_ms":136.74,"t_first_redraw_ms":132.57,"t_fonts_ms":16.41,"fonts_ms":0.92,"t_document_ms":16.64,"open_ms":0.58,"t_loaded_ms":136.74,"t_first_draw_ms":147.71,"t_first_frame_ms":166.56,"t_editable_ms":166.56,"rss_mb":81.05,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":8.26,"t_window_ms":125.09,"t_first_redraw_ms":121.03,"t_fonts_ms":8.88,"fonts_ms":0.51,"t_document_ms":9.52,"open_ms":0.82,"t_loaded_ms":125.09,"t_first_draw_ms":133.11,"t_first_frame_ms":153.53,"t_editable_ms":153.53,"rss_mb":80.96,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":7.94,"t_window_ms":107.15,"t_first_redraw_ms":103.15,"t_fonts_ms":8.51,"fonts_ms":0.45,"t_document_ms":9.02,"open_ms":0.50,"t_loaded_ms":107.15,"t_first_draw_ms":117.16,"t_first_frame_ms":137.66,"t_editable_ms":137.66,"rss_mb":81.00,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":9.47,"t_window_ms":133.21,"t_first_redraw_ms":128.99,"t_fonts_ms":10.08,"fonts_ms":0.48,"t_document_ms":10.65,"open_ms":0.58,"t_loaded_ms":133.21,"t_first_draw_ms":145.29,"t_first_frame_ms":161.30,"t_editable_ms":161.30,"rss_mb":80.95,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":20.62,"t_window_ms":109.07,"t_first_redraw_ms":105.86,"t_fonts_ms":21.42,"fonts_ms":0.60,"t_document_ms":21.41,"open_ms":0.58,"t_loaded_ms":109.07,"t_first_draw_ms":117.88,"t_first_frame_ms":130.86,"t_editable_ms":130.86,"rss_mb":80.92,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":8.01,"t_window_ms":91.22,"t_first_redraw_ms":88.04,"t_fonts_ms":8.55,"fonts_ms":0.43,"t_document_ms":8.95,"open_ms":0.40,"t_loaded_ms":91.22,"t_first_draw_ms":98.19,"t_first_frame_ms":109.96,"t_editable_ms":109.96,"rss_mb":80.72,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":8.07,"t_window_ms":121.31,"t_first_redraw_ms":116.10,"t_fonts_ms":8.67,"fonts_ms":0.47,"t_document_ms":9.11,"open_ms":0.43,"t_loaded_ms":119.96,"t_first_draw_ms":138.46,"t_first_frame_ms":158.56,"t_editable_ms":158.56,"rss_mb":80.99,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
```

</details>
