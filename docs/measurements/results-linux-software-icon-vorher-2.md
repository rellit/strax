# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label icon-vorher-2`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-04 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über X11 (`DISPLAY=:83`) |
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
| Programm | 22783056 Bytes, `target/bench-bin/strax-775685e` (`--binary`) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.8 | 1.9 | 1.7 | 1.9 | 1.7 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.6 | 2.6 | 2.4 | 2.6 | 2.5 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.9 | 2.9 | 2.7 | 3.0 | 2.8 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 14.0 | 14.2 | 13.6 | 14.2 | 13.7 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 14.0 | 14.2 | 13.6 | 14.2 | 13.8 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.4 | 13.6 | 13.0 | 13.6 | 13.2 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 15.4 | 15.6 | 15.0 | 15.6 | 15.2 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 28.2 | 28.5 | 27.8 | 28.6 | 27.9 |
| `t_editable_ms` | editierbar | 28.2 | 28.5 | 27.8 | 28.6 | 27.9 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 1.0 | 0.8 | 1.0 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.6 | 0.6 | 0.5 | 0.6 | 0.6 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.0 | 24.2 | 23.8 | 24.2 | 24.2 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 28.2 ms – erreicht; p95 28.5 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.71,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":13.75,"t_first_redraw_ms":13.71,"t_fonts_ms":2.79,"fonts_ms":0.88,"t_document_ms":2.47,"open_ms":0.55,"t_loaded_ms":13.15,"t_first_draw_ms":15.16,"t_first_frame_ms":27.91,"t_editable_ms":27.91,"rss_mb":24.19,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.79,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.90,"t_first_redraw_ms":13.86,"t_fonts_ms":2.85,"fonts_ms":0.86,"t_document_ms":2.57,"open_ms":0.55,"t_loaded_ms":13.31,"t_first_draw_ms":15.30,"t_first_frame_ms":28.03,"t_editable_ms":28.03,"rss_mb":23.90,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.85,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":14.22,"t_first_redraw_ms":14.18,"t_fonts_ms":3.05,"fonts_ms":1.01,"t_document_ms":2.65,"open_ms":0.59,"t_loaded_ms":13.62,"t_first_draw_ms":15.63,"t_first_frame_ms":28.35,"t_editable_ms":28.35,"rss_mb":24.16,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.82,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.86,"t_first_redraw_ms":13.82,"t_fonts_ms":2.90,"fonts_ms":0.89,"t_document_ms":2.58,"open_ms":0.56,"t_loaded_ms":13.25,"t_first_draw_ms":15.32,"t_first_frame_ms":28.03,"t_editable_ms":28.03,"rss_mb":24.04,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.73,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.66,"t_first_redraw_ms":13.62,"t_fonts_ms":2.79,"fonts_ms":0.86,"t_document_ms":2.49,"open_ms":0.54,"t_loaded_ms":13.06,"t_first_draw_ms":15.11,"t_first_frame_ms":27.86,"t_editable_ms":27.86,"rss_mb":23.80,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.73,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.78,"t_first_redraw_ms":13.74,"t_fonts_ms":2.78,"fonts_ms":0.86,"t_document_ms":2.50,"open_ms":0.56,"t_loaded_ms":13.18,"t_first_draw_ms":15.17,"t_first_frame_ms":27.87,"t_editable_ms":27.87,"rss_mb":24.03,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.77,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.81,"t_first_redraw_ms":13.77,"t_fonts_ms":2.85,"fonts_ms":0.89,"t_document_ms":2.52,"open_ms":0.54,"t_loaded_ms":13.19,"t_first_draw_ms":15.19,"t_first_frame_ms":28.00,"t_editable_ms":28.00,"rss_mb":23.98,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.66,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.61,"t_first_redraw_ms":13.58,"t_fonts_ms":2.71,"fonts_ms":0.86,"t_document_ms":2.39,"open_ms":0.53,"t_loaded_ms":13.01,"t_first_draw_ms":15.02,"t_first_frame_ms":27.80,"t_editable_ms":27.80,"rss_mb":24.04,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.75,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.71,"t_first_redraw_ms":13.67,"t_fonts_ms":2.84,"fonts_ms":0.90,"t_document_ms":2.51,"open_ms":0.56,"t_loaded_ms":13.10,"t_first_draw_ms":15.11,"t_first_frame_ms":28.02,"t_editable_ms":28.02,"rss_mb":23.78,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.77,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":13.81,"t_first_redraw_ms":13.77,"t_fonts_ms":2.84,"fonts_ms":0.88,"t_document_ms":2.55,"open_ms":0.58,"t_loaded_ms":13.20,"t_first_draw_ms":15.23,"t_first_frame_ms":27.94,"t_editable_ms":27.94,"rss_mb":24.20,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.81,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":14.11,"t_first_redraw_ms":14.07,"t_fonts_ms":2.89,"fonts_ms":0.87,"t_document_ms":2.58,"open_ms":0.55,"t_loaded_ms":13.50,"t_first_draw_ms":15.49,"t_first_frame_ms":28.42,"t_editable_ms":28.42,"rss_mb":24.08,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.82,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":14.21,"t_first_redraw_ms":14.17,"t_fonts_ms":2.88,"fonts_ms":0.85,"t_document_ms":2.58,"open_ms":0.53,"t_loaded_ms":13.59,"t_first_draw_ms":15.60,"t_first_frame_ms":28.36,"t_editable_ms":28.36,"rss_mb":23.83,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.76,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":14.05,"t_first_redraw_ms":14.02,"t_fonts_ms":2.90,"fonts_ms":0.96,"t_document_ms":2.59,"open_ms":0.61,"t_loaded_ms":13.45,"t_first_draw_ms":15.47,"t_first_frame_ms":28.43,"t_editable_ms":28.43,"rss_mb":24.14,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.82,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":14.00,"t_first_redraw_ms":13.96,"t_fonts_ms":2.92,"fonts_ms":0.90,"t_document_ms":2.57,"open_ms":0.55,"t_loaded_ms":13.38,"t_first_draw_ms":15.41,"t_first_frame_ms":28.40,"t_editable_ms":28.40,"rss_mb":23.84,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.75,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":13.99,"t_first_redraw_ms":13.95,"t_fonts_ms":2.84,"fonts_ms":0.87,"t_document_ms":2.53,"open_ms":0.56,"t_loaded_ms":13.37,"t_first_draw_ms":15.38,"t_first_frame_ms":28.26,"t_editable_ms":28.26,"rss_mb":24.04,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.83,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":14.03,"t_first_redraw_ms":13.99,"t_fonts_ms":2.89,"fonts_ms":0.88,"t_document_ms":2.60,"open_ms":0.56,"t_loaded_ms":13.43,"t_first_draw_ms":15.45,"t_first_frame_ms":28.16,"t_editable_ms":28.16,"rss_mb":24.17,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.85,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":14.19,"t_first_redraw_ms":14.15,"t_fonts_ms":2.92,"fonts_ms":0.87,"t_document_ms":2.61,"open_ms":0.55,"t_loaded_ms":13.58,"t_first_draw_ms":15.60,"t_first_frame_ms":28.58,"t_editable_ms":28.58,"rss_mb":23.95,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.77,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":14.00,"t_first_redraw_ms":13.96,"t_fonts_ms":2.85,"fonts_ms":0.89,"t_document_ms":2.53,"open_ms":0.56,"t_loaded_ms":13.38,"t_first_draw_ms":15.40,"t_first_frame_ms":28.28,"t_editable_ms":28.28,"rss_mb":24.05,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.80,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":14.06,"t_first_redraw_ms":14.02,"t_fonts_ms":2.88,"fonts_ms":0.87,"t_document_ms":2.57,"open_ms":0.54,"t_loaded_ms":13.46,"t_first_draw_ms":15.46,"t_first_frame_ms":28.30,"t_editable_ms":28.30,"rss_mb":23.91,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.83,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":14.15,"t_first_redraw_ms":14.11,"t_fonts_ms":2.89,"fonts_ms":0.87,"t_document_ms":2.62,"open_ms":0.59,"t_loaded_ms":13.55,"t_first_draw_ms":15.54,"t_first_frame_ms":28.52,"t_editable_ms":28.52,"rss_mb":24.00,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
