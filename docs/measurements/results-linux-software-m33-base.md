# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m33-base`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

Programm: Release-Build von d2c87c0, dem Stand vor M33 (`--binary`), 24 024 432 Bytes; Oberfläche englisch (vor M33 gab es nur Englisch).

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
| Programm | 24024432 Bytes, `/tmp/claude-1000/s/848873459748/scratchpad/strax-base` (`--binary`) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.9 | 2.0 | 1.9 | 2.0 | 1.9 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.7 | 3.5 | 2.7 | 11.5 | 11.5 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 3.1 | 3.1 | 2.9 | 3.2 | 3.1 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 14.3 | 15.0 | 14.0 | 15.1 | 14.6 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 14.3 | 15.0 | 14.1 | 15.1 | 14.6 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.8 | 14.4 | 13.5 | 14.5 | 14.0 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 15.8 | 16.5 | 15.5 | 16.6 | 16.1 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 29.5 | 31.7 | 29.0 | 36.2 | 29.6 |
| `t_editable_ms` | editierbar | 29.5 | 31.7 | 29.0 | 36.2 | 29.6 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.8 | 1.0 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.6 | 0.6 | 0.5 | 9.2 | 9.2 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.9 | 25.1 | 24.6 | 25.2 | 24.9 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 29.5 ms – erreicht; p95 31.7 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.95,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":14.64,"t_first_redraw_ms":14.61,"t_fonts_ms":3.12,"fonts_ms":0.91,"t_document_ms":11.48,"open_ms":9.23,"t_loaded_ms":14.03,"t_first_draw_ms":16.07,"t_first_frame_ms":29.64,"t_editable_ms":29.64,"rss_mb":24.87,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.92,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":14.16,"t_first_redraw_ms":14.12,"t_fonts_ms":3.08,"fonts_ms":0.90,"t_document_ms":2.76,"open_ms":0.57,"t_loaded_ms":13.58,"t_first_draw_ms":15.61,"t_first_frame_ms":29.01,"t_editable_ms":29.01,"rss_mb":25.12,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.88,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":14.33,"t_first_redraw_ms":14.29,"t_fonts_ms":3.03,"fonts_ms":0.89,"t_document_ms":2.73,"open_ms":0.57,"t_loaded_ms":13.75,"t_first_draw_ms":15.75,"t_first_frame_ms":29.78,"t_editable_ms":29.78,"rss_mb":25.18,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.90,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.14,"t_first_redraw_ms":14.10,"t_fonts_ms":3.03,"fonts_ms":0.90,"t_document_ms":2.70,"open_ms":0.55,"t_loaded_ms":13.54,"t_first_draw_ms":15.55,"t_first_frame_ms":29.69,"t_editable_ms":29.69,"rss_mb":25.00,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.88,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":14.23,"t_first_redraw_ms":14.19,"t_fonts_ms":3.04,"fonts_ms":0.89,"t_document_ms":2.72,"open_ms":0.56,"t_loaded_ms":13.64,"t_first_draw_ms":15.64,"t_first_frame_ms":29.74,"t_editable_ms":29.74,"rss_mb":25.13,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.90,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.30,"t_first_redraw_ms":14.26,"t_fonts_ms":3.05,"fonts_ms":0.89,"t_document_ms":2.73,"open_ms":0.55,"t_loaded_ms":13.67,"t_first_draw_ms":15.75,"t_first_frame_ms":29.40,"t_editable_ms":29.40,"rss_mb":24.90,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.90,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.67,"t_first_redraw_ms":14.63,"t_fonts_ms":3.08,"fonts_ms":0.91,"t_document_ms":2.73,"open_ms":0.55,"t_loaded_ms":14.05,"t_first_draw_ms":16.24,"t_first_frame_ms":30.08,"t_editable_ms":30.08,"rss_mb":24.73,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.95,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":14.24,"t_first_redraw_ms":14.20,"t_fonts_ms":3.09,"fonts_ms":0.90,"t_document_ms":2.81,"open_ms":0.59,"t_loaded_ms":13.67,"t_first_draw_ms":15.68,"t_first_frame_ms":29.43,"t_editable_ms":29.43,"rss_mb":24.91,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.92,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":15.04,"t_first_redraw_ms":15.00,"t_fonts_ms":3.09,"fonts_ms":0.91,"t_document_ms":2.74,"open_ms":0.54,"t_loaded_ms":14.27,"t_first_draw_ms":16.47,"t_first_frame_ms":36.16,"t_editable_ms":36.16,"rss_mb":24.65,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.95,"settings_ms":0.09,"session_ms":0.00,"t_window_ms":14.45,"t_first_redraw_ms":14.42,"t_fonts_ms":3.12,"fonts_ms":0.92,"t_document_ms":2.79,"open_ms":0.55,"t_loaded_ms":13.87,"t_first_draw_ms":15.88,"t_first_frame_ms":29.54,"t_editable_ms":29.54,"rss_mb":24.99,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.88,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":14.99,"t_first_redraw_ms":14.95,"t_fonts_ms":2.93,"fonts_ms":0.78,"t_document_ms":3.51,"open_ms":0.51,"t_loaded_ms":14.43,"t_first_draw_ms":16.41,"t_first_frame_ms":30.33,"t_editable_ms":30.33,"rss_mb":24.69,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.98,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":14.35,"t_first_redraw_ms":14.30,"t_fonts_ms":3.13,"fonts_ms":0.90,"t_document_ms":2.80,"open_ms":0.56,"t_loaded_ms":13.75,"t_first_draw_ms":15.78,"t_first_frame_ms":29.13,"t_editable_ms":29.13,"rss_mb":25.02,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.92,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":14.57,"t_first_redraw_ms":14.53,"t_fonts_ms":3.11,"fonts_ms":0.91,"t_document_ms":2.77,"open_ms":0.57,"t_loaded_ms":13.99,"t_first_draw_ms":16.00,"t_first_frame_ms":29.38,"t_editable_ms":29.38,"rss_mb":24.94,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.92,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.29,"t_first_redraw_ms":14.25,"t_fonts_ms":3.08,"fonts_ms":0.90,"t_document_ms":2.74,"open_ms":0.56,"t_loaded_ms":13.65,"t_first_draw_ms":15.73,"t_first_frame_ms":29.10,"t_editable_ms":29.10,"rss_mb":25.00,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.93,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":14.29,"t_first_redraw_ms":14.25,"t_fonts_ms":3.12,"fonts_ms":0.94,"t_document_ms":2.77,"open_ms":0.57,"t_loaded_ms":13.69,"t_first_draw_ms":15.71,"t_first_frame_ms":29.11,"t_editable_ms":29.11,"rss_mb":24.75,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.87,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.06,"t_first_redraw_ms":14.01,"t_fonts_ms":3.03,"fonts_ms":0.90,"t_document_ms":2.72,"open_ms":0.58,"t_loaded_ms":13.47,"t_first_draw_ms":15.50,"t_first_frame_ms":29.43,"t_editable_ms":29.43,"rss_mb":24.59,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.92,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":14.54,"t_first_redraw_ms":14.50,"t_fonts_ms":3.07,"fonts_ms":0.90,"t_document_ms":2.75,"open_ms":0.56,"t_loaded_ms":13.93,"t_first_draw_ms":15.98,"t_first_frame_ms":29.25,"t_editable_ms":29.25,"rss_mb":24.95,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.96,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.47,"t_first_redraw_ms":14.43,"t_fonts_ms":3.09,"fonts_ms":0.89,"t_document_ms":2.78,"open_ms":0.56,"t_loaded_ms":13.86,"t_first_draw_ms":16.21,"t_first_frame_ms":29.83,"t_editable_ms":29.83,"rss_mb":24.84,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.88,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":15.13,"t_first_redraw_ms":15.09,"t_fonts_ms":3.16,"fonts_ms":1.02,"t_document_ms":2.73,"open_ms":0.57,"t_loaded_ms":14.51,"t_first_draw_ms":16.59,"t_first_frame_ms":31.73,"t_editable_ms":31.73,"rss_mb":24.86,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.86,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.22,"t_first_redraw_ms":14.18,"t_fonts_ms":3.06,"fonts_ms":0.95,"t_document_ms":2.67,"open_ms":0.54,"t_loaded_ms":13.63,"t_first_draw_ms":15.64,"t_first_frame_ms":29.28,"t_editable_ms":29.28,"rss_mb":24.82,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
```

</details>
