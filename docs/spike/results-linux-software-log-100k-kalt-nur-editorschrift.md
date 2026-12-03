# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 10 --file testdata/generated/log-100k.log --label kalt-nur-editorschrift --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'` mit `FONTCONFIG_FILE=testdata/generated/editor-font.conf`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| `t_main_ms` | Prozessstart → `main` | 7.5 | 8.0 | 5.8 | 8.0 | 7.4 |
| `t_document_ms` | Datei geladen (eigener Thread) | 8.4 | 9.1 | 6.5 | 9.1 | 8.4 |
| `t_fonts_ms` | Schriftdatenbank fertig (eigener Thread) | 8.3 | 8.7 | 6.5 | 8.7 | 8.0 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 32.5 | 38.5 | 29.9 | 38.5 | 31.3 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 35.6 | 42.3 | 32.8 | 42.3 | 34.3 |
| `t_loaded_ms` | Dokument in der Oberfläche | 35.6 | 42.3 | 32.8 | 42.3 | 34.3 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 45.0 | 54.8 | 41.0 | 54.8 | 42.6 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 65.5 | 78.3 | 56.0 | 78.3 | 63.1 |
| `t_editable_ms` | editierbar | 65.5 | 78.3 | 56.0 | 78.3 | 63.1 |
| `fonts_ms` | Dauer Schriftsuche (Systemschriften einlesen) | 0.5 | 0.5 | 0.4 | 0.5 | 0.4 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.4 | 0.5 | 0.4 | 0.5 | 0.4 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.2 | 23.3 | 22.9 | 23.3 | 23.2 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 65.5 ms – erreicht; p95 78.3 ms – erreicht. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.41,"t_window_ms":34.28,"t_first_redraw_ms":31.33,"t_fonts_ms":7.95,"fonts_ms":0.44,"t_document_ms":8.37,"open_ms":0.42,"t_loaded_ms":34.28,"t_first_draw_ms":42.60,"t_first_frame_ms":63.08,"t_editable_ms":63.08,"rss_mb":23.18,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":6.35,"t_window_ms":35.13,"t_first_redraw_ms":31.78,"t_fonts_ms":7.26,"fonts_ms":0.43,"t_document_ms":7.30,"open_ms":0.47,"t_loaded_ms":35.13,"t_first_draw_ms":43.77,"t_first_frame_ms":56.02,"t_editable_ms":56.02,"rss_mb":23.25,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":6.59,"t_window_ms":36.01,"t_first_redraw_ms":32.81,"t_fonts_ms":7.21,"fonts_ms":0.51,"t_document_ms":7.60,"open_ms":0.48,"t_loaded_ms":36.01,"t_first_draw_ms":45.55,"t_first_frame_ms":73.91,"t_editable_ms":73.91,"rss_mb":22.95,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.72,"t_window_ms":40.78,"t_first_redraw_ms":37.71,"t_fonts_ms":8.31,"fonts_ms":0.49,"t_document_ms":8.72,"open_ms":0.42,"t_loaded_ms":40.78,"t_first_draw_ms":51.51,"t_first_frame_ms":78.32,"t_editable_ms":78.32,"rss_mb":23.33,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.51,"t_window_ms":35.21,"t_first_redraw_ms":32.26,"t_fonts_ms":8.43,"fonts_ms":0.45,"t_document_ms":8.43,"open_ms":0.44,"t_loaded_ms":35.21,"t_first_draw_ms":41.00,"t_first_frame_ms":57.88,"t_editable_ms":57.88,"rss_mb":23.29,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.65,"t_window_ms":37.07,"t_first_redraw_ms":34.03,"t_fonts_ms":8.24,"fonts_ms":0.47,"t_document_ms":8.55,"open_ms":0.41,"t_loaded_ms":37.07,"t_first_draw_ms":46.90,"t_first_frame_ms":71.04,"t_editable_ms":71.04,"rss_mb":23.11,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.74,"t_window_ms":37.02,"t_first_redraw_ms":33.48,"t_fonts_ms":8.72,"fonts_ms":0.49,"t_document_ms":8.70,"open_ms":0.46,"t_loaded_ms":37.01,"t_first_draw_ms":45.36,"t_first_frame_ms":57.76,"t_editable_ms":57.76,"rss_mb":23.18,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":5.75,"t_window_ms":32.82,"t_first_redraw_ms":29.91,"t_fonts_ms":6.46,"fonts_ms":0.44,"t_document_ms":6.45,"open_ms":0.43,"t_loaded_ms":32.82,"t_first_draw_ms":42.55,"t_first_frame_ms":63.16,"t_editable_ms":63.16,"rss_mb":23.16,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":7.54,"t_window_ms":35.08,"t_first_redraw_ms":32.26,"t_fonts_ms":8.50,"fonts_ms":0.48,"t_document_ms":8.46,"open_ms":0.44,"t_loaded_ms":35.08,"t_first_draw_ms":44.56,"t_first_frame_ms":67.91,"t_editable_ms":67.91,"rss_mb":23.16,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":8.02,"t_window_ms":42.26,"t_first_redraw_ms":38.50,"t_fonts_ms":8.62,"fonts_ms":0.47,"t_document_ms":9.11,"open_ms":0.43,"t_loaded_ms":42.26,"t_first_draw_ms":54.76,"t_first_frame_ms":75.23,"t_editable_ms":75.23,"rss_mb":23.17,"file_bytes":102433.00,"lines":996.00,"font":"JetBrains Mono","os":"linux","version":"0.0.1"}
```

</details>
