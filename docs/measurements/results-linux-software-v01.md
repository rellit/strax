# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label v01`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-03 |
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
| Programm | 22658512 Bytes, Commit 5036dc6 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.8 | 1.9 | 1.6 | 2.2 | 1.8 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.6 | 2.7 | 2.3 | 3.0 | 2.6 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.9 | 3.0 | 2.6 | 3.5 | 3.0 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 13.9 | 14.5 | 13.7 | 14.7 | 14.2 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 14.0 | 14.6 | 13.7 | 14.7 | 14.2 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.4 | 14.0 | 13.2 | 14.2 | 13.7 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 15.3 | 16.0 | 15.1 | 16.3 | 15.5 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 28.1 | 28.8 | 27.8 | 30.0 | 28.6 |
| `t_editable_ms` | editierbar | 28.1 | 28.8 | 27.8 | 30.0 | 28.6 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.8 | 1.1 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.6 | 0.6 | 0.5 | 0.6 | 0.5 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.7 | 23.8 | 23.5 | 23.8 | 23.7 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 28.1 ms – erreicht; p95 28.8 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.84,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.20,"t_first_redraw_ms":14.16,"t_fonts_ms":2.95,"fonts_ms":0.87,"t_document_ms":2.61,"open_ms":0.54,"t_loaded_ms":13.67,"t_first_draw_ms":15.54,"t_first_frame_ms":28.55,"t_editable_ms":28.55,"rss_mb":23.67,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.83,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":14.70,"t_first_redraw_ms":14.67,"t_fonts_ms":2.93,"fonts_ms":0.89,"t_document_ms":2.60,"open_ms":0.54,"t_loaded_ms":14.16,"t_first_draw_ms":16.28,"t_first_frame_ms":29.96,"t_editable_ms":29.96,"rss_mb":23.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.85,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.87,"t_first_redraw_ms":13.84,"t_fonts_ms":2.95,"fonts_ms":0.88,"t_document_ms":2.62,"open_ms":0.55,"t_loaded_ms":13.34,"t_first_draw_ms":15.34,"t_first_frame_ms":28.08,"t_editable_ms":28.08,"rss_mb":23.78,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.77,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.71,"t_first_redraw_ms":13.67,"t_fonts_ms":2.85,"fonts_ms":0.88,"t_document_ms":2.54,"open_ms":0.56,"t_loaded_ms":13.16,"t_first_draw_ms":15.10,"t_first_frame_ms":28.20,"t_editable_ms":28.20,"rss_mb":23.78,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.85,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":14.01,"t_first_redraw_ms":13.98,"t_fonts_ms":2.93,"fonts_ms":0.88,"t_document_ms":2.63,"open_ms":0.56,"t_loaded_ms":13.43,"t_first_draw_ms":15.38,"t_first_frame_ms":28.07,"t_editable_ms":28.07,"rss_mb":23.54,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.70,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.71,"t_first_redraw_ms":13.67,"t_fonts_ms":2.77,"fonts_ms":0.87,"t_document_ms":2.49,"open_ms":0.56,"t_loaded_ms":13.16,"t_first_draw_ms":15.07,"t_first_frame_ms":28.04,"t_editable_ms":28.04,"rss_mb":23.74,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.61,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.74,"t_first_redraw_ms":13.71,"t_fonts_ms":2.65,"fonts_ms":0.85,"t_document_ms":2.34,"open_ms":0.54,"t_loaded_ms":13.21,"t_first_draw_ms":15.12,"t_first_frame_ms":27.90,"t_editable_ms":27.90,"rss_mb":23.65,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.88,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.97,"t_first_redraw_ms":13.93,"t_fonts_ms":2.97,"fonts_ms":0.89,"t_document_ms":2.66,"open_ms":0.57,"t_loaded_ms":13.43,"t_first_draw_ms":15.32,"t_first_frame_ms":28.02,"t_editable_ms":28.02,"rss_mb":23.73,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.81,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.98,"t_first_redraw_ms":13.95,"t_fonts_ms":2.87,"fonts_ms":0.86,"t_document_ms":2.57,"open_ms":0.54,"t_loaded_ms":13.45,"t_first_draw_ms":15.37,"t_first_frame_ms":28.06,"t_editable_ms":28.06,"rss_mb":23.71,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.88,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":14.18,"t_first_redraw_ms":14.15,"t_fonts_ms":2.93,"fonts_ms":0.87,"t_document_ms":2.63,"open_ms":0.54,"t_loaded_ms":13.65,"t_first_draw_ms":15.63,"t_first_frame_ms":28.81,"t_editable_ms":28.81,"rss_mb":23.57,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.87,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.95,"t_first_redraw_ms":13.91,"t_fonts_ms":2.94,"fonts_ms":0.87,"t_document_ms":2.65,"open_ms":0.55,"t_loaded_ms":13.40,"t_first_draw_ms":15.34,"t_first_frame_ms":28.23,"t_editable_ms":28.23,"rss_mb":23.66,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.78,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.81,"t_first_redraw_ms":13.78,"t_fonts_ms":2.83,"fonts_ms":0.86,"t_document_ms":2.52,"open_ms":0.53,"t_loaded_ms":13.26,"t_first_draw_ms":15.19,"t_first_frame_ms":27.93,"t_editable_ms":27.93,"rss_mb":23.76,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.24,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.55,"t_first_redraw_ms":14.52,"t_fonts_ms":3.51,"fonts_ms":1.06,"t_document_ms":3.01,"open_ms":0.54,"t_loaded_ms":14.03,"t_first_draw_ms":16.03,"t_first_frame_ms":28.75,"t_editable_ms":28.75,"rss_mb":23.80,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.88,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":14.15,"t_first_redraw_ms":14.11,"t_fonts_ms":2.96,"fonts_ms":0.89,"t_document_ms":2.64,"open_ms":0.55,"t_loaded_ms":13.61,"t_first_draw_ms":15.52,"t_first_frame_ms":28.47,"t_editable_ms":28.47,"rss_mb":23.62,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.76,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":14.03,"t_first_redraw_ms":14.00,"t_fonts_ms":2.84,"fonts_ms":0.88,"t_document_ms":2.51,"open_ms":0.54,"t_loaded_ms":13.47,"t_first_draw_ms":15.46,"t_first_frame_ms":28.31,"t_editable_ms":28.31,"rss_mb":23.71,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.72,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.69,"t_first_redraw_ms":13.66,"t_fonts_ms":2.79,"fonts_ms":0.86,"t_document_ms":2.50,"open_ms":0.56,"t_loaded_ms":13.18,"t_first_draw_ms":15.09,"t_first_frame_ms":28.17,"t_editable_ms":28.17,"rss_mb":23.62,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.84,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.80,"t_first_redraw_ms":13.77,"t_fonts_ms":2.94,"fonts_ms":0.90,"t_document_ms":2.62,"open_ms":0.56,"t_loaded_ms":13.25,"t_first_draw_ms":15.18,"t_first_frame_ms":28.12,"t_editable_ms":28.12,"rss_mb":23.70,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.81,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.77,"t_first_redraw_ms":13.74,"t_fonts_ms":2.88,"fonts_ms":0.88,"t_document_ms":2.57,"open_ms":0.55,"t_loaded_ms":13.25,"t_first_draw_ms":15.18,"t_first_frame_ms":27.80,"t_editable_ms":27.80,"rss_mb":23.62,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.81,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.88,"t_first_redraw_ms":13.85,"t_fonts_ms":2.88,"fonts_ms":0.88,"t_document_ms":2.57,"open_ms":0.56,"t_loaded_ms":13.35,"t_first_draw_ms":15.27,"t_first_frame_ms":28.22,"t_editable_ms":28.22,"rss_mb":23.78,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.82,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.97,"t_first_redraw_ms":13.93,"t_fonts_ms":2.91,"fonts_ms":0.88,"t_document_ms":2.59,"open_ms":0.55,"t_loaded_ms":13.42,"t_first_draw_ms":15.32,"t_first_frame_ms":28.07,"t_editable_ms":28.07,"rss_mb":23.83,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
