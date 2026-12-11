# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label ribbon-fit-fit`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

Programm: Release-Build mit dem knappen Menüband (`first_fit.rs`, `--binary`), 24 123 312 Bytes; Oberfläche deutsch (`LANG=de_DE.UTF-8`, keine `interface_language`), Fenster 1200 px: das erste Bild misst vier Fassungen von „Start“.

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
| Programm | 24123312 Bytes, `/tmp/claude-1000/s/848873459748/scratchpad/strax-fit2` (`--binary`) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.9 | 2.0 | 1.8 | 2.0 | 1.9 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.8 | 2.8 | 2.6 | 2.8 | 2.8 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 3.1 | 3.2 | 2.9 | 3.2 | 3.1 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 14.8 | 15.2 | 14.6 | 15.2 | 14.8 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 14.9 | 15.2 | 14.7 | 15.3 | 14.9 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.7 | 14.0 | 13.4 | 14.0 | 13.7 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 16.3 | 16.6 | 16.1 | 17.0 | 16.2 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 29.5 | 30.0 | 29.3 | 30.0 | 29.4 |
| `t_editable_ms` | editierbar | 29.5 | 30.0 | 29.3 | 30.0 | 29.4 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.9 | 1.0 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.6 | 0.6 | 0.6 | 0.6 | 0.6 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 25.4 | 25.5 | 25.1 | 25.6 | 25.2 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 29.5 ms – erreicht; p95 30.0 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.93,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.87,"t_first_redraw_ms":14.81,"t_fonts_ms":3.12,"fonts_ms":0.92,"t_document_ms":2.78,"open_ms":0.56,"t_loaded_ms":13.66,"t_first_draw_ms":16.25,"t_first_frame_ms":29.38,"t_editable_ms":29.38,"rss_mb":25.21,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.85,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.84,"t_first_redraw_ms":14.77,"t_fonts_ms":2.99,"fonts_ms":0.88,"t_document_ms":2.71,"open_ms":0.56,"t_loaded_ms":13.60,"t_first_draw_ms":16.21,"t_first_frame_ms":29.47,"t_editable_ms":29.47,"rss_mb":25.34,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.91,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.93,"t_first_redraw_ms":14.87,"t_fonts_ms":3.06,"fonts_ms":0.88,"t_document_ms":2.76,"open_ms":0.57,"t_loaded_ms":13.72,"t_first_draw_ms":16.30,"t_first_frame_ms":29.39,"t_editable_ms":29.39,"rss_mb":25.19,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.78,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.69,"t_first_redraw_ms":14.63,"t_fonts_ms":2.94,"fonts_ms":0.90,"t_document_ms":2.62,"open_ms":0.57,"t_loaded_ms":13.49,"t_first_draw_ms":16.07,"t_first_frame_ms":29.32,"t_editable_ms":29.32,"rss_mb":25.44,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.00,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":14.90,"t_first_redraw_ms":14.83,"t_fonts_ms":3.17,"fonts_ms":0.90,"t_document_ms":2.83,"open_ms":0.56,"t_loaded_ms":13.69,"t_first_draw_ms":16.28,"t_first_frame_ms":29.50,"t_editable_ms":29.50,"rss_mb":25.47,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.94,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":15.27,"t_first_redraw_ms":15.18,"t_fonts_ms":3.19,"fonts_ms":1.00,"t_document_ms":2.84,"open_ms":0.63,"t_loaded_ms":13.98,"t_first_draw_ms":16.98,"t_first_frame_ms":30.00,"t_editable_ms":30.00,"rss_mb":25.48,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.84,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.68,"t_first_redraw_ms":14.61,"t_fonts_ms":3.00,"fonts_ms":0.90,"t_document_ms":2.69,"open_ms":0.57,"t_loaded_ms":13.45,"t_first_draw_ms":16.12,"t_first_frame_ms":29.49,"t_editable_ms":29.49,"rss_mb":25.23,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.86,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.76,"t_first_redraw_ms":14.69,"t_fonts_ms":3.05,"fonts_ms":0.91,"t_document_ms":2.71,"open_ms":0.55,"t_loaded_ms":13.49,"t_first_draw_ms":16.28,"t_first_frame_ms":29.46,"t_editable_ms":29.46,"rss_mb":25.18,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.91,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":15.25,"t_first_redraw_ms":15.19,"t_fonts_ms":3.10,"fonts_ms":0.91,"t_document_ms":2.79,"open_ms":0.57,"t_loaded_ms":14.03,"t_first_draw_ms":16.62,"t_first_frame_ms":29.96,"t_editable_ms":29.96,"rss_mb":25.08,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.91,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":14.96,"t_first_redraw_ms":14.90,"t_fonts_ms":3.05,"fonts_ms":0.91,"t_document_ms":2.74,"open_ms":0.56,"t_loaded_ms":13.75,"t_first_draw_ms":16.35,"t_first_frame_ms":29.50,"t_editable_ms":29.50,"rss_mb":25.47,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.97,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":14.97,"t_first_redraw_ms":14.90,"t_fonts_ms":3.14,"fonts_ms":0.91,"t_document_ms":2.82,"open_ms":0.59,"t_loaded_ms":13.74,"t_first_draw_ms":16.36,"t_first_frame_ms":29.66,"t_editable_ms":29.66,"rss_mb":25.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.95,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":14.99,"t_first_redraw_ms":14.93,"t_fonts_ms":3.13,"fonts_ms":0.90,"t_document_ms":2.79,"open_ms":0.55,"t_loaded_ms":13.79,"t_first_draw_ms":16.35,"t_first_frame_ms":29.37,"t_editable_ms":29.37,"rss_mb":25.32,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.96,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":15.01,"t_first_redraw_ms":14.94,"t_fonts_ms":3.11,"fonts_ms":0.90,"t_document_ms":2.79,"open_ms":0.56,"t_loaded_ms":13.76,"t_first_draw_ms":16.46,"t_first_frame_ms":29.50,"t_editable_ms":29.50,"rss_mb":25.42,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.93,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":14.86,"t_first_redraw_ms":14.80,"t_fonts_ms":3.10,"fonts_ms":0.91,"t_document_ms":2.79,"open_ms":0.59,"t_loaded_ms":13.65,"t_first_draw_ms":16.26,"t_first_frame_ms":29.47,"t_editable_ms":29.47,"rss_mb":25.37,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.95,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.82,"t_first_redraw_ms":14.75,"t_fonts_ms":3.08,"fonts_ms":0.88,"t_document_ms":2.80,"open_ms":0.58,"t_loaded_ms":13.60,"t_first_draw_ms":16.22,"t_first_frame_ms":29.43,"t_editable_ms":29.43,"rss_mb":25.57,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.77,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.69,"t_first_redraw_ms":14.63,"t_fonts_ms":2.92,"fonts_ms":0.89,"t_document_ms":2.59,"open_ms":0.55,"t_loaded_ms":13.49,"t_first_draw_ms":16.20,"t_first_frame_ms":29.34,"t_editable_ms":29.34,"rss_mb":25.31,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.94,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":15.03,"t_first_redraw_ms":14.96,"t_fonts_ms":3.13,"fonts_ms":0.92,"t_document_ms":2.77,"open_ms":0.55,"t_loaded_ms":13.82,"t_first_draw_ms":16.46,"t_first_frame_ms":29.64,"t_editable_ms":29.64,"rss_mb":25.43,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.83,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.78,"t_first_redraw_ms":14.71,"t_fonts_ms":3.02,"fonts_ms":0.92,"t_document_ms":2.67,"open_ms":0.57,"t_loaded_ms":13.57,"t_first_draw_ms":16.16,"t_first_frame_ms":29.44,"t_editable_ms":29.44,"rss_mb":25.26,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.95,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.90,"t_first_redraw_ms":14.83,"t_fonts_ms":3.12,"fonts_ms":0.93,"t_document_ms":2.77,"open_ms":0.56,"t_loaded_ms":13.69,"t_first_draw_ms":16.26,"t_first_frame_ms":29.27,"t_editable_ms":29.27,"rss_mb":25.28,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.87,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":14.78,"t_first_redraw_ms":14.69,"t_fonts_ms":3.01,"fonts_ms":0.90,"t_document_ms":2.71,"open_ms":0.57,"t_loaded_ms":13.55,"t_first_draw_ms":16.19,"t_first_frame_ms":29.51,"t_editable_ms":29.51,"rss_mb":25.40,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.2.0"}
```

</details>
