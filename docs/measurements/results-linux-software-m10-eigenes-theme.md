# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m10-eigenes-theme --before 'mkdir -p target/bench-startup/config/themes && cp target/bench-themes/eigen.toml target/bench-startup/config/themes/ && printf 'theme = "eigen"\n' > target/bench-startup/config/settings.toml'`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| Einstellungen | settings.toml mit nur `theme = "eigen"`, dazu `themes/eigen.toml` (eigener Ordner unter `target/`, vor jedem Lauf geschrieben) |
| Läufe | 20 |
| Programm | 14671960 Bytes, Commit 4d47460 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 2.3 | 2.4 | 2.2 | 2.5 | 2.3 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 3.1 | 3.2 | 2.9 | 3.2 | 3.0 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 3.4 | 3.6 | 3.3 | 3.6 | 3.4 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 14.8 | 15.3 | 14.7 | 15.5 | 14.8 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 29.0 | 29.8 | 28.6 | 34.8 | 29.0 |
| `t_loaded_ms` | Dokument in der Oberfläche | 14.3 | 14.8 | 14.2 | 15.0 | 14.3 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 16.1 | 16.6 | 16.0 | 16.9 | 16.1 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 29.1 | 29.9 | 28.6 | 34.9 | 29.1 |
| `t_editable_ms` | editierbar | 29.1 | 29.9 | 28.6 | 34.9 | 29.1 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.9 | 1.0 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.5 | 0.5 | 0.5 | 0.6 | 0.5 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 21.9 | 22.1 | 21.7 | 22.1 | 21.9 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 29.1 ms – erreicht; p95 29.9 ms – erreicht. Vor jedem Lauf lief `mkdir -p target/bench-startup/config/themes && cp target/bench-themes/eigen.toml target/bench-startup/config/themes/ && printf 'theme = "eigen"\n' > target/bench-startup/config/settings.toml` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.28,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":29.01,"t_first_redraw_ms":14.83,"t_fonts_ms":3.38,"fonts_ms":0.90,"t_document_ms":3.02,"open_ms":0.53,"t_loaded_ms":14.30,"t_first_draw_ms":16.12,"t_first_frame_ms":29.08,"t_editable_ms":29.08,"rss_mb":21.88,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.31,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":28.85,"t_first_redraw_ms":14.82,"t_fonts_ms":3.38,"fonts_ms":0.88,"t_document_ms":3.05,"open_ms":0.53,"t_loaded_ms":14.31,"t_first_draw_ms":16.11,"t_first_frame_ms":28.92,"t_editable_ms":28.92,"rss_mb":21.92,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.34,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":29.27,"t_first_redraw_ms":15.05,"t_fonts_ms":3.47,"fonts_ms":0.91,"t_document_ms":3.10,"open_ms":0.53,"t_loaded_ms":14.53,"t_first_draw_ms":16.36,"t_first_frame_ms":29.34,"t_editable_ms":29.34,"rss_mb":21.73,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.31,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":29.03,"t_first_redraw_ms":14.82,"t_fonts_ms":3.36,"fonts_ms":0.87,"t_document_ms":3.05,"open_ms":0.54,"t_loaded_ms":14.31,"t_first_draw_ms":16.19,"t_first_frame_ms":29.13,"t_editable_ms":29.13,"rss_mb":21.91,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.20,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":28.60,"t_first_redraw_ms":14.72,"t_fonts_ms":3.30,"fonts_ms":0.90,"t_document_ms":2.93,"open_ms":0.52,"t_loaded_ms":14.23,"t_first_draw_ms":16.00,"t_first_frame_ms":28.67,"t_editable_ms":28.67,"rss_mb":21.91,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.25,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":28.57,"t_first_redraw_ms":14.69,"t_fonts_ms":3.37,"fonts_ms":0.92,"t_document_ms":2.99,"open_ms":0.52,"t_loaded_ms":14.19,"t_first_draw_ms":15.99,"t_first_frame_ms":28.63,"t_editable_ms":28.63,"rss_mb":21.89,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.29,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":28.91,"t_first_redraw_ms":14.78,"t_fonts_ms":3.41,"fonts_ms":0.91,"t_document_ms":3.07,"open_ms":0.55,"t_loaded_ms":14.27,"t_first_draw_ms":16.06,"t_first_frame_ms":28.98,"t_editable_ms":28.98,"rss_mb":21.84,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.34,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":29.12,"t_first_redraw_ms":14.85,"t_fonts_ms":3.60,"fonts_ms":1.04,"t_document_ms":3.11,"open_ms":0.54,"t_loaded_ms":14.34,"t_first_draw_ms":16.15,"t_first_frame_ms":29.19,"t_editable_ms":29.19,"rss_mb":21.84,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.24,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":28.75,"t_first_redraw_ms":14.70,"t_fonts_ms":3.31,"fonts_ms":0.87,"t_document_ms":2.94,"open_ms":0.50,"t_loaded_ms":14.20,"t_first_draw_ms":16.00,"t_first_frame_ms":28.81,"t_editable_ms":28.81,"rss_mb":21.88,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.35,"settings_ms":0.07,"session_ms":0.01,"t_window_ms":29.02,"t_first_redraw_ms":14.80,"t_fonts_ms":3.45,"fonts_ms":0.88,"t_document_ms":3.12,"open_ms":0.54,"t_loaded_ms":14.31,"t_first_draw_ms":16.10,"t_first_frame_ms":29.10,"t_editable_ms":29.10,"rss_mb":21.84,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.27,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":29.00,"t_first_redraw_ms":14.78,"t_fonts_ms":3.36,"fonts_ms":0.90,"t_document_ms":3.01,"open_ms":0.53,"t_loaded_ms":14.28,"t_first_draw_ms":16.06,"t_first_frame_ms":29.07,"t_editable_ms":29.07,"rss_mb":22.03,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.28,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":28.82,"t_first_redraw_ms":14.70,"t_fonts_ms":3.37,"fonts_ms":0.89,"t_document_ms":3.02,"open_ms":0.53,"t_loaded_ms":14.19,"t_first_draw_ms":15.98,"t_first_frame_ms":28.89,"t_editable_ms":28.89,"rss_mb":22.05,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.34,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":29.08,"t_first_redraw_ms":14.88,"t_fonts_ms":3.44,"fonts_ms":0.90,"t_document_ms":3.10,"open_ms":0.54,"t_loaded_ms":14.37,"t_first_draw_ms":16.18,"t_first_frame_ms":29.15,"t_editable_ms":29.15,"rss_mb":22.14,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.26,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":29.05,"t_first_redraw_ms":14.84,"t_fonts_ms":3.34,"fonts_ms":0.88,"t_document_ms":3.01,"open_ms":0.53,"t_loaded_ms":14.35,"t_first_draw_ms":16.14,"t_first_frame_ms":29.12,"t_editable_ms":29.12,"rss_mb":22.01,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.23,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":28.82,"t_first_redraw_ms":14.70,"t_fonts_ms":3.34,"fonts_ms":0.90,"t_document_ms":2.98,"open_ms":0.53,"t_loaded_ms":14.21,"t_first_draw_ms":15.98,"t_first_frame_ms":28.90,"t_editable_ms":28.90,"rss_mb":21.89,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.33,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":28.79,"t_first_redraw_ms":14.91,"t_fonts_ms":3.42,"fonts_ms":0.89,"t_document_ms":3.08,"open_ms":0.53,"t_loaded_ms":14.41,"t_first_draw_ms":16.20,"t_first_frame_ms":28.86,"t_editable_ms":28.86,"rss_mb":21.79,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.43,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":34.82,"t_first_redraw_ms":15.28,"t_fonts_ms":3.51,"fonts_ms":0.88,"t_document_ms":3.19,"open_ms":0.53,"t_loaded_ms":14.78,"t_first_draw_ms":16.56,"t_first_frame_ms":34.90,"t_editable_ms":34.90,"rss_mb":21.76,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.46,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":29.50,"t_first_redraw_ms":15.26,"t_fonts_ms":3.58,"fonts_ms":0.91,"t_document_ms":3.20,"open_ms":0.52,"t_loaded_ms":14.75,"t_first_draw_ms":16.59,"t_first_frame_ms":29.58,"t_editable_ms":29.58,"rss_mb":21.76,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.38,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":29.81,"t_first_redraw_ms":15.48,"t_fonts_ms":3.48,"fonts_ms":0.89,"t_document_ms":3.13,"open_ms":0.53,"t_loaded_ms":14.96,"t_first_draw_ms":16.85,"t_first_frame_ms":29.88,"t_editable_ms":29.88,"rss_mb":22.09,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.35,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":29.29,"t_first_redraw_ms":15.04,"t_fonts_ms":3.45,"fonts_ms":0.89,"t_document_ms":3.11,"open_ms":0.54,"t_loaded_ms":14.52,"t_first_draw_ms":16.35,"t_first_frame_ms":29.36,"t_editable_ms":29.36,"rss_mb":22.05,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
