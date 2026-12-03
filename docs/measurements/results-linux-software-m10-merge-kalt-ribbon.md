# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m10-merge-kalt-ribbon --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Programm | 21925424 Bytes, Commit 7781c54 (M10/M12 mit main zusammengeführt) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 19.5 | 19.8 | 11.3 | 19.9 | 19.9 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 20.4 | 20.8 | 12.1 | 20.8 | 20.8 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 21.3 | 21.6 | 13.0 | 21.8 | 21.8 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 34.2 | 34.6 | 26.0 | 34.7 | 34.6 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 34.3 | 34.7 | 26.0 | 34.7 | 34.7 |
| `t_loaded_ms` | Dokument in der Oberfläche | 33.7 | 34.1 | 25.5 | 34.2 | 34.1 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 35.6 | 36.0 | 27.5 | 36.2 | 36.0 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 48.3 | 48.9 | 40.0 | 48.9 | 48.8 |
| `t_editable_ms` | editierbar | 48.3 | 48.9 | 40.0 | 48.9 | 48.8 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.6 | 1.7 | 1.6 | 1.7 | 1.6 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.6 | 0.7 | 0.6 | 0.7 | 0.6 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.2 | 23.4 | 22.8 | 23.4 | 23.1 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 48.3 ms – erreicht; p95 48.9 ms – erreicht. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.91,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":34.67,"t_first_redraw_ms":34.64,"t_fonts_ms":21.78,"fonts_ms":1.64,"t_document_ms":20.78,"open_ms":0.64,"t_loaded_ms":34.14,"t_first_draw_ms":36.04,"t_first_frame_ms":48.80,"t_editable_ms":48.80,"rss_mb":23.06,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.53,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":34.58,"t_first_redraw_ms":34.54,"t_fonts_ms":21.37,"fonts_ms":1.64,"t_document_ms":20.38,"open_ms":0.63,"t_loaded_ms":34.05,"t_first_draw_ms":35.99,"t_first_frame_ms":48.94,"t_editable_ms":48.94,"rss_mb":23.23,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.52,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.36,"t_first_redraw_ms":34.33,"t_fonts_ms":21.34,"fonts_ms":1.62,"t_document_ms":20.36,"open_ms":0.64,"t_loaded_ms":33.83,"t_first_draw_ms":35.71,"t_first_frame_ms":48.43,"t_editable_ms":48.43,"rss_mb":23.27,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.27,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":26.03,"t_first_redraw_ms":26.00,"t_fonts_ms":13.03,"fonts_ms":1.58,"t_document_ms":12.11,"open_ms":0.64,"t_loaded_ms":25.53,"t_first_draw_ms":27.47,"t_first_frame_ms":39.97,"t_editable_ms":39.97,"rss_mb":22.83,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.81,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":34.56,"t_first_redraw_ms":34.53,"t_fonts_ms":21.61,"fonts_ms":1.60,"t_document_ms":20.76,"open_ms":0.72,"t_loaded_ms":34.04,"t_first_draw_ms":35.97,"t_first_frame_ms":48.65,"t_editable_ms":48.65,"rss_mb":23.17,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.65,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.32,"t_first_redraw_ms":34.28,"t_fonts_ms":21.45,"fonts_ms":1.59,"t_document_ms":20.53,"open_ms":0.67,"t_loaded_ms":33.80,"t_first_draw_ms":35.71,"t_first_frame_ms":48.36,"t_editable_ms":48.36,"rss_mb":23.05,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.44,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":34.57,"t_first_redraw_ms":34.54,"t_fonts_ms":21.26,"fonts_ms":1.62,"t_document_ms":20.29,"open_ms":0.65,"t_loaded_ms":34.07,"t_first_draw_ms":35.99,"t_first_frame_ms":48.60,"t_editable_ms":48.60,"rss_mb":23.04,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":18.78,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":33.59,"t_first_redraw_ms":33.56,"t_fonts_ms":20.61,"fonts_ms":1.65,"t_document_ms":19.63,"open_ms":0.64,"t_loaded_ms":33.07,"t_first_draw_ms":34.93,"t_first_frame_ms":47.55,"t_editable_ms":47.55,"rss_mb":23.29,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.36,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.10,"t_first_redraw_ms":34.07,"t_fonts_ms":21.16,"fonts_ms":1.62,"t_document_ms":20.21,"open_ms":0.65,"t_loaded_ms":33.59,"t_first_draw_ms":35.59,"t_first_frame_ms":48.27,"t_editable_ms":48.27,"rss_mb":23.24,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.49,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.26,"t_first_redraw_ms":34.22,"t_fonts_ms":21.25,"fonts_ms":1.58,"t_document_ms":20.32,"open_ms":0.63,"t_loaded_ms":33.73,"t_first_draw_ms":35.59,"t_first_frame_ms":48.24,"t_editable_ms":48.24,"rss_mb":22.84,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.51,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.06,"t_first_redraw_ms":34.02,"t_fonts_ms":21.31,"fonts_ms":1.62,"t_document_ms":20.34,"open_ms":0.63,"t_loaded_ms":33.55,"t_first_draw_ms":35.41,"t_first_frame_ms":48.04,"t_editable_ms":48.04,"rss_mb":23.37,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.61,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.34,"t_first_redraw_ms":34.30,"t_fonts_ms":21.51,"fonts_ms":1.72,"t_document_ms":20.46,"open_ms":0.64,"t_loaded_ms":33.82,"t_first_draw_ms":35.72,"t_first_frame_ms":48.39,"t_editable_ms":48.39,"rss_mb":23.42,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.59,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.49,"t_first_redraw_ms":34.46,"t_fonts_ms":21.39,"fonts_ms":1.62,"t_document_ms":20.47,"open_ms":0.67,"t_loaded_ms":33.96,"t_first_draw_ms":35.86,"t_first_frame_ms":48.54,"t_editable_ms":48.54,"rss_mb":23.16,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.46,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.08,"t_first_redraw_ms":34.05,"t_fonts_ms":21.28,"fonts_ms":1.63,"t_document_ms":20.33,"open_ms":0.66,"t_loaded_ms":33.54,"t_first_draw_ms":35.48,"t_first_frame_ms":48.13,"t_editable_ms":48.13,"rss_mb":23.19,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.51,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":34.05,"t_first_redraw_ms":34.02,"t_fonts_ms":21.33,"fonts_ms":1.62,"t_document_ms":20.39,"open_ms":0.66,"t_loaded_ms":33.53,"t_first_draw_ms":35.41,"t_first_frame_ms":48.18,"t_editable_ms":48.18,"rss_mb":23.16,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.52,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.26,"t_first_redraw_ms":34.23,"t_fonts_ms":21.32,"fonts_ms":1.61,"t_document_ms":20.36,"open_ms":0.63,"t_loaded_ms":33.74,"t_first_draw_ms":35.63,"t_first_frame_ms":48.18,"t_editable_ms":48.18,"rss_mb":22.88,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.55,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.73,"t_first_redraw_ms":34.70,"t_fonts_ms":21.38,"fonts_ms":1.65,"t_document_ms":20.42,"open_ms":0.66,"t_loaded_ms":34.22,"t_first_draw_ms":36.19,"t_first_frame_ms":48.91,"t_editable_ms":48.91,"rss_mb":23.12,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.42,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.08,"t_first_redraw_ms":34.05,"t_fonts_ms":21.29,"fonts_ms":1.68,"t_document_ms":20.28,"open_ms":0.63,"t_loaded_ms":33.54,"t_first_draw_ms":35.53,"t_first_frame_ms":48.16,"t_editable_ms":48.16,"rss_mb":23.29,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.49,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":34.06,"t_first_redraw_ms":34.03,"t_fonts_ms":21.27,"fonts_ms":1.59,"t_document_ms":20.33,"open_ms":0.63,"t_loaded_ms":33.55,"t_first_draw_ms":35.41,"t_first_frame_ms":48.22,"t_editable_ms":48.22,"rss_mb":23.27,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.33,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.24,"t_first_redraw_ms":34.21,"t_fonts_ms":21.14,"fonts_ms":1.62,"t_document_ms":20.18,"open_ms":0.65,"t_loaded_ms":33.70,"t_first_draw_ms":35.60,"t_first_frame_ms":48.22,"t_editable_ms":48.22,"rss_mb":23.19,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
