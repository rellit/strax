# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m16-vorher`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| `t_main_ms` | Prozessstart → `main` | 1.8 | 1.9 | 1.8 | 2.0 | 1.8 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.6 | 2.7 | 2.5 | 2.8 | 2.5 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.9 | 3.1 | 2.8 | 3.3 | 2.9 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 13.8 | 14.5 | 13.6 | 16.5 | 13.8 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 13.8 | 14.6 | 13.7 | 16.6 | 13.8 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.3 | 14.0 | 13.1 | 16.0 | 13.2 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 15.2 | 16.0 | 15.0 | 17.9 | 15.2 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 28.1 | 28.9 | 27.7 | 30.7 | 28.1 |
| `t_editable_ms` | editierbar | 28.1 | 28.9 | 27.7 | 30.7 | 28.1 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 1.0 | 0.8 | 1.2 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.6 | 0.7 | 0.5 | 0.8 | 0.5 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.7 | 23.9 | 23.6 | 24.0 | 23.7 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 28.1 ms – erreicht; p95 28.9 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.79,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.78,"t_first_redraw_ms":13.75,"t_fonts_ms":2.85,"fonts_ms":0.87,"t_document_ms":2.54,"open_ms":0.54,"t_loaded_ms":13.24,"t_first_draw_ms":15.16,"t_first_frame_ms":28.10,"t_editable_ms":28.10,"rss_mb":23.66,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.97,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":14.02,"t_first_redraw_ms":13.99,"t_fonts_ms":3.02,"fonts_ms":0.87,"t_document_ms":2.73,"open_ms":0.56,"t_loaded_ms":13.47,"t_first_draw_ms":15.38,"t_first_frame_ms":28.49,"t_editable_ms":28.49,"rss_mb":23.75,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.82,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":14.00,"t_first_redraw_ms":13.97,"t_fonts_ms":2.89,"fonts_ms":0.87,"t_document_ms":2.59,"open_ms":0.56,"t_loaded_ms":13.46,"t_first_draw_ms":15.36,"t_first_frame_ms":28.57,"t_editable_ms":28.57,"rss_mb":23.86,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.78,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.67,"t_first_redraw_ms":13.64,"t_fonts_ms":2.83,"fonts_ms":0.87,"t_document_ms":2.53,"open_ms":0.56,"t_loaded_ms":13.14,"t_first_draw_ms":15.03,"t_first_frame_ms":28.15,"t_editable_ms":28.15,"rss_mb":23.72,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.78,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.76,"t_first_redraw_ms":13.73,"t_fonts_ms":2.82,"fonts_ms":0.85,"t_document_ms":2.53,"open_ms":0.55,"t_loaded_ms":13.21,"t_first_draw_ms":15.12,"t_first_frame_ms":27.77,"t_editable_ms":27.77,"rss_mb":23.88,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.85,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.94,"t_first_redraw_ms":13.91,"t_fonts_ms":2.88,"fonts_ms":0.85,"t_document_ms":2.61,"open_ms":0.55,"t_loaded_ms":13.40,"t_first_draw_ms":15.30,"t_first_frame_ms":28.46,"t_editable_ms":28.46,"rss_mb":23.67,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.75,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.69,"t_first_redraw_ms":13.65,"t_fonts_ms":2.83,"fonts_ms":0.87,"t_document_ms":2.52,"open_ms":0.56,"t_loaded_ms":13.15,"t_first_draw_ms":15.14,"t_first_frame_ms":28.27,"t_editable_ms":28.27,"rss_mb":23.85,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.80,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.90,"t_first_redraw_ms":13.87,"t_fonts_ms":2.87,"fonts_ms":0.88,"t_document_ms":2.55,"open_ms":0.55,"t_loaded_ms":13.35,"t_first_draw_ms":15.33,"t_first_frame_ms":28.09,"t_editable_ms":28.09,"rss_mb":23.66,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.76,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.84,"t_first_redraw_ms":13.80,"t_fonts_ms":2.82,"fonts_ms":0.86,"t_document_ms":2.53,"open_ms":0.57,"t_loaded_ms":13.27,"t_first_draw_ms":15.22,"t_first_frame_ms":28.11,"t_editable_ms":28.11,"rss_mb":23.96,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.77,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.72,"t_first_redraw_ms":13.68,"t_fonts_ms":2.84,"fonts_ms":0.87,"t_document_ms":2.55,"open_ms":0.58,"t_loaded_ms":13.20,"t_first_draw_ms":15.11,"t_first_frame_ms":27.76,"t_editable_ms":27.76,"rss_mb":23.77,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.77,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.77,"t_first_redraw_ms":13.73,"t_fonts_ms":2.83,"fonts_ms":0.86,"t_document_ms":2.53,"open_ms":0.54,"t_loaded_ms":13.24,"t_first_draw_ms":15.18,"t_first_frame_ms":27.90,"t_editable_ms":27.90,"rss_mb":23.92,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.79,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":14.15,"t_first_redraw_ms":14.12,"t_fonts_ms":2.85,"fonts_ms":0.86,"t_document_ms":2.57,"open_ms":0.56,"t_loaded_ms":13.61,"t_first_draw_ms":15.51,"t_first_frame_ms":28.30,"t_editable_ms":28.30,"rss_mb":23.63,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.85,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":14.20,"t_first_redraw_ms":14.16,"t_fonts_ms":3.26,"fonts_ms":1.19,"t_document_ms":2.74,"open_ms":0.66,"t_loaded_ms":13.66,"t_first_draw_ms":15.58,"t_first_frame_ms":28.25,"t_editable_ms":28.25,"rss_mb":23.66,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.83,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":16.56,"t_first_redraw_ms":16.53,"t_fonts_ms":3.06,"fonts_ms":1.03,"t_document_ms":2.84,"open_ms":0.78,"t_loaded_ms":16.01,"t_first_draw_ms":17.93,"t_first_frame_ms":30.70,"t_editable_ms":30.70,"rss_mb":23.72,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.80,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.78,"t_first_redraw_ms":13.75,"t_fonts_ms":2.87,"fonts_ms":0.85,"t_document_ms":2.59,"open_ms":0.55,"t_loaded_ms":13.24,"t_first_draw_ms":15.16,"t_first_frame_ms":27.76,"t_editable_ms":27.76,"rss_mb":23.74,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.79,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":13.79,"t_first_redraw_ms":13.76,"t_fonts_ms":2.86,"fonts_ms":0.87,"t_document_ms":2.57,"open_ms":0.56,"t_loaded_ms":13.26,"t_first_draw_ms":15.15,"t_first_frame_ms":27.73,"t_editable_ms":27.73,"rss_mb":23.55,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.80,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.83,"t_first_redraw_ms":13.80,"t_fonts_ms":2.88,"fonts_ms":0.87,"t_document_ms":2.57,"open_ms":0.56,"t_loaded_ms":13.29,"t_first_draw_ms":15.21,"t_first_frame_ms":27.92,"t_editable_ms":27.92,"rss_mb":23.73,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.79,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.75,"t_first_redraw_ms":13.70,"t_fonts_ms":2.84,"fonts_ms":0.86,"t_document_ms":2.54,"open_ms":0.54,"t_loaded_ms":13.21,"t_first_draw_ms":15.11,"t_first_frame_ms":27.91,"t_editable_ms":27.91,"rss_mb":23.86,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.76,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":14.15,"t_first_redraw_ms":14.10,"t_fonts_ms":2.82,"fonts_ms":0.86,"t_document_ms":2.53,"open_ms":0.56,"t_loaded_ms":13.58,"t_first_draw_ms":15.53,"t_first_frame_ms":28.40,"t_editable_ms":28.40,"rss_mb":23.89,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.88,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":14.56,"t_first_redraw_ms":14.52,"t_fonts_ms":2.95,"fonts_ms":0.88,"t_document_ms":2.65,"open_ms":0.55,"t_loaded_ms":14.00,"t_first_draw_ms":15.96,"t_first_frame_ms":28.87,"t_editable_ms":28.87,"rss_mb":23.82,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
