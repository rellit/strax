# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 10 --label m9-nachher`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Läufe | 10 |
| Programm | 14295336 Bytes, Commit 9634574 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.6 | 1.6 | 1.5 | 1.6 | 1.6 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.4 | 2.4 | 2.3 | 2.4 | 2.4 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.6 | 2.7 | 2.6 | 2.7 | 2.6 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 13.0 | 23.0 | 12.9 | 23.0 | 23.0 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 23.5 | 33.8 | 23.3 | 33.8 | 33.8 |
| `t_loaded_ms` | Dokument in der Oberfläche | 12.9 | 22.9 | 12.7 | 22.9 | 22.9 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 14.6 | 24.7 | 14.5 | 24.7 | 24.7 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 23.6 | 33.8 | 23.4 | 33.8 | 33.8 |
| `t_editable_ms` | editierbar | 23.6 | 33.8 | 23.4 | 33.8 | 33.8 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.8 | 0.9 | 0.8 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.6 | 0.6 | 0.5 | 0.6 | 0.5 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 21.1 | 21.2 | 20.9 | 21.2 | 21.2 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 23.6 ms – erreicht; p95 33.8 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.64,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":33.80,"t_first_redraw_ms":23.04,"t_fonts_ms":2.63,"fonts_ms":0.78,"t_document_ms":2.41,"open_ms":0.54,"t_loaded_ms":22.85,"t_first_draw_ms":24.70,"t_first_frame_ms":33.83,"t_editable_ms":33.83,"rss_mb":21.17,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.55,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":23.52,"t_first_redraw_ms":13.03,"t_fonts_ms":2.64,"fonts_ms":0.89,"t_document_ms":2.33,"open_ms":0.57,"t_loaded_ms":12.85,"t_first_draw_ms":14.62,"t_first_frame_ms":23.54,"t_editable_ms":23.54,"rss_mb":20.97,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.59,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":23.61,"t_first_redraw_ms":13.14,"t_fonts_ms":2.64,"fonts_ms":0.87,"t_document_ms":2.35,"open_ms":0.53,"t_loaded_ms":12.94,"t_first_draw_ms":14.76,"t_first_frame_ms":23.63,"t_editable_ms":23.63,"rss_mb":21.04,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.55,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":23.41,"t_first_redraw_ms":12.96,"t_fonts_ms":2.62,"fonts_ms":0.88,"t_document_ms":2.34,"open_ms":0.59,"t_loaded_ms":12.78,"t_first_draw_ms":14.59,"t_first_frame_ms":23.45,"t_editable_ms":23.45,"rss_mb":21.14,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.59,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":23.70,"t_first_redraw_ms":13.15,"t_fonts_ms":2.68,"fonts_ms":0.89,"t_document_ms":2.38,"open_ms":0.57,"t_loaded_ms":12.96,"t_first_draw_ms":14.83,"t_first_frame_ms":23.72,"t_editable_ms":23.72,"rss_mb":20.86,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.51,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":23.51,"t_first_redraw_ms":12.95,"t_fonts_ms":2.62,"fonts_ms":0.91,"t_document_ms":2.28,"open_ms":0.55,"t_loaded_ms":12.78,"t_first_draw_ms":14.54,"t_first_frame_ms":23.54,"t_editable_ms":23.54,"rss_mb":21.17,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.61,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":23.49,"t_first_redraw_ms":13.06,"t_fonts_ms":2.69,"fonts_ms":0.88,"t_document_ms":2.38,"open_ms":0.56,"t_loaded_ms":12.87,"t_first_draw_ms":14.68,"t_first_frame_ms":23.52,"t_editable_ms":23.52,"rss_mb":21.11,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.55,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":23.55,"t_first_redraw_ms":13.01,"t_fonts_ms":2.63,"fonts_ms":0.89,"t_document_ms":2.38,"open_ms":0.63,"t_loaded_ms":12.82,"t_first_draw_ms":14.61,"t_first_frame_ms":23.58,"t_editable_ms":23.58,"rss_mb":21.15,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.62,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":24.13,"t_first_redraw_ms":13.41,"t_fonts_ms":2.69,"fonts_ms":0.87,"t_document_ms":2.40,"open_ms":0.56,"t_loaded_ms":13.22,"t_first_draw_ms":15.05,"t_first_frame_ms":24.16,"t_editable_ms":24.16,"rss_mb":20.99,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.52,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":23.33,"t_first_redraw_ms":12.91,"t_fonts_ms":2.60,"fonts_ms":0.89,"t_document_ms":2.29,"open_ms":0.55,"t_loaded_ms":12.71,"t_first_draw_ms":14.53,"t_first_frame_ms":23.36,"t_editable_ms":23.36,"rss_mb":21.23,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
