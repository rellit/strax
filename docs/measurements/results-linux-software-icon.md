# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label icon`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| `t_main_ms` | Prozessstart → `main` | 1.9 | 1.9 | 1.7 | 1.9 | 1.9 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.7 | 2.7 | 2.5 | 2.7 | 2.7 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 3.0 | 3.0 | 2.8 | 3.0 | 3.0 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 14.1 | 14.3 | 13.8 | 14.4 | 14.0 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 14.1 | 14.3 | 13.8 | 14.4 | 14.0 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.5 | 13.7 | 13.2 | 13.8 | 13.4 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 15.6 | 15.8 | 15.2 | 15.8 | 15.4 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 28.4 | 28.7 | 28.1 | 28.8 | 28.2 |
| `t_editable_ms` | editierbar | 28.4 | 28.7 | 28.1 | 28.8 | 28.2 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.9 | 0.9 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.5 | 0.6 | 0.5 | 0.6 | 0.6 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.0 | 24.2 | 23.7 | 24.3 | 24.0 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 28.4 ms – erreicht; p95 28.7 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.90,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.00,"t_first_redraw_ms":13.96,"t_fonts_ms":3.01,"fonts_ms":0.89,"t_document_ms":2.70,"open_ms":0.55,"t_loaded_ms":13.37,"t_first_draw_ms":15.41,"t_first_frame_ms":28.25,"t_editable_ms":28.25,"rss_mb":24.00,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.87,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":14.00,"t_first_redraw_ms":13.96,"t_fonts_ms":2.98,"fonts_ms":0.91,"t_document_ms":2.63,"open_ms":0.54,"t_loaded_ms":13.36,"t_first_draw_ms":15.41,"t_first_frame_ms":28.25,"t_editable_ms":28.25,"rss_mb":23.75,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.88,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":14.24,"t_first_redraw_ms":14.20,"t_fonts_ms":2.98,"fonts_ms":0.86,"t_document_ms":2.66,"open_ms":0.53,"t_loaded_ms":13.61,"t_first_draw_ms":15.70,"t_first_frame_ms":28.34,"t_editable_ms":28.34,"rss_mb":23.74,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.87,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":14.16,"t_first_redraw_ms":14.12,"t_fonts_ms":3.00,"fonts_ms":0.92,"t_document_ms":2.64,"open_ms":0.54,"t_loaded_ms":13.55,"t_first_draw_ms":15.62,"t_first_frame_ms":28.31,"t_editable_ms":28.31,"rss_mb":24.05,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.74,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.84,"t_first_redraw_ms":13.79,"t_fonts_ms":2.81,"fonts_ms":0.86,"t_document_ms":2.49,"open_ms":0.53,"t_loaded_ms":13.19,"t_first_draw_ms":15.24,"t_first_frame_ms":28.05,"t_editable_ms":28.05,"rss_mb":23.75,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.89,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":14.05,"t_first_redraw_ms":14.01,"t_fonts_ms":2.97,"fonts_ms":0.86,"t_document_ms":2.66,"open_ms":0.54,"t_loaded_ms":13.40,"t_first_draw_ms":15.57,"t_first_frame_ms":28.68,"t_editable_ms":28.68,"rss_mb":23.76,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.83,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":14.02,"t_first_redraw_ms":13.98,"t_fonts_ms":2.96,"fonts_ms":0.92,"t_document_ms":2.69,"open_ms":0.62,"t_loaded_ms":13.41,"t_first_draw_ms":15.42,"t_first_frame_ms":28.50,"t_editable_ms":28.50,"rss_mb":24.04,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.90,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":14.10,"t_first_redraw_ms":14.06,"t_fonts_ms":3.02,"fonts_ms":0.90,"t_document_ms":2.66,"open_ms":0.53,"t_loaded_ms":13.48,"t_first_draw_ms":15.51,"t_first_frame_ms":28.39,"t_editable_ms":28.39,"rss_mb":24.12,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.86,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":14.03,"t_first_redraw_ms":13.98,"t_fonts_ms":2.99,"fonts_ms":0.92,"t_document_ms":2.63,"open_ms":0.54,"t_loaded_ms":13.40,"t_first_draw_ms":15.45,"t_first_frame_ms":28.34,"t_editable_ms":28.34,"rss_mb":23.93,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.90,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":14.23,"t_first_redraw_ms":14.18,"t_fonts_ms":3.01,"fonts_ms":0.89,"t_document_ms":2.67,"open_ms":0.54,"t_loaded_ms":13.58,"t_first_draw_ms":15.65,"t_first_frame_ms":28.66,"t_editable_ms":28.66,"rss_mb":23.67,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.91,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":14.16,"t_first_redraw_ms":14.10,"t_fonts_ms":3.01,"fonts_ms":0.88,"t_document_ms":2.69,"open_ms":0.54,"t_loaded_ms":13.50,"t_first_draw_ms":15.65,"t_first_frame_ms":28.45,"t_editable_ms":28.45,"rss_mb":23.81,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.86,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":14.35,"t_first_redraw_ms":14.31,"t_fonts_ms":2.94,"fonts_ms":0.88,"t_document_ms":2.64,"open_ms":0.54,"t_loaded_ms":13.73,"t_first_draw_ms":15.76,"t_first_frame_ms":28.63,"t_editable_ms":28.63,"rss_mb":23.84,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.88,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":14.09,"t_first_redraw_ms":14.04,"t_fonts_ms":2.98,"fonts_ms":0.88,"t_document_ms":2.67,"open_ms":0.54,"t_loaded_ms":13.47,"t_first_draw_ms":15.48,"t_first_frame_ms":28.17,"t_editable_ms":28.17,"rss_mb":24.02,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.91,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.11,"t_first_redraw_ms":14.07,"t_fonts_ms":3.05,"fonts_ms":0.91,"t_document_ms":2.72,"open_ms":0.56,"t_loaded_ms":13.47,"t_first_draw_ms":15.59,"t_first_frame_ms":28.23,"t_editable_ms":28.23,"rss_mb":24.04,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.83,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":14.19,"t_first_redraw_ms":14.14,"t_fonts_ms":2.95,"fonts_ms":0.90,"t_document_ms":2.62,"open_ms":0.55,"t_loaded_ms":13.56,"t_first_draw_ms":15.57,"t_first_frame_ms":28.65,"t_editable_ms":28.65,"rss_mb":23.79,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.88,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":14.42,"t_first_redraw_ms":14.38,"t_fonts_ms":2.98,"fonts_ms":0.89,"t_document_ms":2.65,"open_ms":0.54,"t_loaded_ms":13.79,"t_first_draw_ms":15.82,"t_first_frame_ms":28.75,"t_editable_ms":28.75,"rss_mb":24.20,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.79,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":14.20,"t_first_redraw_ms":14.16,"t_fonts_ms":2.88,"fonts_ms":0.89,"t_document_ms":2.53,"open_ms":0.53,"t_loaded_ms":13.58,"t_first_draw_ms":15.59,"t_first_frame_ms":28.63,"t_editable_ms":28.63,"rss_mb":24.01,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.93,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":14.02,"t_first_redraw_ms":13.98,"t_fonts_ms":3.02,"fonts_ms":0.89,"t_document_ms":2.72,"open_ms":0.56,"t_loaded_ms":13.40,"t_first_draw_ms":15.52,"t_first_frame_ms":28.27,"t_editable_ms":28.27,"rss_mb":24.02,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.90,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":14.25,"t_first_redraw_ms":14.21,"t_fonts_ms":3.03,"fonts_ms":0.90,"t_document_ms":2.70,"open_ms":0.56,"t_loaded_ms":13.60,"t_first_draw_ms":15.72,"t_first_frame_ms":28.61,"t_editable_ms":28.61,"rss_mb":24.27,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.87,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":14.28,"t_first_redraw_ms":14.23,"t_fonts_ms":2.98,"fonts_ms":0.89,"t_document_ms":2.65,"open_ms":0.54,"t_loaded_ms":13.57,"t_first_draw_ms":15.66,"t_first_frame_ms":28.41,"t_editable_ms":28.41,"rss_mb":23.90,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
