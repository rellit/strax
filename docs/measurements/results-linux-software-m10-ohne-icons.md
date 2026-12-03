# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m10-ohne-icons`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Programm | 14590408 Bytes, Vergleichsbau von Commit 403b539 ohne iced-Feature `canvas`, Icons als leere Fläche |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 2.3 | 2.4 | 2.2 | 2.4 | 2.3 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 3.0 | 3.2 | 3.0 | 3.2 | 3.0 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 3.4 | 3.5 | 3.3 | 3.5 | 3.4 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 14.8 | 15.2 | 14.6 | 15.5 | 14.8 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 27.8 | 28.2 | 27.4 | 28.4 | 27.7 |
| `t_loaded_ms` | Dokument in der Oberfläche | 14.3 | 14.7 | 14.1 | 15.0 | 14.3 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 16.1 | 16.4 | 15.8 | 16.8 | 16.0 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 27.9 | 28.3 | 27.5 | 28.5 | 27.8 |
| `t_editable_ms` | editierbar | 27.9 | 28.3 | 27.5 | 28.5 | 27.8 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.8 | 0.9 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.5 | 0.5 | 0.5 | 0.6 | 0.5 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 21.8 | 21.9 | 21.5 | 21.9 | 21.7 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 27.9 ms – erreicht; p95 28.3 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.28,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":27.73,"t_first_redraw_ms":14.83,"t_fonts_ms":3.36,"fonts_ms":0.89,"t_document_ms":3.02,"open_ms":0.53,"t_loaded_ms":14.33,"t_first_draw_ms":16.04,"t_first_frame_ms":27.80,"t_editable_ms":27.80,"rss_mb":21.67,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.39,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":28.43,"t_first_redraw_ms":15.50,"t_fonts_ms":3.48,"fonts_ms":0.89,"t_document_ms":3.13,"open_ms":0.53,"t_loaded_ms":15.00,"t_first_draw_ms":16.76,"t_first_frame_ms":28.50,"t_editable_ms":28.50,"rss_mb":21.64,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.33,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":28.02,"t_first_redraw_ms":15.20,"t_fonts_ms":3.42,"fonts_ms":0.89,"t_document_ms":3.08,"open_ms":0.53,"t_loaded_ms":14.67,"t_first_draw_ms":16.45,"t_first_frame_ms":28.09,"t_editable_ms":28.09,"rss_mb":21.67,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.27,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":28.08,"t_first_redraw_ms":14.99,"t_fonts_ms":3.37,"fonts_ms":0.89,"t_document_ms":3.03,"open_ms":0.52,"t_loaded_ms":14.45,"t_first_draw_ms":16.25,"t_first_frame_ms":28.17,"t_editable_ms":28.17,"rss_mb":21.83,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.31,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":27.80,"t_first_redraw_ms":14.79,"t_fonts_ms":3.38,"fonts_ms":0.88,"t_document_ms":3.05,"open_ms":0.53,"t_loaded_ms":14.28,"t_first_draw_ms":16.04,"t_first_frame_ms":27.87,"t_editable_ms":27.87,"rss_mb":21.67,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.32,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":27.81,"t_first_redraw_ms":14.79,"t_fonts_ms":3.42,"fonts_ms":0.91,"t_document_ms":3.07,"open_ms":0.55,"t_loaded_ms":14.30,"t_first_draw_ms":16.02,"t_first_frame_ms":27.88,"t_editable_ms":27.88,"rss_mb":21.70,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.43,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":27.67,"t_first_redraw_ms":14.86,"t_fonts_ms":3.54,"fonts_ms":0.91,"t_document_ms":3.17,"open_ms":0.52,"t_loaded_ms":14.35,"t_first_draw_ms":16.08,"t_first_frame_ms":27.73,"t_editable_ms":27.73,"rss_mb":21.69,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.25,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":27.67,"t_first_redraw_ms":14.80,"t_fonts_ms":3.31,"fonts_ms":0.88,"t_document_ms":2.98,"open_ms":0.54,"t_loaded_ms":14.31,"t_first_draw_ms":16.03,"t_first_frame_ms":27.74,"t_editable_ms":27.74,"rss_mb":21.91,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.30,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":27.43,"t_first_redraw_ms":14.61,"t_fonts_ms":3.36,"fonts_ms":0.87,"t_document_ms":3.03,"open_ms":0.52,"t_loaded_ms":14.13,"t_first_draw_ms":15.83,"t_first_frame_ms":27.50,"t_editable_ms":27.50,"rss_mb":21.80,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.24,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":27.42,"t_first_redraw_ms":14.64,"t_fonts_ms":3.31,"fonts_ms":0.86,"t_document_ms":2.96,"open_ms":0.51,"t_loaded_ms":14.14,"t_first_draw_ms":15.86,"t_first_frame_ms":27.49,"t_editable_ms":27.49,"rss_mb":21.83,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.26,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":27.81,"t_first_redraw_ms":14.96,"t_fonts_ms":3.30,"fonts_ms":0.85,"t_document_ms":2.97,"open_ms":0.51,"t_loaded_ms":14.47,"t_first_draw_ms":16.18,"t_first_frame_ms":27.88,"t_editable_ms":27.88,"rss_mb":21.79,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.35,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":27.72,"t_first_redraw_ms":14.84,"t_fonts_ms":3.47,"fonts_ms":0.90,"t_document_ms":3.12,"open_ms":0.54,"t_loaded_ms":14.34,"t_first_draw_ms":16.07,"t_first_frame_ms":27.78,"t_editable_ms":27.78,"rss_mb":21.77,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.27,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":27.73,"t_first_redraw_ms":14.59,"t_fonts_ms":3.33,"fonts_ms":0.86,"t_document_ms":2.99,"open_ms":0.51,"t_loaded_ms":14.11,"t_first_draw_ms":15.83,"t_first_frame_ms":27.80,"t_editable_ms":27.80,"rss_mb":21.54,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.28,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":27.67,"t_first_redraw_ms":14.61,"t_fonts_ms":3.35,"fonts_ms":0.90,"t_document_ms":2.99,"open_ms":0.53,"t_loaded_ms":14.11,"t_first_draw_ms":15.84,"t_first_frame_ms":27.74,"t_editable_ms":27.74,"rss_mb":21.81,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.44,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":27.92,"t_first_redraw_ms":15.03,"t_fonts_ms":3.54,"fonts_ms":0.89,"t_document_ms":3.20,"open_ms":0.53,"t_loaded_ms":14.53,"t_first_draw_ms":16.33,"t_first_frame_ms":27.99,"t_editable_ms":27.99,"rss_mb":21.74,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.24,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":28.14,"t_first_redraw_ms":15.06,"t_fonts_ms":3.33,"fonts_ms":0.89,"t_document_ms":2.97,"open_ms":0.52,"t_loaded_ms":14.56,"t_first_draw_ms":16.31,"t_first_frame_ms":28.23,"t_editable_ms":28.23,"rss_mb":21.69,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.39,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":28.19,"t_first_redraw_ms":15.08,"t_fonts_ms":3.48,"fonts_ms":0.88,"t_document_ms":3.15,"open_ms":0.52,"t_loaded_ms":14.55,"t_first_draw_ms":16.33,"t_first_frame_ms":28.27,"t_editable_ms":28.27,"rss_mb":21.77,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.34,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":27.78,"t_first_redraw_ms":14.96,"t_fonts_ms":3.43,"fonts_ms":0.90,"t_document_ms":3.08,"open_ms":0.52,"t_loaded_ms":14.47,"t_first_draw_ms":16.20,"t_first_frame_ms":27.85,"t_editable_ms":27.85,"rss_mb":21.63,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.31,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":27.62,"t_first_redraw_ms":14.75,"t_fonts_ms":3.37,"fonts_ms":0.87,"t_document_ms":3.05,"open_ms":0.52,"t_loaded_ms":14.20,"t_first_draw_ms":15.99,"t_first_frame_ms":27.69,"t_editable_ms":27.69,"rss_mb":21.85,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.28,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":27.86,"t_first_redraw_ms":14.82,"t_fonts_ms":3.35,"fonts_ms":0.90,"t_document_ms":2.99,"open_ms":0.52,"t_loaded_ms":14.32,"t_first_draw_ms":16.03,"t_first_frame_ms":27.93,"t_editable_ms":27.93,"rss_mb":21.88,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
