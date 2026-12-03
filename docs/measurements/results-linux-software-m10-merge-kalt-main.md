# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m10-merge-kalt-main --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-03 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über X11 (`DISPLAY=:77`) |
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
| Programm | 21593072 Bytes, Commit 19a16db (main mit M11 und Syntax, ohne die neue Oberfläche) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 19.5 | 19.6 | 11.1 | 19.6 | 19.3 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.0 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 20.3 | 20.5 | 12.0 | 20.5 | 20.1 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 21.2 | 21.3 | 12.9 | 21.4 | 21.0 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 33.8 | 34.2 | 25.4 | 34.4 | 33.5 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 33.8 | 34.2 | 25.4 | 34.4 | 33.5 |
| `t_loaded_ms` | Dokument in der Oberfläche | 33.6 | 34.0 | 25.2 | 34.2 | 33.3 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 35.5 | 35.8 | 27.1 | 36.0 | 35.1 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 44.5 | 45.1 | 36.2 | 45.3 | 44.3 |
| `t_editable_ms` | editierbar | 44.5 | 45.1 | 36.2 | 45.3 | 44.3 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.6 | 1.6 | 1.5 | 1.6 | 1.6 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.6 | 0.7 | 0.6 | 0.7 | 0.7 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 22.5 | 22.6 | 22.3 | 22.7 | 22.6 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 44.5 ms – erreicht; p95 45.1 ms – erreicht. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.27,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":33.47,"t_first_redraw_ms":33.45,"t_fonts_ms":21.01,"fonts_ms":1.55,"t_document_ms":20.13,"open_ms":0.65,"t_loaded_ms":33.29,"t_first_draw_ms":35.15,"t_first_frame_ms":44.33,"t_editable_ms":44.33,"rss_mb":22.62,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.48,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":33.91,"t_first_redraw_ms":33.89,"t_fonts_ms":21.21,"fonts_ms":1.54,"t_document_ms":20.33,"open_ms":0.64,"t_loaded_ms":33.71,"t_first_draw_ms":35.57,"t_first_frame_ms":44.57,"t_editable_ms":44.57,"rss_mb":22.57,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.52,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":33.82,"t_first_redraw_ms":33.80,"t_fonts_ms":21.27,"fonts_ms":1.58,"t_document_ms":20.36,"open_ms":0.64,"t_loaded_ms":33.64,"t_first_draw_ms":35.47,"t_first_frame_ms":44.50,"t_editable_ms":44.50,"rss_mb":22.29,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.63,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.19,"t_first_redraw_ms":34.17,"t_fonts_ms":21.38,"fonts_ms":1.58,"t_document_ms":20.48,"open_ms":0.64,"t_loaded_ms":34.01,"t_first_draw_ms":35.83,"t_first_frame_ms":45.06,"t_editable_ms":45.06,"rss_mb":22.29,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.18,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":25.58,"t_first_redraw_ms":25.56,"t_fonts_ms":12.95,"fonts_ms":1.57,"t_document_ms":12.05,"open_ms":0.66,"t_loaded_ms":25.40,"t_first_draw_ms":27.22,"t_first_frame_ms":36.18,"t_editable_ms":36.18,"rss_mb":22.59,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.62,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":33.84,"t_first_redraw_ms":33.83,"t_fonts_ms":21.34,"fonts_ms":1.55,"t_document_ms":20.46,"open_ms":0.64,"t_loaded_ms":33.67,"t_first_draw_ms":35.51,"t_first_frame_ms":44.65,"t_editable_ms":44.65,"rss_mb":22.54,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.50,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":33.71,"t_first_redraw_ms":33.69,"t_fonts_ms":21.24,"fonts_ms":1.56,"t_document_ms":20.34,"open_ms":0.64,"t_loaded_ms":33.53,"t_first_draw_ms":35.38,"t_first_frame_ms":44.47,"t_editable_ms":44.47,"rss_mb":22.59,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.11,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":25.43,"t_first_redraw_ms":25.41,"t_fonts_ms":12.86,"fonts_ms":1.56,"t_document_ms":12.01,"open_ms":0.67,"t_loaded_ms":25.25,"t_first_draw_ms":27.13,"t_first_frame_ms":36.17,"t_editable_ms":36.17,"rss_mb":22.58,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.51,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":33.79,"t_first_redraw_ms":33.77,"t_fonts_ms":21.25,"fonts_ms":1.53,"t_document_ms":20.40,"open_ms":0.67,"t_loaded_ms":33.60,"t_first_draw_ms":35.47,"t_first_frame_ms":45.29,"t_editable_ms":45.29,"rss_mb":22.40,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.48,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.37,"t_first_redraw_ms":34.35,"t_fonts_ms":21.25,"fonts_ms":1.58,"t_document_ms":20.33,"open_ms":0.64,"t_loaded_ms":34.19,"t_first_draw_ms":36.03,"t_first_frame_ms":45.14,"t_editable_ms":45.14,"rss_mb":22.48,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.59,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":33.84,"t_first_redraw_ms":33.82,"t_fonts_ms":21.34,"fonts_ms":1.55,"t_document_ms":20.44,"open_ms":0.64,"t_loaded_ms":33.65,"t_first_draw_ms":35.49,"t_first_frame_ms":44.63,"t_editable_ms":44.63,"rss_mb":22.66,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.47,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":33.98,"t_first_redraw_ms":33.96,"t_fonts_ms":21.22,"fonts_ms":1.54,"t_document_ms":20.35,"open_ms":0.66,"t_loaded_ms":33.79,"t_first_draw_ms":35.72,"t_first_frame_ms":44.75,"t_editable_ms":44.75,"rss_mb":22.27,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.45,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":33.79,"t_first_redraw_ms":33.77,"t_fonts_ms":21.19,"fonts_ms":1.55,"t_document_ms":20.29,"open_ms":0.63,"t_loaded_ms":33.61,"t_first_draw_ms":35.45,"t_first_frame_ms":44.45,"t_editable_ms":44.45,"rss_mb":22.52,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.49,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":33.69,"t_first_redraw_ms":33.67,"t_fonts_ms":21.21,"fonts_ms":1.53,"t_document_ms":20.33,"open_ms":0.63,"t_loaded_ms":33.51,"t_first_draw_ms":35.39,"t_first_frame_ms":44.52,"t_editable_ms":44.52,"rss_mb":22.32,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.51,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":33.82,"t_first_redraw_ms":33.81,"t_fonts_ms":21.23,"fonts_ms":1.54,"t_document_ms":20.36,"open_ms":0.64,"t_loaded_ms":33.65,"t_first_draw_ms":35.50,"t_first_frame_ms":44.51,"t_editable_ms":44.51,"rss_mb":22.51,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.50,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":33.77,"t_first_redraw_ms":33.75,"t_fonts_ms":21.27,"fonts_ms":1.58,"t_document_ms":20.35,"open_ms":0.64,"t_loaded_ms":33.60,"t_first_draw_ms":35.44,"t_first_frame_ms":44.51,"t_editable_ms":44.51,"rss_mb":22.46,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.39,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":34.06,"t_first_redraw_ms":34.04,"t_fonts_ms":21.15,"fonts_ms":1.57,"t_document_ms":20.23,"open_ms":0.63,"t_loaded_ms":33.89,"t_first_draw_ms":35.71,"t_first_frame_ms":44.80,"t_editable_ms":44.80,"rss_mb":22.36,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.42,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.03,"t_first_redraw_ms":34.01,"t_fonts_ms":21.15,"fonts_ms":1.56,"t_document_ms":20.30,"open_ms":0.66,"t_loaded_ms":33.85,"t_first_draw_ms":35.69,"t_first_frame_ms":45.06,"t_editable_ms":45.06,"rss_mb":22.64,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.47,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":33.73,"t_first_redraw_ms":33.71,"t_fonts_ms":21.26,"fonts_ms":1.58,"t_document_ms":20.33,"open_ms":0.64,"t_loaded_ms":33.55,"t_first_draw_ms":35.40,"t_first_frame_ms":44.52,"t_editable_ms":44.52,"rss_mb":22.44,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.54,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.14,"t_first_redraw_ms":34.12,"t_fonts_ms":21.28,"fonts_ms":1.54,"t_document_ms":20.40,"open_ms":0.66,"t_loaded_ms":33.95,"t_first_draw_ms":35.79,"t_first_frame_ms":44.90,"t_editable_ms":44.90,"rss_mb":22.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
