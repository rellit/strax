# Startzeit: linux / software

> **Zwischenstand, Commit e911423:** Der 1-px-Fensterrand unter Linux war hier noch ein Container mit Rand über dem ganzen Fenster. Der kostete den Software-Renderer im ersten Bild rund 2 ms; danach als vier dünne Flächen gezeichnet. Ursprüngliches Label `m16`, umbenannt. Vergleich: `results-linux-software-m16-vorher*.md`, Endstand: `results-linux-software-m16*.md`.


Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m16`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| `t_main_ms` | Prozessstart → `main` | 1.7 | 1.9 | 1.6 | 1.9 | 1.8 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.5 | 2.6 | 2.4 | 2.7 | 2.5 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.7 | 2.9 | 2.6 | 2.9 | 2.8 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 13.8 | 14.5 | 13.6 | 14.6 | 14.5 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 13.8 | 14.5 | 13.6 | 14.6 | 14.5 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.2 | 13.9 | 13.0 | 14.0 | 13.9 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 15.2 | 15.9 | 15.0 | 16.0 | 15.9 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 30.2 | 30.8 | 29.9 | 31.8 | 30.8 |
| `t_editable_ms` | editierbar | 30.2 | 30.8 | 29.9 | 31.8 | 30.8 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.8 | 0.9 | 0.8 | 0.9 | 0.8 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.6 | 0.6 | 0.5 | 0.6 | 0.5 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.9 | 24.2 | 23.8 | 24.2 | 23.9 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 30.2 ms – erreicht; p95 30.8 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.78,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":14.52,"t_first_redraw_ms":14.48,"t_fonts_ms":2.82,"fonts_ms":0.84,"t_document_ms":2.54,"open_ms":0.54,"t_loaded_ms":13.93,"t_first_draw_ms":15.92,"t_first_frame_ms":30.75,"t_editable_ms":30.75,"rss_mb":23.90,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.62,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.62,"t_first_redraw_ms":13.59,"t_fonts_ms":2.63,"fonts_ms":0.83,"t_document_ms":2.38,"open_ms":0.56,"t_loaded_ms":13.02,"t_first_draw_ms":15.01,"t_first_frame_ms":30.06,"t_editable_ms":30.06,"rss_mb":24.20,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.68,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.86,"t_first_redraw_ms":13.82,"t_fonts_ms":2.75,"fonts_ms":0.88,"t_document_ms":2.45,"open_ms":0.55,"t_loaded_ms":13.26,"t_first_draw_ms":15.24,"t_first_frame_ms":30.05,"t_editable_ms":30.05,"rss_mb":23.92,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.68,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.62,"t_first_redraw_ms":13.58,"t_fonts_ms":2.71,"fonts_ms":0.83,"t_document_ms":2.43,"open_ms":0.54,"t_loaded_ms":13.02,"t_first_draw_ms":15.01,"t_first_frame_ms":29.99,"t_editable_ms":29.99,"rss_mb":24.21,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.65,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.63,"t_first_redraw_ms":13.60,"t_fonts_ms":2.66,"fonts_ms":0.82,"t_document_ms":2.40,"open_ms":0.55,"t_loaded_ms":13.04,"t_first_draw_ms":15.03,"t_first_frame_ms":30.03,"t_editable_ms":30.03,"rss_mb":23.93,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.65,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.79,"t_first_redraw_ms":13.75,"t_fonts_ms":2.66,"fonts_ms":0.83,"t_document_ms":2.39,"open_ms":0.54,"t_loaded_ms":13.20,"t_first_draw_ms":15.23,"t_first_frame_ms":30.18,"t_editable_ms":30.18,"rss_mb":24.08,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.79,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.86,"t_first_redraw_ms":13.82,"t_fonts_ms":2.81,"fonts_ms":0.84,"t_document_ms":2.55,"open_ms":0.55,"t_loaded_ms":13.24,"t_first_draw_ms":15.35,"t_first_frame_ms":30.41,"t_editable_ms":30.41,"rss_mb":23.89,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.69,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.61,"t_first_redraw_ms":13.57,"t_fonts_ms":2.72,"fonts_ms":0.84,"t_document_ms":2.46,"open_ms":0.55,"t_loaded_ms":13.02,"t_first_draw_ms":15.01,"t_first_frame_ms":30.24,"t_editable_ms":30.24,"rss_mb":23.86,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.68,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.69,"t_first_redraw_ms":13.65,"t_fonts_ms":2.70,"fonts_ms":0.84,"t_document_ms":2.41,"open_ms":0.54,"t_loaded_ms":13.10,"t_first_draw_ms":15.20,"t_first_frame_ms":30.14,"t_editable_ms":30.14,"rss_mb":23.79,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.72,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.79,"t_first_redraw_ms":13.75,"t_fonts_ms":2.72,"fonts_ms":0.82,"t_document_ms":2.46,"open_ms":0.53,"t_loaded_ms":13.21,"t_first_draw_ms":15.17,"t_first_frame_ms":30.44,"t_editable_ms":30.44,"rss_mb":23.88,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.78,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.76,"t_first_redraw_ms":13.72,"t_fonts_ms":2.79,"fonts_ms":0.82,"t_document_ms":2.54,"open_ms":0.54,"t_loaded_ms":13.16,"t_first_draw_ms":15.14,"t_first_frame_ms":30.04,"t_editable_ms":30.04,"rss_mb":24.04,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.65,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.68,"t_first_redraw_ms":13.65,"t_fonts_ms":2.67,"fonts_ms":0.83,"t_document_ms":2.39,"open_ms":0.55,"t_loaded_ms":13.09,"t_first_draw_ms":15.07,"t_first_frame_ms":30.04,"t_editable_ms":30.04,"rss_mb":23.95,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.77,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.72,"t_first_redraw_ms":13.69,"t_fonts_ms":2.80,"fonts_ms":0.84,"t_document_ms":2.53,"open_ms":0.56,"t_loaded_ms":13.13,"t_first_draw_ms":15.13,"t_first_frame_ms":30.22,"t_editable_ms":30.22,"rss_mb":23.89,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.87,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":14.60,"t_first_redraw_ms":14.56,"t_fonts_ms":2.94,"fonts_ms":0.84,"t_document_ms":2.66,"open_ms":0.55,"t_loaded_ms":13.98,"t_first_draw_ms":16.00,"t_first_frame_ms":31.81,"t_editable_ms":31.81,"rss_mb":23.79,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.85,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":14.05,"t_first_redraw_ms":14.01,"t_fonts_ms":2.87,"fonts_ms":0.82,"t_document_ms":2.62,"open_ms":0.56,"t_loaded_ms":13.43,"t_first_draw_ms":15.49,"t_first_frame_ms":30.56,"t_editable_ms":30.56,"rss_mb":23.75,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.77,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.99,"t_first_redraw_ms":13.95,"t_fonts_ms":2.79,"fonts_ms":0.84,"t_document_ms":2.52,"open_ms":0.55,"t_loaded_ms":13.38,"t_first_draw_ms":15.37,"t_first_frame_ms":30.24,"t_editable_ms":30.24,"rss_mb":23.84,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.89,"t_first_redraw_ms":13.85,"t_fonts_ms":2.73,"fonts_ms":0.88,"t_document_ms":2.42,"open_ms":0.55,"t_loaded_ms":13.29,"t_first_draw_ms":15.29,"t_first_frame_ms":30.31,"t_editable_ms":30.31,"rss_mb":23.93,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.64,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.89,"t_first_redraw_ms":13.85,"t_fonts_ms":2.67,"fonts_ms":0.83,"t_document_ms":2.40,"open_ms":0.56,"t_loaded_ms":13.29,"t_first_draw_ms":15.30,"t_first_frame_ms":30.63,"t_editable_ms":30.63,"rss_mb":24.02,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.75,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.92,"t_first_redraw_ms":13.88,"t_fonts_ms":2.87,"fonts_ms":0.93,"t_document_ms":2.49,"open_ms":0.53,"t_loaded_ms":13.31,"t_first_draw_ms":15.32,"t_first_frame_ms":30.31,"t_editable_ms":30.31,"rss_mb":24.16,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.69,"t_first_redraw_ms":13.64,"t_fonts_ms":2.72,"fonts_ms":0.84,"t_document_ms":2.44,"open_ms":0.55,"t_loaded_ms":13.09,"t_first_draw_ms":15.09,"t_first_frame_ms":29.89,"t_editable_ms":29.89,"rss_mb":23.84,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
