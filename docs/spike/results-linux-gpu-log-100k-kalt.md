# Startzeit: linux / gpu

Erzeugt mit `cargo xtask bench-startup --renderer gpu --runs 10 --file testdata/generated/log-100k.log --label kalt --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| `t_main_ms` | Prozessstart → `main` | 15.8 | 16.6 | 6.2 | 16.6 | 15.8 |
| `t_document_ms` | Datei geladen (eigener Thread) | 16.7 | 17.6 | 7.1 | 17.6 | 16.8 |
| `t_fonts_ms` | Schriftdatenbank fertig (eigener Thread) | 395.5 | 412.9 | 385.2 | 412.9 | 412.9 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 92.9 | 95.5 | 80.9 | 95.5 | 92.2 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 96.0 | 99.2 | 83.8 | 99.2 | 95.1 |
| `t_loaded_ms` | Dokument in der Oberfläche | 395.5 | 412.9 | 385.2 | 412.9 | 412.9 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 396.7 | 414.1 | 386.4 | 414.1 | 414.1 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 405.2 | 423.5 | 392.9 | 423.5 | 421.1 |
| `t_editable_ms` | editierbar | 405.2 | 423.5 | 392.9 | 423.5 | 421.1 |
| `fonts_ms` | Dauer Schriftsuche (Systemschriften einlesen) | 381.1 | 396.6 | 377.7 | 396.6 | 396.6 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.4 | 0.5 | 0.4 | 0.5 | 0.5 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 81.9 | 82.2 | 81.7 | 82.2 | 82.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 405.2 ms – verfehlt; p95 423.5 ms – verfehlt. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":15.81,"t_window_ms":95.08,"t_first_redraw_ms":92.23,"t_fonts_ms":412.85,"fonts_ms":396.55,"t_document_ms":16.84,"open_ms":0.54,"t_loaded_ms":412.94,"t_first_draw_ms":414.10,"t_first_frame_ms":421.08,"t_editable_ms":421.08,"rss_mb":81.98,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":6.18,"t_window_ms":83.82,"t_first_redraw_ms":80.93,"t_fonts_ms":387.89,"fonts_ms":381.24,"t_document_ms":7.10,"open_ms":0.44,"t_loaded_ms":387.97,"t_first_draw_ms":389.12,"t_first_frame_ms":395.81,"t_editable_ms":395.81,"rss_mb":81.84,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":15.37,"t_window_ms":95.54,"t_first_redraw_ms":92.13,"t_fonts_ms":396.38,"fonts_ms":380.92,"t_document_ms":16.29,"open_ms":0.44,"t_loaded_ms":396.46,"t_first_draw_ms":397.62,"t_first_frame_ms":420.39,"t_editable_ms":420.39,"rss_mb":81.90,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":7.24,"t_window_ms":87.66,"t_first_redraw_ms":84.55,"t_fonts_ms":385.17,"fonts_ms":377.84,"t_document_ms":8.14,"open_ms":0.44,"t_loaded_ms":385.25,"t_first_draw_ms":386.40,"t_first_frame_ms":392.86,"t_editable_ms":392.86,"rss_mb":82.05,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":15.85,"t_window_ms":97.16,"t_first_redraw_ms":94.27,"t_fonts_ms":408.10,"fonts_ms":392.14,"t_document_ms":16.75,"open_ms":0.43,"t_loaded_ms":408.18,"t_first_draw_ms":409.36,"t_first_frame_ms":423.50,"t_editable_ms":423.50,"rss_mb":81.87,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":16.64,"t_window_ms":97.17,"t_first_redraw_ms":94.33,"t_fonts_ms":401.84,"fonts_ms":385.10,"t_document_ms":17.57,"open_ms":0.45,"t_loaded_ms":401.92,"t_first_draw_ms":403.09,"t_first_frame_ms":409.97,"t_editable_ms":409.97,"rss_mb":82.19,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":16.11,"t_window_ms":99.25,"t_first_redraw_ms":95.52,"t_fonts_ms":399.02,"fonts_ms":382.46,"t_document_ms":17.01,"open_ms":0.44,"t_loaded_ms":399.11,"t_first_draw_ms":400.29,"t_first_frame_ms":406.99,"t_editable_ms":406.99,"rss_mb":81.71,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":15.63,"t_window_ms":95.15,"t_first_redraw_ms":91.05,"t_fonts_ms":394.53,"fonts_ms":378.81,"t_document_ms":16.53,"open_ms":0.44,"t_loaded_ms":394.62,"t_first_draw_ms":395.80,"t_first_frame_ms":403.36,"t_editable_ms":403.36,"rss_mb":81.88,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":15.75,"t_window_ms":96.50,"t_first_redraw_ms":93.64,"t_fonts_ms":394.29,"fonts_ms":378.45,"t_document_ms":16.66,"open_ms":0.43,"t_loaded_ms":394.37,"t_first_draw_ms":395.53,"t_first_frame_ms":402.27,"t_editable_ms":402.27,"rss_mb":81.91,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"vulkan","adapter":"AMD Radeon RX 480 Graphics (RADV POLARIS10)","adapter_source":"probe","t0":"harness","t_main_ms":15.84,"t_window_ms":98.88,"t_first_redraw_ms":95.26,"t_fonts_ms":394.04,"fonts_ms":377.73,"t_document_ms":16.76,"open_ms":0.44,"t_loaded_ms":394.12,"t_first_draw_ms":395.27,"t_first_frame_ms":401.92,"t_editable_ms":401.92,"rss_mb":81.79,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
```

</details>
