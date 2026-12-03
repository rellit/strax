# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m10-eigene-schrift --before 'printf 'font_family = "DejaVu Sans Mono"\n' > target/bench-startup/config/settings.toml'`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Einstellungen | settings.toml mit nur `font_family = "DejaVu Sans Mono"` (eigener Ordner unter `target/`, vor jedem Lauf geschrieben) |
| Läufe | 20 |
| Programm | 14674152 Bytes, Commit cbb3a57 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 2.1 | 2.2 | 2.0 | 2.2 | 2.1 |
| `settings_ms` | Dauer settings.toml lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.9 | 3.0 | 2.8 | 3.0 | 2.9 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 3.2 | 3.3 | 3.0 | 3.3 | 3.2 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 14.5 | 14.8 | 14.3 | 14.9 | 14.5 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 28.3 | 28.9 | 28.0 | 29.3 | 28.3 |
| `t_loaded_ms` | Dokument in der Oberfläche | 14.1 | 14.2 | 13.9 | 14.4 | 14.0 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 15.8 | 16.5 | 15.6 | 16.5 | 15.8 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 28.4 | 28.9 | 28.1 | 29.4 | 28.4 |
| `t_editable_ms` | editierbar | 28.4 | 28.9 | 28.1 | 29.4 | 28.4 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.8 | 0.9 | 0.8 | 0.9 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.5 | 0.5 | 0.5 | 0.5 | 0.5 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.5 | 24.9 | 24.1 | 24.9 | 24.2 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 28.4 ms – erreicht; p95 28.9 ms – erreicht. Vor jedem Lauf lief `printf 'font_family = "DejaVu Sans Mono"\n' > target/bench-startup/config/settings.toml` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.15,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":28.28,"t_first_redraw_ms":14.50,"t_fonts_ms":3.18,"fonts_ms":0.86,"t_document_ms":2.85,"open_ms":0.51,"t_loaded_ms":14.03,"t_first_draw_ms":15.77,"t_first_frame_ms":28.36,"t_editable_ms":28.36,"rss_mb":24.16,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.04,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":28.15,"t_first_redraw_ms":14.38,"t_fonts_ms":3.06,"fonts_ms":0.85,"t_document_ms":2.75,"open_ms":0.53,"t_loaded_ms":13.93,"t_first_draw_ms":15.66,"t_first_frame_ms":28.21,"t_editable_ms":28.21,"rss_mb":24.68,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.21,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":28.45,"t_first_redraw_ms":14.60,"t_fonts_ms":3.25,"fonts_ms":0.85,"t_document_ms":2.92,"open_ms":0.51,"t_loaded_ms":14.14,"t_first_draw_ms":15.96,"t_first_frame_ms":28.52,"t_editable_ms":28.52,"rss_mb":24.93,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.08,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":29.33,"t_first_redraw_ms":14.66,"t_fonts_ms":3.05,"fonts_ms":0.81,"t_document_ms":2.81,"open_ms":0.54,"t_loaded_ms":14.07,"t_first_draw_ms":16.47,"t_first_frame_ms":29.40,"t_editable_ms":29.40,"rss_mb":24.69,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.11,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":28.34,"t_first_redraw_ms":14.44,"t_fonts_ms":3.12,"fonts_ms":0.84,"t_document_ms":2.81,"open_ms":0.51,"t_loaded_ms":13.98,"t_first_draw_ms":15.77,"t_first_frame_ms":28.42,"t_editable_ms":28.42,"rss_mb":24.86,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.25,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":28.43,"t_first_redraw_ms":14.66,"t_fonts_ms":3.32,"fonts_ms":0.89,"t_document_ms":2.96,"open_ms":0.53,"t_loaded_ms":14.21,"t_first_draw_ms":15.95,"t_first_frame_ms":28.49,"t_editable_ms":28.49,"rss_mb":24.35,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.15,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":28.25,"t_first_redraw_ms":14.47,"t_fonts_ms":3.16,"fonts_ms":0.84,"t_document_ms":2.87,"open_ms":0.54,"t_loaded_ms":14.01,"t_first_draw_ms":15.73,"t_first_frame_ms":28.32,"t_editable_ms":28.32,"rss_mb":24.52,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.20,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":28.25,"t_first_redraw_ms":14.58,"t_fonts_ms":3.21,"fonts_ms":0.84,"t_document_ms":2.91,"open_ms":0.52,"t_loaded_ms":14.14,"t_first_draw_ms":15.86,"t_first_frame_ms":28.32,"t_editable_ms":28.32,"rss_mb":24.46,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.13,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":28.19,"t_first_redraw_ms":14.41,"t_fonts_ms":3.15,"fonts_ms":0.85,"t_document_ms":2.83,"open_ms":0.52,"t_loaded_ms":13.96,"t_first_draw_ms":15.68,"t_first_frame_ms":28.25,"t_editable_ms":28.25,"rss_mb":24.38,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.23,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":28.87,"t_first_redraw_ms":14.83,"t_fonts_ms":3.26,"fonts_ms":0.83,"t_document_ms":2.95,"open_ms":0.52,"t_loaded_ms":14.23,"t_first_draw_ms":16.51,"t_first_frame_ms":28.94,"t_editable_ms":28.94,"rss_mb":24.65,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.14,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":28.06,"t_first_redraw_ms":14.32,"t_fonts_ms":3.17,"fonts_ms":0.85,"t_document_ms":2.85,"open_ms":0.53,"t_loaded_ms":13.90,"t_first_draw_ms":15.63,"t_first_frame_ms":28.13,"t_editable_ms":28.13,"rss_mb":24.46,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.15,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":28.40,"t_first_redraw_ms":14.61,"t_fonts_ms":3.18,"fonts_ms":0.85,"t_document_ms":2.86,"open_ms":0.52,"t_loaded_ms":14.15,"t_first_draw_ms":15.88,"t_first_frame_ms":28.47,"t_editable_ms":28.47,"rss_mb":24.60,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.19,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":28.16,"t_first_redraw_ms":14.40,"t_fonts_ms":3.26,"fonts_ms":0.89,"t_document_ms":2.90,"open_ms":0.52,"t_loaded_ms":13.96,"t_first_draw_ms":15.68,"t_first_frame_ms":28.23,"t_editable_ms":28.23,"rss_mb":24.26,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.11,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":28.01,"t_first_redraw_ms":14.34,"t_fonts_ms":3.14,"fonts_ms":0.84,"t_document_ms":2.81,"open_ms":0.50,"t_loaded_ms":13.89,"t_first_draw_ms":15.61,"t_first_frame_ms":28.08,"t_editable_ms":28.08,"rss_mb":24.21,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.21,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":28.26,"t_first_redraw_ms":14.56,"t_fonts_ms":3.23,"fonts_ms":0.84,"t_document_ms":2.91,"open_ms":0.52,"t_loaded_ms":14.11,"t_first_draw_ms":15.88,"t_first_frame_ms":28.33,"t_editable_ms":28.33,"rss_mb":24.12,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.18,"settings_ms":0.03,"session_ms":0.00,"t_window_ms":28.28,"t_first_redraw_ms":14.59,"t_fonts_ms":3.18,"fonts_ms":0.84,"t_document_ms":2.88,"open_ms":0.51,"t_loaded_ms":14.14,"t_first_draw_ms":15.85,"t_first_frame_ms":28.35,"t_editable_ms":28.35,"rss_mb":24.44,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.12,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":28.35,"t_first_redraw_ms":14.43,"t_fonts_ms":3.17,"fonts_ms":0.87,"t_document_ms":2.84,"open_ms":0.53,"t_loaded_ms":13.99,"t_first_draw_ms":15.76,"t_first_frame_ms":28.42,"t_editable_ms":28.42,"rss_mb":24.80,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.25,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":28.66,"t_first_redraw_ms":14.87,"t_fonts_ms":3.26,"fonts_ms":0.84,"t_document_ms":2.95,"open_ms":0.51,"t_loaded_ms":14.41,"t_first_draw_ms":16.20,"t_first_frame_ms":28.74,"t_editable_ms":28.74,"rss_mb":24.64,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.14,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":28.58,"t_first_redraw_ms":14.55,"t_fonts_ms":3.16,"fonts_ms":0.84,"t_document_ms":2.84,"open_ms":0.50,"t_loaded_ms":14.09,"t_first_draw_ms":15.84,"t_first_frame_ms":28.65,"t_editable_ms":28.65,"rss_mb":24.88,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.10,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":28.13,"t_first_redraw_ms":14.43,"t_fonts_ms":3.09,"fonts_ms":0.82,"t_document_ms":2.80,"open_ms":0.52,"t_loaded_ms":13.94,"t_first_draw_ms":15.73,"t_first_frame_ms":28.20,"t_editable_ms":28.20,"rss_mb":24.09,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
