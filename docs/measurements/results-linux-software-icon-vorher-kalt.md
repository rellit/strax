# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label icon-vorher-kalt --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Programm | 22783056 Bytes, `target/bench-bin/strax-775685e` (`--binary`) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 19.4 | 19.9 | 11.0 | 19.9 | 19.9 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 20.3 | 20.8 | 11.9 | 20.8 | 20.8 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 21.3 | 22.1 | 12.9 | 22.5 | 21.8 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 34.8 | 35.9 | 26.4 | 36.1 | 35.9 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 34.9 | 35.9 | 26.4 | 36.2 | 35.9 |
| `t_loaded_ms` | Dokument in der Oberfläche | 34.2 | 35.3 | 25.8 | 35.6 | 35.3 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 36.2 | 37.3 | 27.8 | 37.6 | 37.3 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 49.1 | 50.1 | 40.7 | 50.5 | 50.1 |
| `t_editable_ms` | editierbar | 49.1 | 50.1 | 40.7 | 50.5 | 50.1 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.7 | 2.0 | 1.6 | 2.4 | 1.7 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.7 | 0.7 | 0.6 | 0.7 | 0.6 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.9 | 24.0 | 23.6 | 24.1 | 24.0 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 49.1 ms – erreicht; p95 50.1 ms – erreicht. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.91,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":35.90,"t_first_redraw_ms":35.86,"t_fonts_ms":21.79,"fonts_ms":1.68,"t_document_ms":20.75,"open_ms":0.63,"t_loaded_ms":35.31,"t_first_draw_ms":37.30,"t_first_frame_ms":50.08,"t_editable_ms":50.08,"rss_mb":24.00,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.66,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":35.21,"t_first_redraw_ms":35.17,"t_fonts_ms":21.61,"fonts_ms":1.77,"t_document_ms":20.50,"open_ms":0.63,"t_loaded_ms":34.63,"t_first_draw_ms":36.65,"t_first_frame_ms":49.44,"t_editable_ms":49.44,"rss_mb":23.89,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.87,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":35.40,"t_first_redraw_ms":35.36,"t_fonts_ms":22.47,"fonts_ms":2.41,"t_document_ms":20.73,"open_ms":0.65,"t_loaded_ms":34.82,"t_first_draw_ms":36.78,"t_first_frame_ms":49.71,"t_editable_ms":49.71,"rss_mb":24.12,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.68,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.97,"t_first_redraw_ms":34.93,"t_fonts_ms":21.70,"fonts_ms":1.82,"t_document_ms":20.54,"open_ms":0.64,"t_loaded_ms":34.38,"t_first_draw_ms":36.38,"t_first_frame_ms":49.19,"t_editable_ms":49.19,"rss_mb":23.68,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":16.99,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":32.41,"t_first_redraw_ms":32.37,"t_fonts_ms":18.84,"fonts_ms":1.67,"t_document_ms":17.85,"open_ms":0.66,"t_loaded_ms":31.80,"t_first_draw_ms":33.78,"t_first_frame_ms":46.74,"t_editable_ms":46.74,"rss_mb":23.97,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.43,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.89,"t_first_redraw_ms":34.85,"t_fonts_ms":21.26,"fonts_ms":1.63,"t_document_ms":20.26,"open_ms":0.63,"t_loaded_ms":34.22,"t_first_draw_ms":36.36,"t_first_frame_ms":49.51,"t_editable_ms":49.51,"rss_mb":23.62,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.49,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":34.71,"t_first_redraw_ms":34.67,"t_fonts_ms":21.36,"fonts_ms":1.67,"t_document_ms":20.37,"open_ms":0.66,"t_loaded_ms":34.13,"t_first_draw_ms":36.10,"t_first_frame_ms":48.76,"t_editable_ms":48.76,"rss_mb":23.96,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.35,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":34.51,"t_first_redraw_ms":34.46,"t_fonts_ms":21.21,"fonts_ms":1.67,"t_document_ms":20.21,"open_ms":0.65,"t_loaded_ms":33.91,"t_first_draw_ms":35.90,"t_first_frame_ms":48.78,"t_editable_ms":48.78,"rss_mb":23.66,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.47,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":34.78,"t_first_redraw_ms":34.74,"t_fonts_ms":21.31,"fonts_ms":1.65,"t_document_ms":20.30,"open_ms":0.63,"t_loaded_ms":34.18,"t_first_draw_ms":36.16,"t_first_frame_ms":48.98,"t_editable_ms":48.98,"rss_mb":23.67,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.36,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":35.06,"t_first_redraw_ms":35.01,"t_fonts_ms":21.20,"fonts_ms":1.67,"t_document_ms":20.19,"open_ms":0.63,"t_loaded_ms":34.46,"t_first_draw_ms":36.44,"t_first_frame_ms":49.51,"t_editable_ms":49.51,"rss_mb":23.95,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.47,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.85,"t_first_redraw_ms":34.81,"t_fonts_ms":21.35,"fonts_ms":1.69,"t_document_ms":20.32,"open_ms":0.64,"t_loaded_ms":34.27,"t_first_draw_ms":36.26,"t_first_frame_ms":49.14,"t_editable_ms":49.14,"rss_mb":23.93,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.45,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":35.16,"t_first_redraw_ms":35.12,"t_fonts_ms":21.30,"fonts_ms":1.64,"t_document_ms":20.32,"open_ms":0.65,"t_loaded_ms":34.53,"t_first_draw_ms":36.58,"t_first_frame_ms":49.56,"t_editable_ms":49.56,"rss_mb":23.77,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.40,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.81,"t_first_redraw_ms":34.77,"t_fonts_ms":21.34,"fonts_ms":1.75,"t_document_ms":20.25,"open_ms":0.65,"t_loaded_ms":34.22,"t_first_draw_ms":36.23,"t_first_frame_ms":49.02,"t_editable_ms":49.02,"rss_mb":23.59,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.91,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":35.79,"t_first_redraw_ms":35.75,"t_fonts_ms":21.77,"fonts_ms":1.65,"t_document_ms":20.77,"open_ms":0.65,"t_loaded_ms":35.18,"t_first_draw_ms":37.16,"t_first_frame_ms":50.14,"t_editable_ms":50.14,"rss_mb":23.98,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.91,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":36.17,"t_first_redraw_ms":36.13,"t_fonts_ms":22.07,"fonts_ms":1.98,"t_document_ms":20.76,"open_ms":0.65,"t_loaded_ms":35.59,"t_first_draw_ms":37.57,"t_first_frame_ms":50.53,"t_editable_ms":50.53,"rss_mb":23.72,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.33,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.67,"t_first_redraw_ms":34.63,"t_fonts_ms":21.20,"fonts_ms":1.67,"t_document_ms":20.18,"open_ms":0.64,"t_loaded_ms":34.08,"t_first_draw_ms":36.06,"t_first_frame_ms":48.92,"t_editable_ms":48.92,"rss_mb":23.94,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.28,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.52,"t_first_redraw_ms":34.48,"t_fonts_ms":21.10,"fonts_ms":1.63,"t_document_ms":20.15,"open_ms":0.67,"t_loaded_ms":33.93,"t_first_draw_ms":35.91,"t_first_frame_ms":48.82,"t_editable_ms":48.82,"rss_mb":23.78,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.04,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":26.40,"t_first_redraw_ms":26.36,"t_fonts_ms":12.91,"fonts_ms":1.68,"t_document_ms":11.89,"open_ms":0.63,"t_loaded_ms":25.80,"t_first_draw_ms":27.80,"t_first_frame_ms":40.67,"t_editable_ms":40.67,"rss_mb":23.75,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.44,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.86,"t_first_redraw_ms":34.83,"t_fonts_ms":21.29,"fonts_ms":1.64,"t_document_ms":20.31,"open_ms":0.65,"t_loaded_ms":34.27,"t_first_draw_ms":36.24,"t_first_frame_ms":49.11,"t_editable_ms":49.11,"rss_mb":23.92,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.30,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":34.65,"t_first_redraw_ms":34.61,"t_fonts_ms":21.16,"fonts_ms":1.66,"t_document_ms":20.16,"open_ms":0.65,"t_loaded_ms":34.03,"t_first_draw_ms":36.07,"t_first_frame_ms":49.00,"t_editable_ms":49.00,"rss_mb":23.85,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
