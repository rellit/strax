# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label icon-kalt --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-04 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über X11 (`DISPLAY=:83`) |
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
| Programm | 22798672 Bytes, Commit 775685e (mit lokalen Änderungen) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 19.4 | 19.9 | 11.0 | 20.2 | 19.5 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 20.2 | 20.8 | 11.9 | 21.1 | 20.4 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 21.2 | 21.8 | 12.8 | 22.2 | 21.4 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 34.6 | 35.7 | 26.3 | 35.8 | 35.0 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 34.7 | 35.8 | 26.4 | 35.9 | 35.1 |
| `t_loaded_ms` | Dokument in der Oberfläche | 34.1 | 35.1 | 25.8 | 35.2 | 34.5 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 36.1 | 37.2 | 27.7 | 37.3 | 36.5 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 48.9 | 50.1 | 40.5 | 50.3 | 49.4 |
| `t_editable_ms` | editierbar | 48.9 | 50.1 | 40.5 | 50.3 | 49.4 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.7 | 1.8 | 1.6 | 1.8 | 1.7 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.7 | 0.7 | 0.6 | 0.7 | 0.7 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.8 | 24.1 | 23.6 | 24.1 | 23.8 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 48.9 ms – erreicht; p95 50.1 ms – erreicht. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.51,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":35.08,"t_first_redraw_ms":35.03,"t_fonts_ms":21.41,"fonts_ms":1.71,"t_document_ms":20.39,"open_ms":0.66,"t_loaded_ms":34.47,"t_first_draw_ms":36.49,"t_first_frame_ms":49.41,"t_editable_ms":49.41,"rss_mb":23.84,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.47,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.68,"t_first_redraw_ms":34.63,"t_fonts_ms":21.27,"fonts_ms":1.62,"t_document_ms":20.31,"open_ms":0.64,"t_loaded_ms":34.08,"t_first_draw_ms":36.10,"t_first_frame_ms":48.94,"t_editable_ms":48.94,"rss_mb":23.80,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.01,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":26.65,"t_first_redraw_ms":26.61,"t_fonts_ms":12.83,"fonts_ms":1.66,"t_document_ms":11.86,"open_ms":0.66,"t_loaded_ms":26.06,"t_first_draw_ms":28.05,"t_first_frame_ms":40.92,"t_editable_ms":40.92,"rss_mb":24.05,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.39,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.85,"t_first_redraw_ms":34.81,"t_fonts_ms":21.20,"fonts_ms":1.64,"t_document_ms":20.21,"open_ms":0.63,"t_loaded_ms":34.27,"t_first_draw_ms":36.24,"t_first_frame_ms":48.98,"t_editable_ms":48.98,"rss_mb":23.91,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.32,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.63,"t_first_redraw_ms":34.58,"t_fonts_ms":21.15,"fonts_ms":1.64,"t_document_ms":20.17,"open_ms":0.64,"t_loaded_ms":33.97,"t_first_draw_ms":36.00,"t_first_frame_ms":48.65,"t_editable_ms":48.65,"rss_mb":23.62,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.43,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":34.61,"t_first_redraw_ms":34.57,"t_fonts_ms":21.28,"fonts_ms":1.67,"t_document_ms":20.28,"open_ms":0.64,"t_loaded_ms":34.03,"t_first_draw_ms":35.98,"t_first_frame_ms":48.86,"t_editable_ms":48.86,"rss_mb":23.87,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.07,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":26.41,"t_first_redraw_ms":26.37,"t_fonts_ms":12.94,"fonts_ms":1.68,"t_document_ms":11.94,"open_ms":0.66,"t_loaded_ms":25.82,"t_first_draw_ms":27.81,"t_first_frame_ms":40.58,"t_editable_ms":40.58,"rss_mb":23.81,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":15.14,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":31.01,"t_first_redraw_ms":30.97,"t_fonts_ms":16.99,"fonts_ms":1.64,"t_document_ms":16.00,"open_ms":0.64,"t_loaded_ms":30.38,"t_first_draw_ms":32.41,"t_first_frame_ms":45.66,"t_editable_ms":45.66,"rss_mb":23.99,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.51,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.89,"t_first_redraw_ms":34.84,"t_fonts_ms":21.37,"fonts_ms":1.66,"t_document_ms":20.37,"open_ms":0.64,"t_loaded_ms":34.27,"t_first_draw_ms":36.46,"t_first_frame_ms":49.29,"t_editable_ms":49.29,"rss_mb":24.02,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.09,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.41,"t_first_redraw_ms":34.37,"t_fonts_ms":20.97,"fonts_ms":1.67,"t_document_ms":19.96,"open_ms":0.65,"t_loaded_ms":33.82,"t_first_draw_ms":35.81,"t_first_frame_ms":48.68,"t_editable_ms":48.68,"rss_mb":23.84,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.62,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":35.10,"t_first_redraw_ms":35.05,"t_fonts_ms":21.58,"fonts_ms":1.78,"t_document_ms":20.46,"open_ms":0.64,"t_loaded_ms":34.48,"t_first_draw_ms":36.85,"t_first_frame_ms":49.55,"t_editable_ms":49.55,"rss_mb":24.00,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.39,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.68,"t_first_redraw_ms":34.64,"t_fonts_ms":21.24,"fonts_ms":1.67,"t_document_ms":20.25,"open_ms":0.66,"t_loaded_ms":34.09,"t_first_draw_ms":36.06,"t_first_frame_ms":48.80,"t_editable_ms":48.80,"rss_mb":23.80,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.19,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.50,"t_first_redraw_ms":34.46,"t_fonts_ms":21.04,"fonts_ms":1.67,"t_document_ms":20.04,"open_ms":0.65,"t_loaded_ms":33.88,"t_first_draw_ms":35.97,"t_first_frame_ms":48.85,"t_editable_ms":48.85,"rss_mb":23.78,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.06,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":26.36,"t_first_redraw_ms":26.32,"t_fonts_ms":12.96,"fonts_ms":1.69,"t_document_ms":11.94,"open_ms":0.66,"t_loaded_ms":25.77,"t_first_draw_ms":27.74,"t_first_frame_ms":40.52,"t_editable_ms":40.52,"rss_mb":23.63,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.24,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":27.37,"t_first_redraw_ms":27.31,"t_fonts_ms":13.20,"fonts_ms":1.73,"t_document_ms":12.14,"open_ms":0.65,"t_loaded_ms":26.71,"t_first_draw_ms":28.81,"t_first_frame_ms":42.77,"t_editable_ms":42.77,"rss_mb":23.77,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.39,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.88,"t_first_redraw_ms":34.84,"t_fonts_ms":21.25,"fonts_ms":1.68,"t_document_ms":20.24,"open_ms":0.64,"t_loaded_ms":34.28,"t_first_draw_ms":36.26,"t_first_frame_ms":48.99,"t_editable_ms":48.99,"rss_mb":24.11,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.92,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":35.77,"t_first_redraw_ms":35.72,"t_fonts_ms":21.83,"fonts_ms":1.69,"t_document_ms":20.78,"open_ms":0.64,"t_loaded_ms":35.12,"t_first_draw_ms":37.21,"t_first_frame_ms":50.28,"t_editable_ms":50.28,"rss_mb":23.84,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":20.24,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":35.88,"t_first_redraw_ms":35.83,"t_fonts_ms":22.22,"fonts_ms":1.77,"t_document_ms":21.12,"open_ms":0.66,"t_loaded_ms":35.24,"t_first_draw_ms":37.27,"t_first_frame_ms":50.14,"t_editable_ms":50.14,"rss_mb":23.89,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.57,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":35.13,"t_first_redraw_ms":35.09,"t_fonts_ms":21.42,"fonts_ms":1.65,"t_document_ms":20.42,"open_ms":0.65,"t_loaded_ms":34.51,"t_first_draw_ms":36.54,"t_first_frame_ms":49.51,"t_editable_ms":49.51,"rss_mb":23.68,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.38,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":34.79,"t_first_redraw_ms":34.75,"t_fonts_ms":21.24,"fonts_ms":1.67,"t_document_ms":20.25,"open_ms":0.67,"t_loaded_ms":34.19,"t_first_draw_ms":36.22,"t_first_frame_ms":49.16,"t_editable_ms":49.16,"rss_mb":24.05,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
