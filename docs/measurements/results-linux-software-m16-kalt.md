# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m16-kalt --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-04 |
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
| Programm | 22782800 Bytes, Commit 26a5e6b |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 19.3 | 19.5 | 9.6 | 19.6 | 11.0 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 20.2 | 20.4 | 10.5 | 20.5 | 11.9 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 21.1 | 21.4 | 11.4 | 21.4 | 12.9 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 34.6 | 35.1 | 25.0 | 35.2 | 26.2 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 34.6 | 35.1 | 25.1 | 35.2 | 26.2 |
| `t_loaded_ms` | Dokument in der Oberfläche | 34.1 | 34.5 | 24.5 | 34.7 | 25.7 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 36.0 | 36.5 | 26.5 | 36.6 | 27.6 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 49.0 | 49.5 | 39.4 | 49.5 | 40.7 |
| `t_editable_ms` | editierbar | 49.0 | 49.5 | 39.4 | 49.5 | 40.7 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.7 | 1.7 | 1.6 | 1.8 | 1.8 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.7 | 0.7 | 0.7 | 0.7 | 0.7 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.8 | 24.0 | 23.6 | 24.1 | 23.9 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 49.0 ms – erreicht; p95 49.5 ms – erreicht. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":10.98,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":26.25,"t_first_redraw_ms":26.20,"t_fonts_ms":12.94,"fonts_ms":1.76,"t_document_ms":11.94,"open_ms":0.74,"t_loaded_ms":25.66,"t_first_draw_ms":27.63,"t_first_frame_ms":40.70,"t_editable_ms":40.70,"rss_mb":23.89,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.08,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.49,"t_first_redraw_ms":34.45,"t_fonts_ms":20.94,"fonts_ms":1.67,"t_document_ms":19.99,"open_ms":0.72,"t_loaded_ms":33.91,"t_first_draw_ms":35.91,"t_first_frame_ms":48.73,"t_editable_ms":48.73,"rss_mb":23.84,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.45,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.66,"t_first_redraw_ms":34.61,"t_fonts_ms":21.29,"fonts_ms":1.66,"t_document_ms":20.33,"open_ms":0.68,"t_loaded_ms":34.07,"t_first_draw_ms":36.06,"t_first_frame_ms":48.95,"t_editable_ms":48.95,"rss_mb":23.70,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.36,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.64,"t_first_redraw_ms":34.60,"t_fonts_ms":21.18,"fonts_ms":1.65,"t_document_ms":20.30,"open_ms":0.74,"t_loaded_ms":34.06,"t_first_draw_ms":36.03,"t_first_frame_ms":49.39,"t_editable_ms":49.39,"rss_mb":23.98,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.52,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.95,"t_first_redraw_ms":34.91,"t_fonts_ms":21.38,"fonts_ms":1.69,"t_document_ms":20.45,"open_ms":0.73,"t_loaded_ms":34.35,"t_first_draw_ms":36.36,"t_first_frame_ms":49.45,"t_editable_ms":49.45,"rss_mb":23.80,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.50,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":35.10,"t_first_redraw_ms":35.06,"t_fonts_ms":21.34,"fonts_ms":1.65,"t_document_ms":20.38,"open_ms":0.68,"t_loaded_ms":34.50,"t_first_draw_ms":36.49,"t_first_frame_ms":49.55,"t_editable_ms":49.55,"rss_mb":23.74,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.22,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.76,"t_first_redraw_ms":34.72,"t_fonts_ms":21.05,"fonts_ms":1.63,"t_document_ms":20.18,"open_ms":0.74,"t_loaded_ms":34.15,"t_first_draw_ms":36.15,"t_first_frame_ms":49.03,"t_editable_ms":49.03,"rss_mb":23.78,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.22,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.70,"t_first_redraw_ms":34.65,"t_fonts_ms":21.03,"fonts_ms":1.63,"t_document_ms":20.17,"open_ms":0.74,"t_loaded_ms":34.10,"t_first_draw_ms":36.07,"t_first_frame_ms":49.18,"t_editable_ms":49.18,"rss_mb":23.84,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.04,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":26.33,"t_first_redraw_ms":26.28,"t_fonts_ms":12.85,"fonts_ms":1.64,"t_document_ms":11.96,"open_ms":0.73,"t_loaded_ms":25.72,"t_first_draw_ms":27.71,"t_first_frame_ms":40.61,"t_editable_ms":40.61,"rss_mb":23.67,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.61,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":25.07,"t_first_redraw_ms":25.03,"t_fonts_ms":11.41,"fonts_ms":1.64,"t_document_ms":10.53,"open_ms":0.74,"t_loaded_ms":24.49,"t_first_draw_ms":26.47,"t_first_frame_ms":39.46,"t_editable_ms":39.46,"rss_mb":23.84,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":18.08,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":33.35,"t_first_redraw_ms":33.31,"t_fonts_ms":19.90,"fonts_ms":1.65,"t_document_ms":19.00,"open_ms":0.74,"t_loaded_ms":32.76,"t_first_draw_ms":34.76,"t_first_frame_ms":47.69,"t_editable_ms":47.69,"rss_mb":23.94,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":9.82,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":25.20,"t_first_redraw_ms":25.16,"t_fonts_ms":11.74,"fonts_ms":1.71,"t_document_ms":10.72,"open_ms":0.67,"t_loaded_ms":24.59,"t_first_draw_ms":26.59,"t_first_frame_ms":39.39,"t_editable_ms":39.39,"rss_mb":23.78,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":17.89,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":33.10,"t_first_redraw_ms":33.05,"t_fonts_ms":19.72,"fonts_ms":1.66,"t_document_ms":18.75,"open_ms":0.66,"t_loaded_ms":32.50,"t_first_draw_ms":34.48,"t_first_frame_ms":47.22,"t_editable_ms":47.22,"rss_mb":23.82,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.32,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.61,"t_first_redraw_ms":34.57,"t_fonts_ms":21.17,"fonts_ms":1.64,"t_document_ms":20.26,"open_ms":0.73,"t_loaded_ms":34.02,"t_first_draw_ms":36.02,"t_first_frame_ms":48.91,"t_editable_ms":48.91,"rss_mb":23.64,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.35,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.63,"t_first_redraw_ms":34.60,"t_fonts_ms":21.21,"fonts_ms":1.67,"t_document_ms":20.29,"open_ms":0.74,"t_loaded_ms":34.06,"t_first_draw_ms":36.02,"t_first_frame_ms":49.37,"t_editable_ms":49.37,"rss_mb":24.04,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":14.07,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":29.81,"t_first_redraw_ms":29.77,"t_fonts_ms":15.95,"fonts_ms":1.67,"t_document_ms":14.99,"open_ms":0.70,"t_loaded_ms":29.19,"t_first_draw_ms":31.24,"t_first_frame_ms":44.10,"t_editable_ms":44.10,"rss_mb":23.70,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.40,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.88,"t_first_redraw_ms":34.84,"t_fonts_ms":21.26,"fonts_ms":1.70,"t_document_ms":20.33,"open_ms":0.74,"t_loaded_ms":34.29,"t_first_draw_ms":36.26,"t_first_frame_ms":49.28,"t_editable_ms":49.28,"rss_mb":23.97,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.36,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":35.11,"t_first_redraw_ms":35.07,"t_fonts_ms":21.18,"fonts_ms":1.65,"t_document_ms":20.29,"open_ms":0.74,"t_loaded_ms":34.50,"t_first_draw_ms":36.50,"t_first_frame_ms":49.44,"t_editable_ms":49.44,"rss_mb":23.74,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.32,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.81,"t_first_redraw_ms":34.77,"t_fonts_ms":21.17,"fonts_ms":1.67,"t_document_ms":20.25,"open_ms":0.73,"t_loaded_ms":34.22,"t_first_draw_ms":36.22,"t_first_frame_ms":49.18,"t_editable_ms":49.18,"rss_mb":24.09,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.56,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":35.23,"t_first_redraw_ms":35.20,"t_fonts_ms":21.39,"fonts_ms":1.66,"t_document_ms":20.47,"open_ms":0.71,"t_loaded_ms":34.67,"t_first_draw_ms":36.61,"t_first_frame_ms":49.37,"t_editable_ms":49.37,"rss_mb":23.73,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
