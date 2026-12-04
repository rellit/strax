# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m16-vorher-kalt --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Programm | 22658512 Bytes, `target/m16-before/strax` (`--binary`) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 19.3 | 19.5 | 11.0 | 19.8 | 19.4 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 20.2 | 20.5 | 11.9 | 20.7 | 20.4 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 21.2 | 21.4 | 12.8 | 21.6 | 21.3 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 34.1 | 34.5 | 25.9 | 35.3 | 34.3 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 34.1 | 34.5 | 26.0 | 35.3 | 34.4 |
| `t_loaded_ms` | Dokument in der Oberfläche | 33.5 | 34.0 | 25.4 | 34.8 | 33.8 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 35.5 | 35.9 | 27.3 | 36.7 | 35.7 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 48.4 | 49.4 | 40.0 | 49.6 | 48.6 |
| `t_editable_ms` | editierbar | 48.4 | 49.4 | 40.0 | 49.6 | 48.6 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.6 | 1.7 | 1.6 | 1.8 | 1.6 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.7 | 0.8 | 0.7 | 0.8 | 0.7 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.6 | 23.8 | 23.4 | 23.9 | 23.5 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 48.4 ms – erreicht; p95 49.4 ms – erreicht. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.44,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":34.35,"t_first_redraw_ms":34.32,"t_fonts_ms":21.29,"fonts_ms":1.63,"t_document_ms":20.37,"open_ms":0.70,"t_loaded_ms":33.84,"t_first_draw_ms":35.74,"t_first_frame_ms":48.64,"t_editable_ms":48.64,"rss_mb":23.53,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":10.98,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":25.97,"t_first_redraw_ms":25.93,"t_fonts_ms":12.82,"fonts_ms":1.65,"t_document_ms":11.86,"open_ms":0.67,"t_loaded_ms":25.45,"t_first_draw_ms":27.32,"t_first_frame_ms":39.97,"t_editable_ms":39.97,"rss_mb":23.57,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.44,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.08,"t_first_redraw_ms":34.04,"t_fonts_ms":21.26,"fonts_ms":1.63,"t_document_ms":20.36,"open_ms":0.70,"t_loaded_ms":33.54,"t_first_draw_ms":35.44,"t_first_frame_ms":48.86,"t_editable_ms":48.86,"rss_mb":23.57,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.34,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":33.97,"t_first_redraw_ms":33.93,"t_fonts_ms":21.17,"fonts_ms":1.66,"t_document_ms":20.28,"open_ms":0.74,"t_loaded_ms":33.42,"t_first_draw_ms":35.34,"t_first_frame_ms":48.10,"t_editable_ms":48.10,"rss_mb":23.67,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.32,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.19,"t_first_redraw_ms":34.15,"t_fonts_ms":21.14,"fonts_ms":1.64,"t_document_ms":20.28,"open_ms":0.76,"t_loaded_ms":33.49,"t_first_draw_ms":35.56,"t_first_frame_ms":48.36,"t_editable_ms":48.36,"rss_mb":23.91,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.54,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.17,"t_first_redraw_ms":34.14,"t_fonts_ms":21.40,"fonts_ms":1.67,"t_document_ms":20.43,"open_ms":0.69,"t_loaded_ms":33.62,"t_first_draw_ms":35.59,"t_first_frame_ms":48.42,"t_editable_ms":48.42,"rss_mb":23.79,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.41,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.13,"t_first_redraw_ms":34.10,"t_fonts_ms":21.22,"fonts_ms":1.64,"t_document_ms":20.28,"open_ms":0.68,"t_loaded_ms":33.59,"t_first_draw_ms":35.48,"t_first_frame_ms":48.21,"t_editable_ms":48.21,"rss_mb":23.58,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.28,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":34.16,"t_first_redraw_ms":34.13,"t_fonts_ms":21.14,"fonts_ms":1.67,"t_document_ms":20.19,"open_ms":0.71,"t_loaded_ms":33.62,"t_first_draw_ms":35.51,"t_first_frame_ms":48.24,"t_editable_ms":48.24,"rss_mb":23.75,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.37,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.05,"t_first_redraw_ms":34.02,"t_fonts_ms":21.19,"fonts_ms":1.65,"t_document_ms":20.24,"open_ms":0.68,"t_loaded_ms":33.52,"t_first_draw_ms":35.43,"t_first_frame_ms":48.22,"t_editable_ms":48.22,"rss_mb":23.79,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.54,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":34.43,"t_first_redraw_ms":34.40,"t_fonts_ms":21.39,"fonts_ms":1.63,"t_document_ms":20.49,"open_ms":0.72,"t_loaded_ms":33.91,"t_first_draw_ms":35.85,"t_first_frame_ms":48.81,"t_editable_ms":48.81,"rss_mb":23.62,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.43,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":34.32,"t_first_redraw_ms":34.29,"t_fonts_ms":21.27,"fonts_ms":1.65,"t_document_ms":20.40,"open_ms":0.75,"t_loaded_ms":33.79,"t_first_draw_ms":35.67,"t_first_frame_ms":48.48,"t_editable_ms":48.48,"rss_mb":23.62,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.15,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":34.01,"t_first_redraw_ms":33.98,"t_fonts_ms":20.98,"fonts_ms":1.65,"t_document_ms":20.05,"open_ms":0.70,"t_loaded_ms":33.50,"t_first_draw_ms":35.38,"t_first_frame_ms":48.50,"t_editable_ms":48.50,"rss_mb":23.59,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.04,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":35.34,"t_first_redraw_ms":35.31,"t_fonts_ms":20.89,"fonts_ms":1.66,"t_document_ms":19.91,"open_ms":0.67,"t_loaded_ms":34.81,"t_first_draw_ms":36.70,"t_first_frame_ms":49.57,"t_editable_ms":49.57,"rss_mb":23.60,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.29,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.10,"t_first_redraw_ms":34.05,"t_fonts_ms":21.12,"fonts_ms":1.64,"t_document_ms":20.21,"open_ms":0.71,"t_loaded_ms":33.53,"t_first_draw_ms":35.72,"t_first_frame_ms":49.35,"t_editable_ms":49.35,"rss_mb":23.42,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.25,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":33.88,"t_first_redraw_ms":33.85,"t_fonts_ms":21.07,"fonts_ms":1.65,"t_document_ms":20.11,"open_ms":0.67,"t_loaded_ms":33.35,"t_first_draw_ms":35.33,"t_first_frame_ms":48.00,"t_editable_ms":48.00,"rss_mb":23.70,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.36,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.02,"t_first_redraw_ms":33.99,"t_fonts_ms":21.19,"fonts_ms":1.65,"t_document_ms":20.23,"open_ms":0.67,"t_loaded_ms":33.47,"t_first_draw_ms":35.39,"t_first_frame_ms":48.13,"t_editable_ms":48.13,"rss_mb":23.71,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.30,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.51,"t_first_redraw_ms":34.47,"t_fonts_ms":21.27,"fonts_ms":1.78,"t_document_ms":20.20,"open_ms":0.69,"t_loaded_ms":33.97,"t_first_draw_ms":35.90,"t_first_frame_ms":48.63,"t_editable_ms":48.63,"rss_mb":23.64,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.20,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":33.90,"t_first_redraw_ms":33.86,"t_fonts_ms":21.02,"fonts_ms":1.63,"t_document_ms":20.07,"open_ms":0.67,"t_loaded_ms":33.35,"t_first_draw_ms":35.27,"t_first_frame_ms":47.90,"t_editable_ms":47.90,"rss_mb":23.78,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.28,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":33.99,"t_first_redraw_ms":33.96,"t_fonts_ms":21.09,"fonts_ms":1.63,"t_document_ms":20.15,"open_ms":0.67,"t_loaded_ms":33.49,"t_first_draw_ms":35.35,"t_first_frame_ms":48.33,"t_editable_ms":48.33,"rss_mb":23.75,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.76,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.44,"t_first_redraw_ms":34.41,"t_fonts_ms":21.58,"fonts_ms":1.64,"t_document_ms":20.71,"open_ms":0.75,"t_loaded_ms":33.92,"t_first_draw_ms":35.80,"t_first_frame_ms":48.61,"t_editable_ms":48.61,"rss_mb":23.40,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
