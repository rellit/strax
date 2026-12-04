# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label v01-kalt --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-03 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über X11 (`DISPLAY=:79`) |
| Renderer | tiny-skia (angefordert: software) |
| wgpu-Backend | – |
| Adapter | – (Quelle: –) |
| Schrift | JetBrains Mono |
| Oberflächenschrift | Adwaita Sans |
| t0-Quelle | harness |
| Datei | `testdata/generated/utf8-100k.txt` (102402 Bytes, 1475 Zeilen) |
| Vergleich | keiner |
| Sitzung | keine (eigener leerer Datenordner) |
| Einstellungen | settings.toml aus der Vorlage, unverändert (eigener Ordner unter `target/`) |
| Läufe | 20 |
| Programm | 22658512 Bytes, Commit 5036dc6 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 12.1 | 12.2 | 3.2 | 12.9 | 12.2 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 13.0 | 13.4 | 4.2 | 13.8 | 13.2 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 13.3 | 13.6 | 4.4 | 14.1 | 13.4 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 25.4 | 26.2 | 16.4 | 26.6 | 25.6 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 25.4 | 26.2 | 16.4 | 26.6 | 25.6 |
| `t_loaded_ms` | Dokument in der Oberfläche | 24.9 | 25.7 | 15.9 | 26.1 | 25.1 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 26.8 | 27.6 | 17.8 | 28.0 | 27.0 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 39.5 | 40.6 | 30.6 | 40.7 | 39.6 |
| `t_editable_ms` | editierbar | 39.5 | 40.6 | 30.6 | 40.7 | 39.6 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.0 | 1.0 | 1.0 | 1.1 | 1.0 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.7 | 0.7 | 0.7 | 0.9 | 0.7 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.4 | 23.7 | 23.1 | 23.9 | 23.7 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 39.5 ms – erreicht; p95 40.6 ms – erreicht. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.22,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":25.64,"t_first_redraw_ms":25.61,"t_fonts_ms":13.45,"fonts_ms":1.01,"t_document_ms":13.15,"open_ms":0.69,"t_loaded_ms":25.12,"t_first_draw_ms":27.03,"t_first_frame_ms":39.59,"t_editable_ms":39.59,"rss_mb":23.73,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.13,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":25.51,"t_first_redraw_ms":25.47,"t_fonts_ms":13.36,"fonts_ms":1.02,"t_document_ms":13.07,"open_ms":0.70,"t_loaded_ms":24.97,"t_first_draw_ms":26.88,"t_first_frame_ms":39.61,"t_editable_ms":39.61,"rss_mb":23.46,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.14,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":25.36,"t_first_redraw_ms":25.32,"t_fonts_ms":13.32,"fonts_ms":1.00,"t_document_ms":13.04,"open_ms":0.69,"t_loaded_ms":24.82,"t_first_draw_ms":26.74,"t_first_frame_ms":39.61,"t_editable_ms":39.61,"rss_mb":23.50,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.95,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":26.20,"t_first_redraw_ms":26.16,"t_fonts_ms":14.14,"fonts_ms":0.99,"t_document_ms":13.84,"open_ms":0.68,"t_loaded_ms":25.67,"t_first_draw_ms":27.58,"t_first_frame_ms":40.56,"t_editable_ms":40.56,"rss_mb":23.14,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.44,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":25.64,"t_first_redraw_ms":25.60,"t_fonts_ms":12.61,"fonts_ms":0.98,"t_document_ms":12.37,"open_ms":0.72,"t_loaded_ms":25.07,"t_first_draw_ms":27.05,"t_first_frame_ms":40.01,"t_editable_ms":40.01,"rss_mb":23.31,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.07,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":25.30,"t_first_redraw_ms":25.27,"t_fonts_ms":13.25,"fonts_ms":0.97,"t_document_ms":13.00,"open_ms":0.70,"t_loaded_ms":24.78,"t_first_draw_ms":26.67,"t_first_frame_ms":39.29,"t_editable_ms":39.29,"rss_mb":23.22,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":4.13,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":17.91,"t_first_redraw_ms":17.88,"t_fonts_ms":5.34,"fonts_ms":0.99,"t_document_ms":5.09,"open_ms":0.71,"t_loaded_ms":17.33,"t_first_draw_ms":19.32,"t_first_frame_ms":32.01,"t_editable_ms":32.01,"rss_mb":23.51,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.06,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":25.24,"t_first_redraw_ms":25.21,"t_fonts_ms":13.27,"fonts_ms":1.01,"t_document_ms":12.97,"open_ms":0.69,"t_loaded_ms":24.72,"t_first_draw_ms":26.60,"t_first_frame_ms":39.43,"t_editable_ms":39.43,"rss_mb":23.64,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.12,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":25.42,"t_first_redraw_ms":25.38,"t_fonts_ms":13.32,"fonts_ms":0.99,"t_document_ms":13.04,"open_ms":0.69,"t_loaded_ms":24.88,"t_first_draw_ms":26.81,"t_first_frame_ms":39.47,"t_editable_ms":39.47,"rss_mb":23.32,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.13,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":25.44,"t_first_redraw_ms":25.41,"t_fonts_ms":13.31,"fonts_ms":0.99,"t_document_ms":13.05,"open_ms":0.70,"t_loaded_ms":24.91,"t_first_draw_ms":26.80,"t_first_frame_ms":39.43,"t_editable_ms":39.43,"rss_mb":23.71,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.15,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":26.63,"t_first_redraw_ms":26.59,"t_fonts_ms":13.34,"fonts_ms":0.99,"t_document_ms":13.04,"open_ms":0.68,"t_loaded_ms":26.08,"t_first_draw_ms":28.00,"t_first_frame_ms":40.70,"t_editable_ms":40.70,"rss_mb":23.42,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.17,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":25.35,"t_first_redraw_ms":25.32,"t_fonts_ms":13.36,"fonts_ms":0.99,"t_document_ms":13.05,"open_ms":0.67,"t_loaded_ms":24.83,"t_first_draw_ms":26.73,"t_first_frame_ms":39.45,"t_editable_ms":39.45,"rss_mb":23.24,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.10,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":25.14,"t_first_redraw_ms":25.11,"t_fonts_ms":13.28,"fonts_ms":0.99,"t_document_ms":13.00,"open_ms":0.69,"t_loaded_ms":24.63,"t_first_draw_ms":26.51,"t_first_frame_ms":39.24,"t_editable_ms":39.24,"rss_mb":23.23,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.10,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":25.27,"t_first_redraw_ms":25.24,"t_fonts_ms":13.30,"fonts_ms":0.99,"t_document_ms":13.00,"open_ms":0.69,"t_loaded_ms":24.74,"t_first_draw_ms":26.70,"t_first_frame_ms":39.63,"t_editable_ms":39.63,"rss_mb":23.10,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.25,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":25.65,"t_first_redraw_ms":25.62,"t_fonts_ms":13.59,"fonts_ms":1.10,"t_document_ms":13.37,"open_ms":0.87,"t_loaded_ms":25.12,"t_first_draw_ms":27.07,"t_first_frame_ms":39.98,"t_editable_ms":39.98,"rss_mb":23.23,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.17,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":25.61,"t_first_redraw_ms":25.58,"t_fonts_ms":13.39,"fonts_ms":1.01,"t_document_ms":13.10,"open_ms":0.70,"t_loaded_ms":25.08,"t_first_draw_ms":27.00,"t_first_frame_ms":40.05,"t_editable_ms":40.05,"rss_mb":23.88,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.58,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":25.17,"t_first_redraw_ms":25.14,"t_fonts_ms":12.79,"fonts_ms":1.01,"t_document_ms":12.51,"open_ms":0.71,"t_loaded_ms":24.63,"t_first_draw_ms":26.53,"t_first_frame_ms":39.25,"t_editable_ms":39.25,"rss_mb":23.58,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.09,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":25.40,"t_first_redraw_ms":25.36,"t_fonts_ms":13.29,"fonts_ms":1.00,"t_document_ms":13.03,"open_ms":0.71,"t_loaded_ms":24.87,"t_first_draw_ms":26.77,"t_first_frame_ms":39.69,"t_editable_ms":39.69,"rss_mb":23.66,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.21,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":25.43,"t_first_redraw_ms":25.40,"t_fonts_ms":13.40,"fonts_ms":0.99,"t_document_ms":13.12,"open_ms":0.70,"t_loaded_ms":24.90,"t_first_draw_ms":26.89,"t_first_frame_ms":39.49,"t_editable_ms":39.49,"rss_mb":23.27,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":3.24,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":16.42,"t_first_redraw_ms":16.38,"t_fonts_ms":4.41,"fonts_ms":0.97,"t_document_ms":4.16,"open_ms":0.69,"t_loaded_ms":15.88,"t_first_draw_ms":17.78,"t_first_frame_ms":30.64,"t_editable_ms":30.64,"rss_mb":23.34,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
