# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m33-m33`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

Programm: Release-Build mit M33 (Commit bd5e3cc und die Übersetzung der Oberfläche, `--binary`), 24 115 088 Bytes; Oberfläche deutsch, weil `LANG=de_DE.UTF-8` gesetzt und keine `interface_language` eingestellt war.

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
| `t_main_ms` | Prozessstart → `main` | 1.9 | 2.0 | 1.9 | 2.0 | 1.9 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.8 | 2.8 | 2.7 | 2.9 | 2.8 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 3.1 | 3.1 | 3.0 | 3.2 | 3.1 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 14.4 | 14.6 | 14.2 | 15.1 | 15.1 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 14.4 | 14.6 | 14.2 | 15.1 | 15.1 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.7 | 13.9 | 13.5 | 14.4 | 14.4 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 15.9 | 16.1 | 15.7 | 16.6 | 16.6 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 29.1 | 29.5 | 28.9 | 29.9 | 29.9 |
| `t_editable_ms` | editierbar | 29.1 | 29.5 | 28.9 | 29.9 | 29.9 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.9 | 0.9 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.6 | 0.6 | 0.5 | 0.6 | 0.6 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 25.0 | 25.1 | 24.7 | 25.2 | 25.0 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 29.1 ms – erreicht; p95 29.5 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.92,"settings_ms":0.07,"session_ms":0.02,"t_window_ms":15.09,"t_first_redraw_ms":15.05,"t_fonts_ms":3.09,"fonts_ms":0.89,"t_document_ms":2.77,"open_ms":0.56,"t_loaded_ms":14.39,"t_first_draw_ms":16.61,"t_first_frame_ms":29.86,"t_editable_ms":29.86,"rss_mb":24.98,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.91,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.29,"t_first_redraw_ms":14.25,"t_fonts_ms":3.10,"fonts_ms":0.93,"t_document_ms":2.76,"open_ms":0.58,"t_loaded_ms":13.59,"t_first_draw_ms":15.79,"t_first_frame_ms":29.10,"t_editable_ms":29.10,"rss_mb":25.10,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.96,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.62,"t_first_redraw_ms":14.58,"t_fonts_ms":3.15,"fonts_ms":0.93,"t_document_ms":2.80,"open_ms":0.57,"t_loaded_ms":13.94,"t_first_draw_ms":16.08,"t_first_frame_ms":29.32,"t_editable_ms":29.32,"rss_mb":25.19,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.87,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":14.44,"t_first_redraw_ms":14.40,"t_fonts_ms":3.03,"fonts_ms":0.90,"t_document_ms":2.69,"open_ms":0.55,"t_loaded_ms":13.72,"t_first_draw_ms":15.86,"t_first_frame_ms":29.12,"t_editable_ms":29.12,"rss_mb":25.07,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.91,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.45,"t_first_redraw_ms":14.41,"t_fonts_ms":3.09,"fonts_ms":0.92,"t_document_ms":2.73,"open_ms":0.55,"t_loaded_ms":13.74,"t_first_draw_ms":15.89,"t_first_frame_ms":29.33,"t_editable_ms":29.33,"rss_mb":25.13,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.94,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.30,"t_first_redraw_ms":14.26,"t_fonts_ms":3.09,"fonts_ms":0.89,"t_document_ms":2.77,"open_ms":0.55,"t_loaded_ms":13.60,"t_first_draw_ms":15.85,"t_first_frame_ms":28.96,"t_editable_ms":28.96,"rss_mb":25.01,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.97,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":14.36,"t_first_redraw_ms":14.31,"t_fonts_ms":3.12,"fonts_ms":0.90,"t_document_ms":2.81,"open_ms":0.57,"t_loaded_ms":13.65,"t_first_draw_ms":15.82,"t_first_frame_ms":28.98,"t_editable_ms":28.98,"rss_mb":24.87,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.90,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":14.49,"t_first_redraw_ms":14.45,"t_fonts_ms":3.12,"fonts_ms":0.93,"t_document_ms":2.72,"open_ms":0.53,"t_loaded_ms":13.80,"t_first_draw_ms":15.92,"t_first_frame_ms":29.15,"t_editable_ms":29.15,"rss_mb":24.95,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.95,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.42,"t_first_redraw_ms":14.38,"t_fonts_ms":3.11,"fonts_ms":0.89,"t_document_ms":2.78,"open_ms":0.55,"t_loaded_ms":13.72,"t_first_draw_ms":15.89,"t_first_frame_ms":29.46,"t_editable_ms":29.46,"rss_mb":25.03,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.89,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.37,"t_first_redraw_ms":14.33,"t_fonts_ms":3.03,"fonts_ms":0.90,"t_document_ms":2.72,"open_ms":0.57,"t_loaded_ms":13.61,"t_first_draw_ms":15.86,"t_first_frame_ms":29.32,"t_editable_ms":29.32,"rss_mb":24.79,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.91,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.19,"t_first_redraw_ms":14.15,"t_fonts_ms":3.07,"fonts_ms":0.90,"t_document_ms":2.75,"open_ms":0.56,"t_loaded_ms":13.51,"t_first_draw_ms":15.67,"t_first_frame_ms":28.93,"t_editable_ms":28.93,"rss_mb":24.94,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.90,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.46,"t_first_redraw_ms":14.42,"t_fonts_ms":3.06,"fonts_ms":0.91,"t_document_ms":2.74,"open_ms":0.57,"t_loaded_ms":13.75,"t_first_draw_ms":15.93,"t_first_frame_ms":29.15,"t_editable_ms":29.15,"rss_mb":24.70,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.90,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.50,"t_first_redraw_ms":14.47,"t_fonts_ms":3.06,"fonts_ms":0.89,"t_document_ms":2.72,"open_ms":0.54,"t_loaded_ms":13.82,"t_first_draw_ms":15.92,"t_first_frame_ms":29.13,"t_editable_ms":29.13,"rss_mb":25.12,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.95,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.35,"t_first_redraw_ms":14.31,"t_fonts_ms":3.11,"fonts_ms":0.90,"t_document_ms":2.80,"open_ms":0.57,"t_loaded_ms":13.67,"t_first_draw_ms":15.76,"t_first_frame_ms":28.90,"t_editable_ms":28.90,"rss_mb":25.10,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.96,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":14.62,"t_first_redraw_ms":14.57,"t_fonts_ms":3.16,"fonts_ms":0.90,"t_document_ms":2.87,"open_ms":0.62,"t_loaded_ms":13.91,"t_first_draw_ms":16.03,"t_first_frame_ms":29.31,"t_editable_ms":29.31,"rss_mb":24.97,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.89,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.51,"t_first_redraw_ms":14.47,"t_fonts_ms":3.07,"fonts_ms":0.92,"t_document_ms":2.71,"open_ms":0.55,"t_loaded_ms":13.84,"t_first_draw_ms":15.97,"t_first_frame_ms":29.35,"t_editable_ms":29.35,"rss_mb":24.98,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.89,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":14.20,"t_first_redraw_ms":14.16,"t_fonts_ms":3.05,"fonts_ms":0.90,"t_document_ms":2.72,"open_ms":0.56,"t_loaded_ms":13.50,"t_first_draw_ms":15.69,"t_first_frame_ms":29.09,"t_editable_ms":29.09,"rss_mb":25.02,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.95,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.42,"t_first_redraw_ms":14.38,"t_fonts_ms":3.11,"fonts_ms":0.89,"t_document_ms":2.78,"open_ms":0.55,"t_loaded_ms":13.72,"t_first_draw_ms":15.88,"t_first_frame_ms":29.31,"t_editable_ms":29.31,"rss_mb":24.93,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.90,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.33,"t_first_redraw_ms":14.29,"t_fonts_ms":3.06,"fonts_ms":0.89,"t_document_ms":2.74,"open_ms":0.57,"t_loaded_ms":13.65,"t_first_draw_ms":15.75,"t_first_frame_ms":28.98,"t_editable_ms":28.98,"rss_mb":24.86,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.93,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.47,"t_first_redraw_ms":14.43,"t_fonts_ms":3.10,"fonts_ms":0.90,"t_document_ms":2.78,"open_ms":0.57,"t_loaded_ms":13.80,"t_first_draw_ms":15.89,"t_first_frame_ms":29.15,"t_editable_ms":29.15,"rss_mb":24.80,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
```

</details>
