# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m14-kalt-ohne-ordner --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-03 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über X11 (`DISPLAY=:78`) |
| Renderer | tiny-skia (angefordert: software) |
| wgpu-Backend | – |
| Adapter | – (Quelle: –) |
| Schrift | JetBrains Mono |
| Oberflächenschrift | Adwaita Sans |
| t0-Quelle | harness |
| Datei | `testdata/generated/utf8-100k.txt` (102402 Bytes, 1475 Zeilen) |
| Sitzung | keine (eigener leerer Datenordner) |
| Einstellungen | settings.toml aus der Vorlage, unverändert (eigener Ordner unter `target/`) |
| Läufe | 20 |
| Programm | 22403632 Bytes, Commit ac1299b |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 19.5 | 20.1 | 11.3 | 20.4 | 20.4 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 20.4 | 20.9 | 12.2 | 21.3 | 21.3 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 21.3 | 22.2 | 13.1 | 22.7 | 22.2 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 34.3 | 36.1 | 25.9 | 37.7 | 36.1 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 34.3 | 36.1 | 25.9 | 37.7 | 36.1 |
| `t_loaded_ms` | Dokument in der Oberfläche | 33.8 | 35.6 | 25.4 | 37.2 | 35.6 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 35.7 | 37.5 | 27.3 | 39.1 | 37.5 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 48.5 | 50.3 | 40.1 | 51.9 | 50.3 |
| `t_editable_ms` | editierbar | 48.5 | 50.3 | 40.1 | 51.9 | 50.3 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.6 | 1.6 | 1.5 | 2.4 | 1.6 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.7 | 0.7 | 0.6 | 0.7 | 0.7 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.5 | 23.6 | 23.3 | 23.8 | 23.3 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 48.5 ms – erreicht; p95 50.3 ms – erreicht. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":20.42,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":36.14,"t_first_redraw_ms":36.11,"t_fonts_ms":22.24,"fonts_ms":1.62,"t_document_ms":21.32,"open_ms":0.68,"t_loaded_ms":35.61,"t_first_draw_ms":37.49,"t_first_frame_ms":50.29,"t_editable_ms":50.29,"rss_mb":23.31,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.69,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":34.25,"t_first_redraw_ms":34.22,"t_fonts_ms":21.44,"fonts_ms":1.54,"t_document_ms":20.56,"open_ms":0.64,"t_loaded_ms":33.74,"t_first_draw_ms":35.58,"t_first_frame_ms":48.27,"t_editable_ms":48.27,"rss_mb":23.36,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.45,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.46,"t_first_redraw_ms":34.42,"t_fonts_ms":21.24,"fonts_ms":1.58,"t_document_ms":20.32,"open_ms":0.65,"t_loaded_ms":33.95,"t_first_draw_ms":35.83,"t_first_frame_ms":48.67,"t_editable_ms":48.67,"rss_mb":23.51,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.45,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":37.73,"t_first_redraw_ms":37.70,"t_fonts_ms":21.18,"fonts_ms":1.56,"t_document_ms":20.29,"open_ms":0.65,"t_loaded_ms":37.23,"t_first_draw_ms":39.10,"t_first_frame_ms":51.87,"t_editable_ms":51.87,"rss_mb":23.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.80,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":34.53,"t_first_redraw_ms":34.49,"t_fonts_ms":21.53,"fonts_ms":1.54,"t_document_ms":20.67,"open_ms":0.66,"t_loaded_ms":34.00,"t_first_draw_ms":35.93,"t_first_frame_ms":48.73,"t_editable_ms":48.73,"rss_mb":23.48,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.67,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":34.40,"t_first_redraw_ms":34.37,"t_fonts_ms":21.43,"fonts_ms":1.56,"t_document_ms":20.55,"open_ms":0.67,"t_loaded_ms":33.87,"t_first_draw_ms":35.75,"t_first_frame_ms":48.62,"t_editable_ms":48.62,"rss_mb":23.43,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.59,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.23,"t_first_redraw_ms":34.20,"t_fonts_ms":21.32,"fonts_ms":1.54,"t_document_ms":20.46,"open_ms":0.65,"t_loaded_ms":33.71,"t_first_draw_ms":35.61,"t_first_frame_ms":48.33,"t_editable_ms":48.33,"rss_mb":23.63,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.28,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":25.97,"t_first_redraw_ms":25.93,"t_fonts_ms":13.06,"fonts_ms":1.59,"t_document_ms":12.16,"open_ms":0.67,"t_loaded_ms":25.43,"t_first_draw_ms":27.32,"t_first_frame_ms":40.19,"t_editable_ms":40.19,"rss_mb":23.59,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.37,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":25.93,"t_first_redraw_ms":25.90,"t_fonts_ms":13.12,"fonts_ms":1.55,"t_document_ms":12.22,"open_ms":0.64,"t_loaded_ms":25.42,"t_first_draw_ms":27.29,"t_first_frame_ms":40.06,"t_editable_ms":40.06,"rss_mb":23.40,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.65,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":26.37,"t_first_redraw_ms":26.33,"t_fonts_ms":13.40,"fonts_ms":1.55,"t_document_ms":12.52,"open_ms":0.66,"t_loaded_ms":25.80,"t_first_draw_ms":27.73,"t_first_frame_ms":40.63,"t_editable_ms":40.63,"rss_mb":23.65,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.78,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":34.90,"t_first_redraw_ms":34.86,"t_fonts_ms":21.49,"fonts_ms":1.51,"t_document_ms":20.62,"open_ms":0.63,"t_loaded_ms":34.38,"t_first_draw_ms":36.24,"t_first_frame_ms":49.12,"t_editable_ms":49.12,"rss_mb":23.50,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.59,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.22,"t_first_redraw_ms":34.18,"t_fonts_ms":21.32,"fonts_ms":1.55,"t_document_ms":20.46,"open_ms":0.67,"t_loaded_ms":33.71,"t_first_draw_ms":35.58,"t_first_frame_ms":48.41,"t_editable_ms":48.41,"rss_mb":23.36,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.41,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.21,"t_first_redraw_ms":34.16,"t_fonts_ms":21.15,"fonts_ms":1.55,"t_document_ms":20.27,"open_ms":0.65,"t_loaded_ms":33.66,"t_first_draw_ms":35.59,"t_first_frame_ms":48.39,"t_editable_ms":48.39,"rss_mb":23.46,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.91,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.60,"t_first_redraw_ms":34.56,"t_fonts_ms":21.65,"fonts_ms":1.54,"t_document_ms":20.79,"open_ms":0.65,"t_loaded_ms":34.07,"t_first_draw_ms":36.00,"t_first_frame_ms":48.89,"t_editable_ms":48.89,"rss_mb":23.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.43,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":34.07,"t_first_redraw_ms":34.04,"t_fonts_ms":21.18,"fonts_ms":1.55,"t_document_ms":20.29,"open_ms":0.64,"t_loaded_ms":33.55,"t_first_draw_ms":35.43,"t_first_frame_ms":48.27,"t_editable_ms":48.27,"rss_mb":23.79,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.65,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.45,"t_first_redraw_ms":34.41,"t_fonts_ms":21.49,"fonts_ms":1.63,"t_document_ms":20.54,"open_ms":0.65,"t_loaded_ms":33.94,"t_first_draw_ms":35.87,"t_first_frame_ms":48.60,"t_editable_ms":48.60,"rss_mb":23.44,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.06,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":33.82,"t_first_redraw_ms":33.79,"t_fonts_ms":20.77,"fonts_ms":1.53,"t_document_ms":19.91,"open_ms":0.65,"t_loaded_ms":33.29,"t_first_draw_ms":35.20,"t_first_frame_ms":47.99,"t_editable_ms":47.99,"rss_mb":23.57,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.47,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.07,"t_first_redraw_ms":34.03,"t_fonts_ms":21.15,"fonts_ms":1.49,"t_document_ms":20.33,"open_ms":0.66,"t_loaded_ms":33.55,"t_first_draw_ms":35.45,"t_first_frame_ms":48.50,"t_editable_ms":48.50,"rss_mb":23.46,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":20.06,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":35.66,"t_first_redraw_ms":35.63,"t_fonts_ms":22.68,"fonts_ms":2.42,"t_document_ms":20.93,"open_ms":0.66,"t_loaded_ms":35.13,"t_first_draw_ms":37.03,"t_first_frame_ms":49.92,"t_editable_ms":49.92,"rss_mb":23.56,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.47,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":35.01,"t_first_redraw_ms":34.98,"t_fonts_ms":21.19,"fonts_ms":1.52,"t_document_ms":20.34,"open_ms":0.66,"t_loaded_ms":34.48,"t_first_draw_ms":36.44,"t_first_frame_ms":49.10,"t_editable_ms":49.10,"rss_mb":23.36,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
