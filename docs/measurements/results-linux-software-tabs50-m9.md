# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 10 --label m9 --session-tabs 50`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Sitzung | ein Fenster mit 50 Tabs, die Datei als letzter und aktiver (`--session-tabs 50`); geladen wird nur der aktive |
| Einstellungen | settings.toml aus der Vorlage, unverändert (eigener Ordner unter `target/`) |
| Läufe | 10 |
| Programm | 14295336 Bytes, Commit 9634574 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.7 | 1.8 | 1.7 | 1.8 | 1.8 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.6 | 2.7 | 2.6 | 2.7 | 2.7 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.9 | 3.1 | 2.9 | 3.1 | 3.0 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 14.0 | 14.3 | 13.8 | 14.3 | 14.0 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 25.7 | 26.3 | 25.6 | 26.3 | 25.8 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.3 | 13.6 | 13.1 | 13.6 | 13.3 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 15.7 | 16.0 | 15.5 | 16.0 | 15.7 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 25.8 | 26.4 | 25.7 | 26.4 | 25.9 |
| `t_editable_ms` | editierbar | 25.8 | 26.4 | 25.7 | 26.4 | 25.9 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 1.0 | 0.9 | 1.0 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.6 | 0.6 | 0.5 | 0.6 | 0.6 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 21.7 | 21.9 | 21.6 | 21.9 | 21.9 |
| `tabs` | Tabs im Fenster | 50.0 | 50.0 | 50.0 | 50.0 | 50.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 25.8 ms – erreicht; p95 26.4 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.76,"settings_ms":0.06,"session_ms":0.12,"t_window_ms":25.84,"t_first_redraw_ms":14.02,"t_fonts_ms":2.98,"fonts_ms":0.89,"t_document_ms":2.68,"open_ms":0.58,"t_loaded_ms":13.32,"t_first_draw_ms":15.72,"t_first_frame_ms":25.92,"t_editable_ms":25.92,"rss_mb":21.95,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.71,"settings_ms":0.05,"session_ms":0.13,"t_window_ms":25.63,"t_first_redraw_ms":13.86,"t_fonts_ms":2.90,"fonts_ms":0.88,"t_document_ms":2.59,"open_ms":0.56,"t_loaded_ms":13.14,"t_first_draw_ms":15.52,"t_first_frame_ms":25.70,"t_editable_ms":25.70,"rss_mb":21.71,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.73,"settings_ms":0.05,"session_ms":0.13,"t_window_ms":25.72,"t_first_redraw_ms":14.03,"t_fonts_ms":2.92,"fonts_ms":0.88,"t_document_ms":2.63,"open_ms":0.57,"t_loaded_ms":13.32,"t_first_draw_ms":15.69,"t_first_frame_ms":25.80,"t_editable_ms":25.80,"rss_mb":21.77,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.74,"settings_ms":0.05,"session_ms":0.13,"t_window_ms":25.99,"t_first_redraw_ms":14.28,"t_fonts_ms":2.92,"fonts_ms":0.88,"t_document_ms":2.63,"open_ms":0.57,"t_loaded_ms":13.59,"t_first_draw_ms":15.90,"t_first_frame_ms":26.07,"t_editable_ms":26.07,"rss_mb":21.59,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.73,"settings_ms":0.05,"session_ms":0.13,"t_window_ms":25.71,"t_first_redraw_ms":13.84,"t_fonts_ms":2.92,"fonts_ms":0.88,"t_document_ms":2.61,"open_ms":0.54,"t_loaded_ms":13.14,"t_first_draw_ms":15.46,"t_first_frame_ms":25.79,"t_editable_ms":25.79,"rss_mb":21.75,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.72,"settings_ms":0.05,"session_ms":0.13,"t_window_ms":26.01,"t_first_redraw_ms":14.21,"t_fonts_ms":2.92,"fonts_ms":0.90,"t_document_ms":2.62,"open_ms":0.56,"t_loaded_ms":13.50,"t_first_draw_ms":15.83,"t_first_frame_ms":26.09,"t_editable_ms":26.09,"rss_mb":21.56,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.75,"settings_ms":0.05,"session_ms":0.13,"t_window_ms":25.76,"t_first_redraw_ms":14.01,"t_fonts_ms":3.06,"fonts_ms":1.00,"t_document_ms":2.65,"open_ms":0.57,"t_loaded_ms":13.33,"t_first_draw_ms":15.69,"t_first_frame_ms":25.84,"t_editable_ms":25.84,"rss_mb":21.62,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.69,"settings_ms":0.05,"session_ms":0.13,"t_window_ms":25.73,"t_first_redraw_ms":13.89,"t_fonts_ms":2.90,"fonts_ms":0.90,"t_document_ms":2.63,"open_ms":0.60,"t_loaded_ms":13.19,"t_first_draw_ms":15.51,"t_first_frame_ms":25.80,"t_editable_ms":25.80,"rss_mb":21.66,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.70,"settings_ms":0.05,"session_ms":0.12,"t_window_ms":25.63,"t_first_redraw_ms":14.02,"t_fonts_ms":2.93,"fonts_ms":0.89,"t_document_ms":2.65,"open_ms":0.60,"t_loaded_ms":13.29,"t_first_draw_ms":15.65,"t_first_frame_ms":25.70,"t_editable_ms":25.70,"rss_mb":21.73,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.74,"settings_ms":0.05,"session_ms":0.12,"t_window_ms":26.26,"t_first_redraw_ms":14.32,"t_fonts_ms":3.03,"fonts_ms":0.97,"t_document_ms":2.63,"open_ms":0.56,"t_loaded_ms":13.59,"t_first_draw_ms":16.04,"t_first_frame_ms":26.35,"t_editable_ms":26.35,"rss_mb":21.80,"file_bytes":102402.00,"lines":1475.00,"tabs":50.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
