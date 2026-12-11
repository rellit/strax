# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label ribbon-fit-m33`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

Programm: Release-Build von c66bc1c, vor dem knappen Menüband (`--binary`), 24 115 088 Bytes; Oberfläche deutsch (`LANG=de_DE.UTF-8`, keine `interface_language`), Fenster 1200 px, „Start“ scrollt.

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-11 |
| System | Arch Linux, Kernel 7.3.7-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über X11 (`DISPLAY=:99`) |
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
| Programm | 24115088 Bytes, `/tmp/claude-1000/s/848873459748/scratchpad/strax-m33` (`--binary`) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.9 | 1.9 | 1.7 | 1.9 | 1.9 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.7 | 2.8 | 2.6 | 2.8 | 2.7 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 3.0 | 3.1 | 2.9 | 3.1 | 3.1 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 14.2 | 14.5 | 14.0 | 14.8 | 14.4 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 14.2 | 14.6 | 14.0 | 14.8 | 14.4 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.6 | 13.8 | 13.3 | 14.2 | 13.7 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 15.7 | 16.0 | 15.5 | 16.3 | 15.9 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 29.0 | 29.3 | 28.7 | 30.1 | 29.2 |
| `t_editable_ms` | editierbar | 29.0 | 29.3 | 28.7 | 30.1 | 29.2 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.9 | 1.0 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.6 | 0.6 | 0.5 | 0.6 | 0.6 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 25.0 | 25.2 | 24.8 | 25.3 | 25.2 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 29.0 ms – erreicht; p95 29.3 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.91,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":14.42,"t_first_redraw_ms":14.38,"t_fonts_ms":3.07,"fonts_ms":0.90,"t_document_ms":2.74,"open_ms":0.55,"t_loaded_ms":13.74,"t_first_draw_ms":15.90,"t_first_frame_ms":29.23,"t_editable_ms":29.23,"rss_mb":25.21,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.86,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.85,"t_first_redraw_ms":14.81,"t_fonts_ms":3.02,"fonts_ms":0.89,"t_document_ms":2.70,"open_ms":0.56,"t_loaded_ms":14.18,"t_first_draw_ms":16.27,"t_first_frame_ms":30.14,"t_editable_ms":30.14,"rss_mb":24.90,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.72,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.08,"t_first_redraw_ms":14.04,"t_fonts_ms":2.88,"fonts_ms":0.89,"t_document_ms":2.56,"open_ms":0.55,"t_loaded_ms":13.41,"t_first_draw_ms":15.51,"t_first_frame_ms":28.88,"t_editable_ms":28.88,"rss_mb":25.26,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.78,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.05,"t_first_redraw_ms":14.01,"t_fonts_ms":2.93,"fonts_ms":0.89,"t_document_ms":2.59,"open_ms":0.54,"t_loaded_ms":13.37,"t_first_draw_ms":15.49,"t_first_frame_ms":28.89,"t_editable_ms":28.89,"rss_mb":24.89,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.95,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":14.29,"t_first_redraw_ms":14.25,"t_fonts_ms":3.12,"fonts_ms":0.90,"t_document_ms":2.81,"open_ms":0.57,"t_loaded_ms":13.61,"t_first_draw_ms":15.72,"t_first_frame_ms":29.11,"t_editable_ms":29.11,"rss_mb":24.95,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.77,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.38,"t_first_redraw_ms":14.34,"t_fonts_ms":2.94,"fonts_ms":0.91,"t_document_ms":2.58,"open_ms":0.54,"t_loaded_ms":13.66,"t_first_draw_ms":15.83,"t_first_frame_ms":29.09,"t_editable_ms":29.09,"rss_mb":24.99,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.95,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.50,"t_first_redraw_ms":14.46,"t_fonts_ms":3.11,"fonts_ms":0.89,"t_document_ms":2.79,"open_ms":0.56,"t_loaded_ms":13.82,"t_first_draw_ms":15.93,"t_first_frame_ms":29.08,"t_editable_ms":29.08,"rss_mb":24.95,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.82,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.01,"t_first_redraw_ms":13.97,"t_fonts_ms":2.97,"fonts_ms":0.90,"t_document_ms":2.64,"open_ms":0.56,"t_loaded_ms":13.33,"t_first_draw_ms":15.49,"t_first_frame_ms":29.14,"t_editable_ms":29.14,"rss_mb":25.05,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.84,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":14.11,"t_first_redraw_ms":14.07,"t_fonts_ms":3.00,"fonts_ms":0.91,"t_document_ms":2.67,"open_ms":0.56,"t_loaded_ms":13.42,"t_first_draw_ms":15.55,"t_first_frame_ms":28.74,"t_editable_ms":28.74,"rss_mb":24.87,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.78,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.20,"t_first_redraw_ms":14.15,"t_fonts_ms":2.93,"fonts_ms":0.88,"t_document_ms":2.58,"open_ms":0.53,"t_loaded_ms":13.50,"t_first_draw_ms":15.62,"t_first_frame_ms":28.77,"t_editable_ms":28.77,"rss_mb":24.90,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.88,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.27,"t_first_redraw_ms":14.23,"t_fonts_ms":3.03,"fonts_ms":0.89,"t_document_ms":2.72,"open_ms":0.57,"t_loaded_ms":13.59,"t_first_draw_ms":15.78,"t_first_frame_ms":29.18,"t_editable_ms":29.18,"rss_mb":25.03,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.87,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.22,"t_first_redraw_ms":14.18,"t_fonts_ms":3.02,"fonts_ms":0.90,"t_document_ms":2.70,"open_ms":0.57,"t_loaded_ms":13.51,"t_first_draw_ms":15.65,"t_first_frame_ms":28.83,"t_editable_ms":28.83,"rss_mb":25.02,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.83,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.47,"t_first_redraw_ms":14.42,"t_fonts_ms":2.99,"fonts_ms":0.91,"t_document_ms":2.68,"open_ms":0.58,"t_loaded_ms":13.79,"t_first_draw_ms":15.91,"t_first_frame_ms":29.32,"t_editable_ms":29.32,"rss_mb":25.15,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.95,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":14.55,"t_first_redraw_ms":14.51,"t_fonts_ms":3.15,"fonts_ms":0.92,"t_document_ms":2.77,"open_ms":0.54,"t_loaded_ms":13.85,"t_first_draw_ms":15.99,"t_first_frame_ms":29.16,"t_editable_ms":29.16,"rss_mb":24.83,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.83,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.05,"t_first_redraw_ms":14.01,"t_fonts_ms":2.98,"fonts_ms":0.90,"t_document_ms":2.64,"open_ms":0.55,"t_loaded_ms":13.38,"t_first_draw_ms":15.55,"t_first_frame_ms":28.80,"t_editable_ms":28.80,"rss_mb":25.13,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.88,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.17,"t_first_redraw_ms":14.13,"t_fonts_ms":3.03,"fonts_ms":0.91,"t_document_ms":2.73,"open_ms":0.58,"t_loaded_ms":13.50,"t_first_draw_ms":15.68,"t_first_frame_ms":29.00,"t_editable_ms":29.00,"rss_mb":24.93,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.88,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.47,"t_first_redraw_ms":14.43,"t_fonts_ms":3.13,"fonts_ms":0.98,"t_document_ms":2.72,"open_ms":0.57,"t_loaded_ms":13.78,"t_first_draw_ms":15.92,"t_first_frame_ms":29.09,"t_editable_ms":29.09,"rss_mb":24.92,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.90,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.24,"t_first_redraw_ms":14.20,"t_fonts_ms":3.03,"fonts_ms":0.88,"t_document_ms":2.70,"open_ms":0.54,"t_loaded_ms":13.55,"t_first_draw_ms":15.68,"t_first_frame_ms":28.96,"t_editable_ms":28.96,"rss_mb":25.11,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.84,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.23,"t_first_redraw_ms":14.19,"t_fonts_ms":3.02,"fonts_ms":0.93,"t_document_ms":2.63,"open_ms":0.54,"t_loaded_ms":13.54,"t_first_draw_ms":15.66,"t_first_frame_ms":28.83,"t_editable_ms":28.83,"rss_mb":25.05,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.87,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.26,"t_first_redraw_ms":14.22,"t_fonts_ms":3.04,"fonts_ms":0.90,"t_document_ms":2.69,"open_ms":0.55,"t_loaded_ms":13.58,"t_first_draw_ms":15.69,"t_first_frame_ms":28.89,"t_editable_ms":28.89,"rss_mb":25.10,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
```

</details>
