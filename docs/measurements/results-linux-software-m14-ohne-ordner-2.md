# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m14-ohne-ordner-2`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Programm | 22403696 Bytes, Commit 4b1ac9c (mit lokalen Änderungen) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.7 | 1.9 | 1.6 | 1.9 | 1.8 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.5 | 2.7 | 2.5 | 2.9 | 2.6 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.9 | 3.0 | 2.7 | 3.0 | 2.9 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 13.9 | 14.3 | 13.6 | 14.3 | 14.0 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 14.0 | 14.3 | 13.6 | 14.4 | 14.0 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.4 | 13.8 | 13.1 | 13.8 | 13.5 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 15.3 | 15.7 | 15.0 | 15.7 | 15.4 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 28.1 | 28.5 | 27.6 | 28.6 | 28.2 |
| `t_editable_ms` | editierbar | 28.1 | 28.5 | 27.6 | 28.6 | 28.2 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.9 | 1.0 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.6 | 0.6 | 0.5 | 0.8 | 0.5 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.5 | 23.8 | 23.3 | 23.8 | 23.7 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 28.1 ms – erreicht; p95 28.5 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.79,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":14.03,"t_first_redraw_ms":13.99,"t_fonts_ms":2.93,"fonts_ms":0.90,"t_document_ms":2.57,"open_ms":0.53,"t_loaded_ms":13.47,"t_first_draw_ms":15.43,"t_first_frame_ms":28.18,"t_editable_ms":28.18,"rss_mb":23.67,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.65,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.60,"t_first_redraw_ms":13.57,"t_fonts_ms":2.73,"fonts_ms":0.89,"t_document_ms":2.45,"open_ms":0.57,"t_loaded_ms":13.06,"t_first_draw_ms":15.01,"t_first_frame_ms":27.63,"t_editable_ms":27.63,"rss_mb":23.62,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.83,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":14.34,"t_first_redraw_ms":14.30,"t_fonts_ms":2.94,"fonts_ms":0.89,"t_document_ms":2.63,"open_ms":0.56,"t_loaded_ms":13.78,"t_first_draw_ms":15.73,"t_first_frame_ms":28.51,"t_editable_ms":28.51,"rss_mb":23.46,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.71,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.89,"t_first_redraw_ms":13.85,"t_fonts_ms":2.84,"fonts_ms":0.91,"t_document_ms":2.48,"open_ms":0.55,"t_loaded_ms":13.34,"t_first_draw_ms":15.25,"t_first_frame_ms":28.20,"t_editable_ms":28.20,"rss_mb":23.32,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.70,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.94,"t_first_redraw_ms":13.90,"t_fonts_ms":2.80,"fonts_ms":0.89,"t_document_ms":2.49,"open_ms":0.56,"t_loaded_ms":13.40,"t_first_draw_ms":15.29,"t_first_frame_ms":28.17,"t_editable_ms":28.17,"rss_mb":23.39,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.73,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":14.03,"t_first_redraw_ms":13.99,"t_fonts_ms":2.81,"fonts_ms":0.87,"t_document_ms":2.52,"open_ms":0.56,"t_loaded_ms":13.50,"t_first_draw_ms":15.42,"t_first_frame_ms":28.24,"t_editable_ms":28.24,"rss_mb":23.31,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.76,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":14.07,"t_first_redraw_ms":14.03,"t_fonts_ms":2.88,"fonts_ms":0.91,"t_document_ms":2.54,"open_ms":0.56,"t_loaded_ms":13.52,"t_first_draw_ms":15.45,"t_first_frame_ms":28.10,"t_editable_ms":28.10,"rss_mb":23.35,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.68,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.78,"t_first_redraw_ms":13.75,"t_fonts_ms":2.79,"fonts_ms":0.90,"t_document_ms":2.46,"open_ms":0.55,"t_loaded_ms":13.24,"t_first_draw_ms":15.20,"t_first_frame_ms":27.87,"t_editable_ms":27.87,"rss_mb":23.63,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.86,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":14.37,"t_first_redraw_ms":14.34,"t_fonts_ms":2.96,"fonts_ms":0.89,"t_document_ms":2.64,"open_ms":0.54,"t_loaded_ms":13.82,"t_first_draw_ms":15.73,"t_first_frame_ms":28.47,"t_editable_ms":28.47,"rss_mb":23.70,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.74,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.20,"t_first_redraw_ms":14.17,"t_fonts_ms":2.91,"fonts_ms":0.92,"t_document_ms":2.57,"open_ms":0.56,"t_loaded_ms":13.66,"t_first_draw_ms":15.57,"t_first_frame_ms":28.60,"t_editable_ms":28.60,"rss_mb":23.31,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.72,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.75,"t_first_redraw_ms":13.72,"t_fonts_ms":2.79,"fonts_ms":0.87,"t_document_ms":2.48,"open_ms":0.55,"t_loaded_ms":13.22,"t_first_draw_ms":15.11,"t_first_frame_ms":28.09,"t_editable_ms":28.09,"rss_mb":23.79,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.84,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.89,"t_first_redraw_ms":13.86,"t_fonts_ms":2.96,"fonts_ms":0.91,"t_document_ms":2.64,"open_ms":0.57,"t_loaded_ms":13.35,"t_first_draw_ms":15.30,"t_first_frame_ms":28.08,"t_editable_ms":28.08,"rss_mb":23.45,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.79,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":14.07,"t_first_redraw_ms":14.03,"t_fonts_ms":3.04,"fonts_ms":1.04,"t_document_ms":2.85,"open_ms":0.82,"t_loaded_ms":13.53,"t_first_draw_ms":15.45,"t_first_frame_ms":28.08,"t_editable_ms":28.08,"rss_mb":23.68,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.70,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.76,"t_first_redraw_ms":13.72,"t_fonts_ms":2.80,"fonts_ms":0.90,"t_document_ms":2.50,"open_ms":0.57,"t_loaded_ms":13.22,"t_first_draw_ms":15.17,"t_first_frame_ms":27.95,"t_editable_ms":27.95,"rss_mb":23.42,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.73,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.88,"t_first_redraw_ms":13.85,"t_fonts_ms":2.86,"fonts_ms":0.92,"t_document_ms":2.53,"open_ms":0.57,"t_loaded_ms":13.34,"t_first_draw_ms":15.23,"t_first_frame_ms":27.96,"t_editable_ms":27.96,"rss_mb":23.45,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.82,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":14.14,"t_first_redraw_ms":14.10,"t_fonts_ms":2.93,"fonts_ms":0.91,"t_document_ms":2.61,"open_ms":0.56,"t_loaded_ms":13.59,"t_first_draw_ms":15.49,"t_first_frame_ms":28.32,"t_editable_ms":28.32,"rss_mb":23.59,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.66,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.79,"t_first_redraw_ms":13.76,"t_fonts_ms":2.76,"fonts_ms":0.88,"t_document_ms":2.45,"open_ms":0.57,"t_loaded_ms":13.26,"t_first_draw_ms":15.13,"t_first_frame_ms":27.94,"t_editable_ms":27.94,"rss_mb":23.69,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.81,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":14.02,"t_first_redraw_ms":13.99,"t_fonts_ms":2.88,"fonts_ms":0.86,"t_document_ms":2.59,"open_ms":0.56,"t_loaded_ms":13.49,"t_first_draw_ms":15.36,"t_first_frame_ms":27.96,"t_editable_ms":27.96,"rss_mb":23.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.88,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":14.01,"t_first_redraw_ms":13.97,"t_fonts_ms":2.97,"fonts_ms":0.88,"t_document_ms":2.68,"open_ms":0.57,"t_loaded_ms":13.46,"t_first_draw_ms":15.38,"t_first_frame_ms":28.03,"t_editable_ms":28.03,"rss_mb":23.32,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.68,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.83,"t_first_redraw_ms":13.80,"t_fonts_ms":2.76,"fonts_ms":0.87,"t_document_ms":2.48,"open_ms":0.56,"t_loaded_ms":13.31,"t_first_draw_ms":15.17,"t_first_frame_ms":27.86,"t_editable_ms":27.86,"rss_mb":23.84,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
