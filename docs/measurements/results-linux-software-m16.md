# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label m16`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-04 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über X11 (`DISPLAY=:79`) |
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
| Programm | 22782800 Bytes, Commit 26a5e6b |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.7 | 1.8 | 1.6 | 2.4 | 1.7 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.4 | 2.6 | 2.4 | 3.4 | 2.5 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.7 | 3.0 | 2.7 | 3.7 | 2.8 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 13.7 | 14.2 | 13.5 | 20.2 | 13.7 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 13.7 | 14.2 | 13.5 | 20.3 | 13.8 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.1 | 13.6 | 12.9 | 19.4 | 13.2 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 15.1 | 15.6 | 14.9 | 22.4 | 15.2 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 28.0 | 28.4 | 27.6 | 39.5 | 28.0 |
| `t_editable_ms` | editierbar | 28.0 | 28.4 | 27.6 | 39.5 | 28.0 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 1.0 | 0.8 | 1.1 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.5 | 0.6 | 0.5 | 0.8 | 0.5 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 23.9 | 24.2 | 23.6 | 24.2 | 24.0 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 28.0 ms – erreicht; p95 28.4 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.73,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.77,"t_first_redraw_ms":13.73,"t_fonts_ms":2.80,"fonts_ms":0.87,"t_document_ms":2.48,"open_ms":0.54,"t_loaded_ms":13.16,"t_first_draw_ms":15.16,"t_first_frame_ms":27.97,"t_editable_ms":27.97,"rss_mb":23.98,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.82,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.93,"t_first_redraw_ms":13.89,"t_fonts_ms":2.95,"fonts_ms":0.96,"t_document_ms":2.56,"open_ms":0.54,"t_loaded_ms":13.32,"t_first_draw_ms":15.31,"t_first_frame_ms":28.05,"t_editable_ms":28.05,"rss_mb":24.01,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.36,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":20.26,"t_first_redraw_ms":20.20,"t_fonts_ms":3.73,"fonts_ms":1.14,"t_document_ms":3.40,"open_ms":0.77,"t_loaded_ms":19.38,"t_first_draw_ms":22.39,"t_first_frame_ms":39.50,"t_editable_ms":39.50,"rss_mb":23.93,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.65,"t_first_redraw_ms":13.61,"t_fonts_ms":2.74,"fonts_ms":0.89,"t_document_ms":2.41,"open_ms":0.54,"t_loaded_ms":13.04,"t_first_draw_ms":15.06,"t_first_frame_ms":27.79,"t_editable_ms":27.79,"rss_mb":23.84,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.65,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.52,"t_first_redraw_ms":13.48,"t_fonts_ms":2.68,"fonts_ms":0.86,"t_document_ms":2.39,"open_ms":0.55,"t_loaded_ms":12.92,"t_first_draw_ms":14.93,"t_first_frame_ms":27.67,"t_editable_ms":27.67,"rss_mb":23.97,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.63,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.89,"t_first_redraw_ms":13.85,"t_fonts_ms":2.67,"fonts_ms":0.85,"t_document_ms":2.38,"open_ms":0.55,"t_loaded_ms":13.28,"t_first_draw_ms":15.31,"t_first_frame_ms":28.31,"t_editable_ms":28.31,"rss_mb":24.21,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.65,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.83,"t_first_redraw_ms":13.79,"t_fonts_ms":2.69,"fonts_ms":0.86,"t_document_ms":2.40,"open_ms":0.54,"t_loaded_ms":13.22,"t_first_draw_ms":15.25,"t_first_frame_ms":27.97,"t_editable_ms":27.97,"rss_mb":23.99,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.72,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":14.18,"t_first_redraw_ms":14.15,"t_fonts_ms":2.77,"fonts_ms":0.88,"t_document_ms":2.47,"open_ms":0.55,"t_loaded_ms":13.59,"t_first_draw_ms":15.58,"t_first_frame_ms":28.41,"t_editable_ms":28.41,"rss_mb":24.16,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.64,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.97,"t_first_redraw_ms":13.93,"t_fonts_ms":2.67,"fonts_ms":0.86,"t_document_ms":2.38,"open_ms":0.53,"t_loaded_ms":13.37,"t_first_draw_ms":15.35,"t_first_frame_ms":28.05,"t_editable_ms":28.05,"rss_mb":23.80,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.77,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.94,"t_first_redraw_ms":13.91,"t_fonts_ms":2.85,"fonts_ms":0.89,"t_document_ms":2.52,"open_ms":0.54,"t_loaded_ms":13.35,"t_first_draw_ms":15.35,"t_first_frame_ms":28.09,"t_editable_ms":28.09,"rss_mb":23.86,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.61,"t_first_redraw_ms":13.57,"t_fonts_ms":2.70,"fonts_ms":0.86,"t_document_ms":2.43,"open_ms":0.55,"t_loaded_ms":13.01,"t_first_draw_ms":15.03,"t_first_frame_ms":27.94,"t_editable_ms":27.94,"rss_mb":23.90,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.63,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.62,"t_first_redraw_ms":13.58,"t_fonts_ms":2.69,"fonts_ms":0.86,"t_document_ms":2.38,"open_ms":0.54,"t_loaded_ms":13.02,"t_first_draw_ms":15.03,"t_first_frame_ms":27.81,"t_editable_ms":27.81,"rss_mb":23.92,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.68,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.58,"t_first_redraw_ms":13.54,"t_fonts_ms":2.71,"fonts_ms":0.86,"t_document_ms":2.43,"open_ms":0.54,"t_loaded_ms":12.98,"t_first_draw_ms":14.96,"t_first_frame_ms":27.63,"t_editable_ms":27.63,"rss_mb":23.98,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.66,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.60,"t_first_redraw_ms":13.56,"t_fonts_ms":2.71,"fonts_ms":0.86,"t_document_ms":2.40,"open_ms":0.54,"t_loaded_ms":12.98,"t_first_draw_ms":15.05,"t_first_frame_ms":27.81,"t_editable_ms":27.81,"rss_mb":23.64,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.65,"t_first_redraw_ms":13.61,"t_fonts_ms":2.76,"fonts_ms":0.88,"t_document_ms":2.42,"open_ms":0.55,"t_loaded_ms":13.05,"t_first_draw_ms":15.07,"t_first_frame_ms":28.05,"t_editable_ms":28.05,"rss_mb":23.90,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.68,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.66,"t_first_redraw_ms":13.62,"t_fonts_ms":2.72,"fonts_ms":0.87,"t_document_ms":2.42,"open_ms":0.54,"t_loaded_ms":13.06,"t_first_draw_ms":15.05,"t_first_frame_ms":27.77,"t_editable_ms":27.77,"rss_mb":23.91,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.63,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.56,"t_first_redraw_ms":13.52,"t_fonts_ms":2.66,"fonts_ms":0.85,"t_document_ms":2.37,"open_ms":0.54,"t_loaded_ms":12.93,"t_first_draw_ms":14.95,"t_first_frame_ms":27.79,"t_editable_ms":27.79,"rss_mb":23.82,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.99,"t_first_redraw_ms":13.95,"t_fonts_ms":2.71,"fonts_ms":0.86,"t_document_ms":2.41,"open_ms":0.54,"t_loaded_ms":13.37,"t_first_draw_ms":15.43,"t_first_frame_ms":28.26,"t_editable_ms":28.26,"rss_mb":23.78,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.80,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.83,"t_first_redraw_ms":13.79,"t_fonts_ms":2.85,"fonts_ms":0.86,"t_document_ms":2.55,"open_ms":0.55,"t_loaded_ms":13.23,"t_first_draw_ms":15.26,"t_first_frame_ms":28.01,"t_editable_ms":28.01,"rss_mb":24.23,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.68,"t_first_redraw_ms":13.64,"t_fonts_ms":2.84,"fonts_ms":0.98,"t_document_ms":2.40,"open_ms":0.53,"t_loaded_ms":13.08,"t_first_draw_ms":15.10,"t_first_frame_ms":27.98,"t_editable_ms":27.98,"rss_mb":23.91,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
