# Startzeit: linux / software

> **Zwischenstand, Commit e911423:** Der 1-px-Fensterrand unter Linux war hier noch ein Container mit Rand über dem ganzen Fenster. Der kostete den Software-Renderer im ersten Bild rund 2 ms; danach als vier dünne Flächen gezeichnet. Ursprüngliches Label `m16-kalt`, umbenannt. Vergleich: `results-linux-software-m16-vorher*.md`, Endstand: `results-linux-software-m16*.md`.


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
| Programm | 22781712 Bytes, Commit e911423 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 19.3 | 19.6 | 19.1 | 19.7 | 19.7 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.0 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 20.2 | 20.4 | 20.0 | 20.6 | 20.6 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 21.1 | 21.4 | 20.9 | 21.6 | 21.6 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 34.5 | 34.9 | 34.3 | 35.4 | 35.4 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 34.5 | 34.9 | 34.4 | 35.4 | 35.4 |
| `t_loaded_ms` | Dokument in der Oberfläche | 33.9 | 34.3 | 33.8 | 34.8 | 34.8 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 35.9 | 36.3 | 35.8 | 36.8 | 36.8 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 50.9 | 51.7 | 50.6 | 52.0 | 52.0 |
| `t_editable_ms` | editierbar | 50.9 | 51.7 | 50.6 | 52.0 | 52.0 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.6 | 1.7 | 1.6 | 1.7 | 1.7 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.7 | 0.7 | 0.7 | 0.8 | 0.8 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.8 | 24.0 | 23.6 | 24.1 | 23.8 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 50.9 ms – erreicht; p95 51.7 ms – erreicht. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.66,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":35.42,"t_first_redraw_ms":35.38,"t_fonts_ms":21.55,"fonts_ms":1.68,"t_document_ms":20.64,"open_ms":0.75,"t_loaded_ms":34.80,"t_first_draw_ms":36.83,"t_first_frame_ms":52.01,"t_editable_ms":52.01,"rss_mb":23.77,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.55,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.94,"t_first_redraw_ms":34.90,"t_fonts_ms":21.35,"fonts_ms":1.63,"t_document_ms":20.41,"open_ms":0.67,"t_loaded_ms":34.31,"t_first_draw_ms":36.34,"t_first_frame_ms":51.69,"t_editable_ms":51.69,"rss_mb":24.02,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.27,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.59,"t_first_redraw_ms":34.55,"t_fonts_ms":21.10,"fonts_ms":1.64,"t_document_ms":20.21,"open_ms":0.70,"t_loaded_ms":34.01,"t_first_draw_ms":35.98,"t_first_frame_ms":50.81,"t_editable_ms":50.81,"rss_mb":23.74,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.26,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":34.46,"t_first_redraw_ms":34.42,"t_fonts_ms":21.05,"fonts_ms":1.61,"t_document_ms":20.15,"open_ms":0.66,"t_loaded_ms":33.87,"t_first_draw_ms":35.83,"t_first_frame_ms":50.85,"t_editable_ms":50.85,"rss_mb":23.79,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.24,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.64,"t_first_redraw_ms":34.59,"t_fonts_ms":21.03,"fonts_ms":1.59,"t_document_ms":20.17,"open_ms":0.72,"t_loaded_ms":34.05,"t_first_draw_ms":36.05,"t_first_frame_ms":50.98,"t_editable_ms":50.98,"rss_mb":23.89,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.29,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.44,"t_first_redraw_ms":34.41,"t_fonts_ms":21.09,"fonts_ms":1.61,"t_document_ms":20.19,"open_ms":0.70,"t_loaded_ms":33.85,"t_first_draw_ms":35.82,"t_first_frame_ms":50.69,"t_editable_ms":50.69,"rss_mb":23.67,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.23,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.41,"t_first_redraw_ms":34.37,"t_fonts_ms":21.04,"fonts_ms":1.62,"t_document_ms":20.12,"open_ms":0.69,"t_loaded_ms":33.83,"t_first_draw_ms":35.80,"t_first_frame_ms":50.83,"t_editable_ms":50.83,"rss_mb":23.84,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.21,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":34.50,"t_first_redraw_ms":34.46,"t_fonts_ms":21.03,"fonts_ms":1.62,"t_document_ms":20.15,"open_ms":0.74,"t_loaded_ms":33.91,"t_first_draw_ms":35.88,"t_first_frame_ms":50.93,"t_editable_ms":50.93,"rss_mb":23.88,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.26,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.75,"t_first_redraw_ms":34.70,"t_fonts_ms":21.05,"fonts_ms":1.63,"t_document_ms":20.11,"open_ms":0.66,"t_loaded_ms":34.15,"t_first_draw_ms":36.12,"t_first_frame_ms":51.54,"t_editable_ms":51.54,"rss_mb":23.88,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.21,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":34.42,"t_first_redraw_ms":34.38,"t_fonts_ms":21.01,"fonts_ms":1.62,"t_document_ms":20.11,"open_ms":0.69,"t_loaded_ms":33.84,"t_first_draw_ms":35.81,"t_first_frame_ms":50.62,"t_editable_ms":50.62,"rss_mb":24.14,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.28,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":34.54,"t_first_redraw_ms":34.51,"t_fonts_ms":21.06,"fonts_ms":1.61,"t_document_ms":20.17,"open_ms":0.69,"t_loaded_ms":33.96,"t_first_draw_ms":35.92,"t_first_frame_ms":50.91,"t_editable_ms":50.91,"rss_mb":23.66,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.29,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.63,"t_first_redraw_ms":34.59,"t_fonts_ms":21.11,"fonts_ms":1.63,"t_document_ms":20.19,"open_ms":0.69,"t_loaded_ms":34.05,"t_first_draw_ms":36.06,"t_first_frame_ms":51.12,"t_editable_ms":51.12,"rss_mb":23.77,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.28,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.52,"t_first_redraw_ms":34.48,"t_fonts_ms":21.20,"fonts_ms":1.74,"t_document_ms":20.19,"open_ms":0.72,"t_loaded_ms":33.90,"t_first_draw_ms":35.95,"t_first_frame_ms":50.81,"t_editable_ms":50.81,"rss_mb":23.81,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.12,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.49,"t_first_redraw_ms":34.45,"t_fonts_ms":20.93,"fonts_ms":1.63,"t_document_ms":20.01,"open_ms":0.67,"t_loaded_ms":33.91,"t_first_draw_ms":35.91,"t_first_frame_ms":50.78,"t_editable_ms":50.78,"rss_mb":23.90,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.29,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":34.61,"t_first_redraw_ms":34.57,"t_fonts_ms":21.09,"fonts_ms":1.62,"t_document_ms":20.20,"open_ms":0.68,"t_loaded_ms":34.03,"t_first_draw_ms":35.99,"t_first_frame_ms":50.94,"t_editable_ms":50.94,"rss_mb":23.73,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.24,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.44,"t_first_redraw_ms":34.40,"t_fonts_ms":21.04,"fonts_ms":1.62,"t_document_ms":20.15,"open_ms":0.71,"t_loaded_ms":33.86,"t_first_draw_ms":35.83,"t_first_frame_ms":50.78,"t_editable_ms":50.78,"rss_mb":23.69,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.25,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.37,"t_first_redraw_ms":34.33,"t_fonts_ms":21.03,"fonts_ms":1.61,"t_document_ms":20.14,"open_ms":0.67,"t_loaded_ms":33.79,"t_first_draw_ms":35.79,"t_first_frame_ms":50.71,"t_editable_ms":50.71,"rss_mb":23.81,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.28,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.49,"t_first_redraw_ms":34.45,"t_fonts_ms":21.10,"fonts_ms":1.64,"t_document_ms":20.17,"open_ms":0.68,"t_loaded_ms":33.91,"t_first_draw_ms":35.87,"t_first_frame_ms":50.89,"t_editable_ms":50.89,"rss_mb":23.64,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.23,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":34.79,"t_first_redraw_ms":34.75,"t_fonts_ms":21.04,"fonts_ms":1.64,"t_document_ms":20.14,"open_ms":0.70,"t_loaded_ms":34.19,"t_first_draw_ms":36.18,"t_first_frame_ms":51.21,"t_editable_ms":51.21,"rss_mb":24.02,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":19.20,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":34.52,"t_first_redraw_ms":34.48,"t_fonts_ms":21.03,"fonts_ms":1.66,"t_document_ms":20.10,"open_ms":0.69,"t_loaded_ms":33.91,"t_first_draw_ms":35.96,"t_first_frame_ms":51.22,"t_editable_ms":51.22,"rss_mb":23.85,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
