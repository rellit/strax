# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label icon-2`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-04 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über X11 (`DISPLAY=:83`) |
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
| Programm | 22798672 Bytes, Commit 775685e (mit lokalen Änderungen) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.8 | 1.8 | 1.7 | 1.8 | 1.8 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.5 | 2.6 | 2.4 | 2.6 | 2.6 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.8 | 2.9 | 2.8 | 2.9 | 2.9 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 13.9 | 14.2 | 13.6 | 17.0 | 13.9 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 13.9 | 14.2 | 13.6 | 17.0 | 13.9 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.3 | 13.6 | 13.0 | 16.4 | 13.3 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 15.3 | 15.6 | 15.1 | 18.5 | 15.3 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 28.2 | 28.6 | 28.0 | 31.5 | 28.4 |
| `t_editable_ms` | editierbar | 28.2 | 28.6 | 28.0 | 31.5 | 28.4 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.8 | 0.9 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.5 | 0.6 | 0.5 | 0.6 | 0.6 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.9 | 24.1 | 23.7 | 24.2 | 23.9 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 28.2 ms – erreicht; p95 28.6 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.82,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.91,"t_first_redraw_ms":13.87,"t_fonts_ms":2.88,"fonts_ms":0.86,"t_document_ms":2.60,"open_ms":0.56,"t_loaded_ms":13.30,"t_first_draw_ms":15.30,"t_first_frame_ms":28.35,"t_editable_ms":28.35,"rss_mb":23.88,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.80,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.98,"t_first_redraw_ms":13.93,"t_fonts_ms":2.87,"fonts_ms":0.89,"t_document_ms":2.56,"open_ms":0.55,"t_loaded_ms":13.37,"t_first_draw_ms":15.35,"t_first_frame_ms":28.17,"t_editable_ms":28.17,"rss_mb":23.86,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.73,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.75,"t_first_redraw_ms":13.70,"t_fonts_ms":2.80,"fonts_ms":0.87,"t_document_ms":2.48,"open_ms":0.53,"t_loaded_ms":13.15,"t_first_draw_ms":15.15,"t_first_frame_ms":28.04,"t_editable_ms":28.04,"rss_mb":23.91,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.74,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.88,"t_first_redraw_ms":13.84,"t_fonts_ms":2.81,"fonts_ms":0.86,"t_document_ms":2.51,"open_ms":0.55,"t_loaded_ms":13.28,"t_first_draw_ms":15.31,"t_first_frame_ms":28.17,"t_editable_ms":28.17,"rss_mb":23.92,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.79,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.93,"t_first_redraw_ms":13.88,"t_fonts_ms":2.86,"fonts_ms":0.87,"t_document_ms":2.53,"open_ms":0.54,"t_loaded_ms":13.30,"t_first_draw_ms":15.32,"t_first_frame_ms":28.35,"t_editable_ms":28.35,"rss_mb":23.82,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.79,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.88,"t_first_redraw_ms":13.84,"t_fonts_ms":2.87,"fonts_ms":0.90,"t_document_ms":2.55,"open_ms":0.55,"t_loaded_ms":13.27,"t_first_draw_ms":15.28,"t_first_frame_ms":28.19,"t_editable_ms":28.19,"rss_mb":23.99,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.74,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.98,"t_first_redraw_ms":13.94,"t_fonts_ms":2.82,"fonts_ms":0.88,"t_document_ms":2.50,"open_ms":0.55,"t_loaded_ms":13.37,"t_first_draw_ms":15.40,"t_first_frame_ms":28.51,"t_editable_ms":28.51,"rss_mb":23.95,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.69,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.63,"t_first_redraw_ms":13.59,"t_fonts_ms":2.75,"fonts_ms":0.87,"t_document_ms":2.43,"open_ms":0.54,"t_loaded_ms":13.02,"t_first_draw_ms":15.11,"t_first_frame_ms":28.00,"t_editable_ms":28.00,"rss_mb":23.86,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.76,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.81,"t_first_redraw_ms":13.77,"t_fonts_ms":2.79,"fonts_ms":0.85,"t_document_ms":2.49,"open_ms":0.53,"t_loaded_ms":13.20,"t_first_draw_ms":15.20,"t_first_frame_ms":28.11,"t_editable_ms":28.11,"rss_mb":23.70,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.73,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.91,"t_first_redraw_ms":13.87,"t_fonts_ms":2.82,"fonts_ms":0.86,"t_document_ms":2.48,"open_ms":0.53,"t_loaded_ms":13.30,"t_first_draw_ms":15.37,"t_first_frame_ms":28.29,"t_editable_ms":28.29,"rss_mb":23.78,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.75,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":14.16,"t_first_redraw_ms":14.10,"t_fonts_ms":2.82,"fonts_ms":0.89,"t_document_ms":2.51,"open_ms":0.55,"t_loaded_ms":13.54,"t_first_draw_ms":15.56,"t_first_frame_ms":28.51,"t_editable_ms":28.51,"rss_mb":23.93,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.81,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.85,"t_first_redraw_ms":13.80,"t_fonts_ms":2.84,"fonts_ms":0.85,"t_document_ms":2.57,"open_ms":0.56,"t_loaded_ms":13.23,"t_first_draw_ms":15.25,"t_first_frame_ms":28.05,"t_editable_ms":28.05,"rss_mb":24.01,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.80,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":14.12,"t_first_redraw_ms":14.08,"t_fonts_ms":2.85,"fonts_ms":0.87,"t_document_ms":2.54,"open_ms":0.54,"t_loaded_ms":13.50,"t_first_draw_ms":15.52,"t_first_frame_ms":28.43,"t_editable_ms":28.43,"rss_mb":24.11,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.72,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":14.20,"t_first_redraw_ms":14.16,"t_fonts_ms":2.78,"fonts_ms":0.87,"t_document_ms":2.49,"open_ms":0.56,"t_loaded_ms":13.58,"t_first_draw_ms":15.59,"t_first_frame_ms":28.56,"t_editable_ms":28.56,"rss_mb":24.20,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.74,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.87,"t_first_redraw_ms":13.83,"t_fonts_ms":2.77,"fonts_ms":0.86,"t_document_ms":2.49,"open_ms":0.53,"t_loaded_ms":13.27,"t_first_draw_ms":15.34,"t_first_frame_ms":28.05,"t_editable_ms":28.05,"rss_mb":23.96,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.76,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.83,"t_first_redraw_ms":13.79,"t_fonts_ms":2.92,"fonts_ms":0.95,"t_document_ms":2.51,"open_ms":0.54,"t_loaded_ms":13.22,"t_first_draw_ms":15.24,"t_first_frame_ms":28.16,"t_editable_ms":28.16,"rss_mb":23.92,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.84,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":13.92,"t_first_redraw_ms":13.87,"t_fonts_ms":2.90,"fonts_ms":0.87,"t_document_ms":2.60,"open_ms":0.55,"t_loaded_ms":13.31,"t_first_draw_ms":15.30,"t_first_frame_ms":28.20,"t_editable_ms":28.20,"rss_mb":24.03,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.71,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.76,"t_first_redraw_ms":13.72,"t_fonts_ms":2.77,"fonts_ms":0.86,"t_document_ms":2.45,"open_ms":0.53,"t_loaded_ms":13.16,"t_first_draw_ms":15.16,"t_first_frame_ms":27.99,"t_editable_ms":27.99,"rss_mb":23.76,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.80,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.79,"t_first_redraw_ms":13.75,"t_fonts_ms":2.85,"fonts_ms":0.87,"t_document_ms":2.55,"open_ms":0.53,"t_loaded_ms":13.18,"t_first_draw_ms":15.21,"t_first_frame_ms":28.05,"t_editable_ms":28.05,"rss_mb":23.90,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.80,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":17.04,"t_first_redraw_ms":17.00,"t_fonts_ms":2.87,"fonts_ms":0.87,"t_document_ms":2.57,"open_ms":0.54,"t_loaded_ms":16.40,"t_first_draw_ms":18.47,"t_first_frame_ms":31.47,"t_editable_ms":31.47,"rss_mb":23.89,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
