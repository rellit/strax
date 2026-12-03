# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 10 --file testdata/generated/log-100k.log --label kalt --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Datei | `testdata/generated/log-100k.log` (102433 Bytes, 996 Zeilen) |
| Läufe | 10 |
| Programm | 10582264 Bytes, Commit b250f38 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 15.5 | 16.2 | 6.1 | 16.2 | 16.2 |
| `t_document_ms` | Datei geladen (eigener Thread) | 16.5 | 17.1 | 7.0 | 17.1 | 17.1 |
| `t_fonts_ms` | Schriftdatenbank fertig (eigener Thread) | 395.6 | 595.4 | 391.4 | 595.4 | 486.8 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 45.0 | 54.6 | 33.5 | 54.6 | 46.7 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 47.9 | 58.6 | 36.2 | 58.6 | 49.5 |
| `t_loaded_ms` | Dokument in der Oberfläche | 395.6 | 595.5 | 391.5 | 595.5 | 486.9 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 396.8 | 596.8 | 392.6 | 596.8 | 488.1 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 411.4 | 621.4 | 404.0 | 621.4 | 496.9 |
| `t_editable_ms` | editierbar | 411.4 | 621.4 | 404.0 | 621.4 | 496.9 |
| `fonts_ms` | Dauer Schriftsuche (Systemschriften einlesen) | 381.2 | 587.6 | 376.4 | 587.6 | 470.5 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.4 | 0.5 | 0.4 | 0.5 | 0.4 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.0 | 24.2 | 23.7 | 24.2 | 24.2 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 411.4 ms – verfehlt; p95 621.4 ms – verfehlt. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.19,"t_window_ms":49.49,"t_first_redraw_ms":46.73,"t_fonts_ms":486.82,"fonts_ms":470.54,"t_document_ms":17.12,"open_ms":0.44,"t_loaded_ms":486.90,"t_first_draw_ms":488.09,"t_first_frame_ms":496.89,"t_editable_ms":496.89,"rss_mb":24.23,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.25,"t_window_ms":58.59,"t_first_redraw_ms":54.59,"t_fonts_ms":595.38,"fonts_ms":587.65,"t_document_ms":8.18,"open_ms":0.44,"t_loaded_ms":595.52,"t_first_draw_ms":596.80,"t_first_frame_ms":621.37,"t_editable_ms":621.37,"rss_mb":23.69,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":15.26,"t_window_ms":46.42,"t_first_redraw_ms":43.65,"t_fonts_ms":395.75,"fonts_ms":380.40,"t_document_ms":16.15,"open_ms":0.43,"t_loaded_ms":395.83,"t_first_draw_ms":397.00,"t_first_frame_ms":411.74,"t_editable_ms":411.74,"rss_mb":24.08,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":15.71,"t_window_ms":49.52,"t_first_redraw_ms":46.49,"t_fonts_ms":400.92,"fonts_ms":385.11,"t_document_ms":16.77,"open_ms":0.52,"t_loaded_ms":401.02,"t_first_draw_ms":402.18,"t_first_frame_ms":410.99,"t_editable_ms":410.99,"rss_mb":23.93,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":15.97,"t_window_ms":48.47,"t_first_redraw_ms":45.55,"t_fonts_ms":398.12,"fonts_ms":382.06,"t_document_ms":16.88,"open_ms":0.44,"t_loaded_ms":398.20,"t_first_draw_ms":399.35,"t_first_frame_ms":407.88,"t_editable_ms":407.88,"rss_mb":24.04,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":6.12,"t_window_ms":36.22,"t_first_redraw_ms":33.48,"t_fonts_ms":392.65,"fonts_ms":386.07,"t_document_ms":7.01,"open_ms":0.42,"t_loaded_ms":392.73,"t_first_draw_ms":393.85,"t_first_frame_ms":405.59,"t_editable_ms":405.59,"rss_mb":23.89,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":14.56,"t_window_ms":45.39,"t_first_redraw_ms":42.41,"t_fonts_ms":391.41,"fonts_ms":376.39,"t_document_ms":15.45,"open_ms":0.43,"t_loaded_ms":391.49,"t_first_draw_ms":392.64,"t_first_frame_ms":412.99,"t_editable_ms":412.99,"rss_mb":23.98,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":15.80,"t_window_ms":47.30,"t_first_redraw_ms":44.50,"t_fonts_ms":394.07,"fonts_ms":378.17,"t_document_ms":16.74,"open_ms":0.44,"t_loaded_ms":394.16,"t_first_draw_ms":395.33,"t_first_frame_ms":450.65,"t_editable_ms":450.65,"rss_mb":24.01,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":15.34,"t_window_ms":46.61,"t_first_redraw_ms":43.73,"t_fonts_ms":393.37,"fonts_ms":377.94,"t_document_ms":16.25,"open_ms":0.43,"t_loaded_ms":393.45,"t_first_draw_ms":394.59,"t_first_frame_ms":404.01,"t_editable_ms":404.01,"rss_mb":24.01,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":15.95,"t_window_ms":48.68,"t_first_redraw_ms":45.74,"t_fonts_ms":395.35,"fonts_ms":378.91,"t_document_ms":16.88,"open_ms":0.43,"t_loaded_ms":395.44,"t_first_draw_ms":396.59,"t_first_frame_ms":405.28,"t_editable_ms":405.28,"rss_mb":24.05,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
```

</details>
