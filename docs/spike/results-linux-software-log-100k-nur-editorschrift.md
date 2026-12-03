# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --file testdata/generated/log-100k.log --label nur-editorschrift` mit `FONTCONFIG_FILE=testdata/generated/editor-font.conf`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Läufe | 20 |
| Programm | 10582264 Bytes, Commit b250f38 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.5 | 1.6 | 1.4 | 1.6 | 1.6 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.0 | 2.1 | 1.9 | 2.3 | 2.1 |
| `t_fonts_ms` | Schriftdatenbank fertig (eigener Thread) | 1.8 | 1.9 | 1.7 | 1.9 | 1.8 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 22.4 | 24.0 | 22.0 | 32.3 | 32.3 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 25.1 | 26.8 | 24.8 | 35.1 | 35.1 |
| `t_loaded_ms` | Dokument in der Oberfläche | 25.1 | 26.8 | 24.8 | 35.1 | 35.1 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 31.7 | 33.0 | 31.0 | 43.0 | 43.0 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 43.5 | 58.8 | 42.5 | 68.3 | 68.3 |
| `t_editable_ms` | editierbar | 43.5 | 58.8 | 42.5 | 68.3 | 68.3 |
| `fonts_ms` | Dauer Schriftsuche (Systemschriften einlesen) | 0.2 | 0.2 | 0.1 | 0.2 | 0.2 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.2 | 0.3 | 0.2 | 0.3 | 0.2 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.1 | 23.2 | 22.8 | 23.3 | 23.2 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 43.5 ms – erreicht; p95 58.8 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.57,"t_window_ms":35.13,"t_first_redraw_ms":32.34,"t_fonts_ms":1.81,"fonts_ms":0.16,"t_document_ms":2.07,"open_ms":0.25,"t_loaded_ms":35.13,"t_first_draw_ms":42.98,"t_first_frame_ms":68.30,"t_editable_ms":68.30,"rss_mb":23.17,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.54,"t_window_ms":25.24,"t_first_redraw_ms":22.44,"t_fonts_ms":1.78,"fonts_ms":0.15,"t_document_ms":2.07,"open_ms":0.25,"t_loaded_ms":25.24,"t_first_draw_ms":32.44,"t_first_frame_ms":43.83,"t_editable_ms":43.83,"rss_mb":23.20,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.52,"t_window_ms":25.12,"t_first_redraw_ms":22.25,"t_fonts_ms":1.78,"fonts_ms":0.16,"t_document_ms":2.03,"open_ms":0.24,"t_loaded_ms":25.12,"t_first_draw_ms":31.56,"t_first_frame_ms":43.28,"t_editable_ms":43.28,"rss_mb":23.12,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.63,"t_window_ms":25.50,"t_first_redraw_ms":22.71,"t_fonts_ms":1.94,"fonts_ms":0.20,"t_document_ms":2.29,"open_ms":0.30,"t_loaded_ms":25.50,"t_first_draw_ms":32.65,"t_first_frame_ms":57.97,"t_editable_ms":57.97,"rss_mb":23.25,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.55,"t_window_ms":25.38,"t_first_redraw_ms":22.51,"t_fonts_ms":1.95,"fonts_ms":0.15,"t_document_ms":2.08,"open_ms":0.27,"t_loaded_ms":25.38,"t_first_draw_ms":32.20,"t_first_frame_ms":43.56,"t_editable_ms":43.56,"rss_mb":23.15,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.55,"t_window_ms":25.10,"t_first_redraw_ms":22.35,"t_fonts_ms":1.80,"fonts_ms":0.17,"t_document_ms":2.05,"open_ms":0.25,"t_loaded_ms":25.10,"t_first_draw_ms":32.60,"t_first_frame_ms":58.30,"t_editable_ms":58.30,"rss_mb":23.19,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.51,"t_window_ms":25.13,"t_first_redraw_ms":22.39,"t_fonts_ms":1.90,"fonts_ms":0.15,"t_document_ms":2.03,"open_ms":0.27,"t_loaded_ms":25.13,"t_first_draw_ms":31.30,"t_first_frame_ms":42.59,"t_editable_ms":42.59,"rss_mb":22.95,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.55,"t_window_ms":25.14,"t_first_redraw_ms":22.23,"t_fonts_ms":1.79,"fonts_ms":0.15,"t_document_ms":2.06,"open_ms":0.25,"t_loaded_ms":25.14,"t_first_draw_ms":32.22,"t_first_frame_ms":58.72,"t_editable_ms":58.72,"rss_mb":23.21,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.55,"t_window_ms":25.24,"t_first_redraw_ms":22.42,"t_fonts_ms":1.82,"fonts_ms":0.18,"t_document_ms":2.06,"open_ms":0.25,"t_loaded_ms":25.24,"t_first_draw_ms":31.95,"t_first_frame_ms":43.41,"t_editable_ms":43.41,"rss_mb":23.09,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.56,"t_window_ms":24.93,"t_first_redraw_ms":22.12,"t_fonts_ms":1.81,"fonts_ms":0.15,"t_document_ms":2.07,"open_ms":0.25,"t_loaded_ms":24.93,"t_first_draw_ms":31.28,"t_first_frame_ms":42.74,"t_editable_ms":42.74,"rss_mb":23.16,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.56,"t_window_ms":25.19,"t_first_redraw_ms":22.35,"t_fonts_ms":1.81,"fonts_ms":0.15,"t_document_ms":1.99,"open_ms":0.32,"t_loaded_ms":25.19,"t_first_draw_ms":31.87,"t_first_frame_ms":58.64,"t_editable_ms":58.64,"rss_mb":23.27,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.42,"t_window_ms":24.75,"t_first_redraw_ms":22.00,"t_fonts_ms":1.69,"fonts_ms":0.17,"t_document_ms":1.93,"open_ms":0.25,"t_loaded_ms":24.75,"t_first_draw_ms":31.31,"t_first_frame_ms":43.32,"t_editable_ms":43.32,"rss_mb":23.02,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.42,"t_window_ms":26.83,"t_first_redraw_ms":24.04,"t_fonts_ms":1.67,"fonts_ms":0.16,"t_document_ms":1.92,"open_ms":0.25,"t_loaded_ms":26.83,"t_first_draw_ms":33.03,"t_first_frame_ms":58.83,"t_editable_ms":58.83,"rss_mb":22.75,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.52,"t_window_ms":24.87,"t_first_redraw_ms":22.10,"t_fonts_ms":1.90,"fonts_ms":0.14,"t_document_ms":2.03,"open_ms":0.27,"t_loaded_ms":24.87,"t_first_draw_ms":30.96,"t_first_frame_ms":43.05,"t_editable_ms":43.05,"rss_mb":23.07,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.53,"t_window_ms":24.96,"t_first_redraw_ms":22.14,"t_fonts_ms":1.91,"fonts_ms":0.15,"t_document_ms":2.03,"open_ms":0.26,"t_loaded_ms":24.96,"t_first_draw_ms":31.04,"t_first_frame_ms":42.45,"t_editable_ms":42.45,"rss_mb":23.09,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.54,"t_window_ms":25.04,"t_first_redraw_ms":22.26,"t_fonts_ms":1.80,"fonts_ms":0.16,"t_document_ms":1.95,"open_ms":0.31,"t_loaded_ms":25.04,"t_first_draw_ms":31.34,"t_first_frame_ms":42.87,"t_editable_ms":42.87,"rss_mb":23.07,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.54,"t_window_ms":25.00,"t_first_redraw_ms":22.19,"t_fonts_ms":1.82,"fonts_ms":0.17,"t_document_ms":2.06,"open_ms":0.25,"t_loaded_ms":25.00,"t_first_draw_ms":31.61,"t_first_frame_ms":57.98,"t_editable_ms":57.98,"rss_mb":23.07,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.52,"t_window_ms":24.76,"t_first_redraw_ms":21.98,"t_fonts_ms":1.80,"fonts_ms":0.19,"t_document_ms":2.03,"open_ms":0.25,"t_loaded_ms":24.76,"t_first_draw_ms":31.17,"t_first_frame_ms":42.47,"t_editable_ms":42.47,"rss_mb":23.02,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.54,"t_window_ms":25.18,"t_first_redraw_ms":22.45,"t_fonts_ms":1.78,"fonts_ms":0.15,"t_document_ms":1.96,"open_ms":0.32,"t_loaded_ms":25.18,"t_first_draw_ms":31.48,"t_first_frame_ms":43.10,"t_editable_ms":43.10,"rss_mb":23.14,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.49,"t_window_ms":25.39,"t_first_redraw_ms":22.55,"t_fonts_ms":1.76,"fonts_ms":0.18,"t_document_ms":2.00,"open_ms":0.25,"t_loaded_ms":25.39,"t_first_draw_ms":31.96,"t_first_frame_ms":57.97,"t_editable_ms":57.97,"rss_mb":23.13,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
```

</details>
