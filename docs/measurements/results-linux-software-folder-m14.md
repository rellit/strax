# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m14 --session-folder .`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Sitzung | ein Fenster, die Datei als einziger Tab; im Fenster ist der Ordner `.` geöffnet und der Dateibaum eingeblendet (`--session-folder`) |
| Einstellungen | settings.toml aus der Vorlage, unverändert (eigener Ordner unter `target/`) |
| Läufe | 20 |
| Programm | 22403696 Bytes, Commit 4b1ac9c (mit lokalen Änderungen) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.8 | 1.9 | 1.5 | 1.9 | 1.8 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.5 | 2.7 | 2.4 | 2.8 | 2.6 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.9 | 3.0 | 2.6 | 3.0 | 2.9 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 13.8 | 14.2 | 13.2 | 14.2 | 14.2 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 13.9 | 14.2 | 13.2 | 14.3 | 14.3 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.3 | 13.7 | 12.7 | 13.7 | 13.7 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 15.2 | 15.6 | 14.6 | 15.7 | 15.7 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 28.3 | 28.6 | 27.6 | 28.7 | 28.6 |
| `t_editable_ms` | editierbar | 28.3 | 28.6 | 27.6 | 28.7 | 28.6 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.9 | 0.9 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.6 | 0.6 | 0.5 | 0.6 | 0.6 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.7 | 23.8 | 23.2 | 23.8 | 23.7 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 28.3 ms – erreicht; p95 28.6 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.83,"settings_ms":0.07,"session_ms":0.03,"t_window_ms":14.26,"t_first_redraw_ms":14.22,"t_fonts_ms":2.94,"fonts_ms":0.89,"t_document_ms":2.64,"open_ms":0.55,"t_loaded_ms":13.67,"t_first_draw_ms":15.65,"t_first_frame_ms":28.60,"t_editable_ms":28.60,"rss_mb":23.73,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.62,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":13.68,"t_first_redraw_ms":13.65,"t_fonts_ms":2.69,"fonts_ms":0.86,"t_document_ms":2.42,"open_ms":0.56,"t_loaded_ms":13.12,"t_first_draw_ms":15.03,"t_first_frame_ms":28.04,"t_editable_ms":28.04,"rss_mb":23.24,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.86,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":13.90,"t_first_redraw_ms":13.86,"t_fonts_ms":2.97,"fonts_ms":0.89,"t_document_ms":2.69,"open_ms":0.58,"t_loaded_ms":13.33,"t_first_draw_ms":15.30,"t_first_frame_ms":28.63,"t_editable_ms":28.63,"rss_mb":23.33,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.72,"settings_ms":0.07,"session_ms":0.02,"t_window_ms":14.01,"t_first_redraw_ms":13.97,"t_fonts_ms":2.82,"fonts_ms":0.89,"t_document_ms":2.50,"open_ms":0.55,"t_loaded_ms":13.43,"t_first_draw_ms":15.40,"t_first_frame_ms":28.34,"t_editable_ms":28.34,"rss_mb":23.77,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.54,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":13.25,"t_first_redraw_ms":13.22,"t_fonts_ms":2.63,"fonts_ms":0.87,"t_document_ms":2.37,"open_ms":0.61,"t_loaded_ms":12.71,"t_first_draw_ms":14.59,"t_first_frame_ms":27.59,"t_editable_ms":27.59,"rss_mb":23.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.77,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":14.16,"t_first_redraw_ms":14.13,"t_fonts_ms":2.88,"fonts_ms":0.90,"t_document_ms":2.55,"open_ms":0.56,"t_loaded_ms":13.59,"t_first_draw_ms":15.56,"t_first_frame_ms":28.56,"t_editable_ms":28.56,"rss_mb":23.24,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.59,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":13.48,"t_first_redraw_ms":13.44,"t_fonts_ms":2.70,"fonts_ms":0.88,"t_document_ms":2.37,"open_ms":0.55,"t_loaded_ms":12.91,"t_first_draw_ms":14.84,"t_first_frame_ms":27.98,"t_editable_ms":27.98,"rss_mb":23.76,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.65,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":13.61,"t_first_redraw_ms":13.57,"t_fonts_ms":2.78,"fonts_ms":0.89,"t_document_ms":2.45,"open_ms":0.56,"t_loaded_ms":13.03,"t_first_draw_ms":14.97,"t_first_frame_ms":28.12,"t_editable_ms":28.12,"rss_mb":23.71,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.88,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":13.93,"t_first_redraw_ms":13.89,"t_fonts_ms":2.99,"fonts_ms":0.88,"t_document_ms":2.69,"open_ms":0.56,"t_loaded_ms":13.37,"t_first_draw_ms":15.28,"t_first_frame_ms":28.31,"t_editable_ms":28.31,"rss_mb":23.56,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.66,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":13.73,"t_first_redraw_ms":13.70,"t_fonts_ms":2.77,"fonts_ms":0.90,"t_document_ms":2.43,"open_ms":0.55,"t_loaded_ms":13.15,"t_first_draw_ms":15.10,"t_first_frame_ms":28.03,"t_editable_ms":28.03,"rss_mb":23.70,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.75,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":13.76,"t_first_redraw_ms":13.73,"t_fonts_ms":2.85,"fonts_ms":0.88,"t_document_ms":2.55,"open_ms":0.56,"t_loaded_ms":13.19,"t_first_draw_ms":15.15,"t_first_frame_ms":28.17,"t_editable_ms":28.17,"rss_mb":23.62,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.91,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":14.15,"t_first_redraw_ms":14.12,"t_fonts_ms":3.03,"fonts_ms":0.90,"t_document_ms":2.76,"open_ms":0.59,"t_loaded_ms":13.57,"t_first_draw_ms":15.58,"t_first_frame_ms":28.55,"t_editable_ms":28.55,"rss_mb":23.73,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.64,"settings_ms":0.06,"session_ms":0.03,"t_window_ms":14.06,"t_first_redraw_ms":14.03,"t_fonts_ms":2.73,"fonts_ms":0.88,"t_document_ms":2.43,"open_ms":0.56,"t_loaded_ms":13.50,"t_first_draw_ms":15.42,"t_first_frame_ms":28.58,"t_editable_ms":28.58,"rss_mb":23.45,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.82,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":13.81,"t_first_redraw_ms":13.78,"t_fonts_ms":2.92,"fonts_ms":0.88,"t_document_ms":2.59,"open_ms":0.54,"t_loaded_ms":13.23,"t_first_draw_ms":15.20,"t_first_frame_ms":28.24,"t_editable_ms":28.24,"rss_mb":23.75,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.77,"settings_ms":0.07,"session_ms":0.02,"t_window_ms":14.24,"t_first_redraw_ms":14.21,"t_fonts_ms":2.89,"fonts_ms":0.88,"t_document_ms":2.55,"open_ms":0.53,"t_loaded_ms":13.67,"t_first_draw_ms":15.61,"t_first_frame_ms":28.66,"t_editable_ms":28.66,"rss_mb":23.65,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.72,"settings_ms":0.06,"session_ms":0.03,"t_window_ms":13.75,"t_first_redraw_ms":13.71,"t_fonts_ms":2.84,"fonts_ms":0.89,"t_document_ms":2.50,"open_ms":0.54,"t_loaded_ms":13.18,"t_first_draw_ms":15.14,"t_first_frame_ms":28.30,"t_editable_ms":28.30,"rss_mb":23.53,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.82,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":13.90,"t_first_redraw_ms":13.87,"t_fonts_ms":2.94,"fonts_ms":0.89,"t_document_ms":2.61,"open_ms":0.55,"t_loaded_ms":13.32,"t_first_draw_ms":15.28,"t_first_frame_ms":28.49,"t_editable_ms":28.49,"rss_mb":23.74,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.89,"settings_ms":0.06,"session_ms":0.02,"t_window_ms":13.91,"t_first_redraw_ms":13.88,"t_fonts_ms":3.03,"fonts_ms":0.89,"t_document_ms":2.68,"open_ms":0.54,"t_loaded_ms":13.34,"t_first_draw_ms":15.33,"t_first_frame_ms":28.48,"t_editable_ms":28.48,"rss_mb":23.75,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.80,"settings_ms":0.06,"session_ms":0.03,"t_window_ms":13.79,"t_first_redraw_ms":13.76,"t_fonts_ms":2.92,"fonts_ms":0.87,"t_document_ms":2.59,"open_ms":0.53,"t_loaded_ms":13.22,"t_first_draw_ms":15.19,"t_first_frame_ms":28.29,"t_editable_ms":28.29,"rss_mb":23.76,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.65,"settings_ms":0.05,"session_ms":0.02,"t_window_ms":13.57,"t_first_redraw_ms":13.53,"t_fonts_ms":2.76,"fonts_ms":0.91,"t_document_ms":2.43,"open_ms":0.56,"t_loaded_ms":12.99,"t_first_draw_ms":14.98,"t_first_frame_ms":28.05,"t_editable_ms":28.05,"rss_mb":23.40,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
