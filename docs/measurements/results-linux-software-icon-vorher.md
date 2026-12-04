# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label icon-vorher`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| `t_main_ms` | Prozessstart → `main` | 1.8 | 1.9 | 1.7 | 2.0 | 1.8 |
| `settings_ms` | Dauer settings.toml lesen | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.5 | 2.6 | 2.4 | 2.8 | 2.5 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.7 | 3.0 | 2.7 | 3.0 | 2.7 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 13.7 | 14.1 | 13.5 | 22.9 | 22.9 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 13.7 | 14.1 | 13.6 | 22.9 | 22.9 |
| `t_loaded_ms` | Dokument in der Oberfläche | 13.2 | 13.6 | 13.0 | 22.3 | 22.3 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 15.1 | 15.5 | 14.9 | 24.3 | 24.3 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 28.0 | 28.4 | 27.6 | 37.0 | 37.0 |
| `t_editable_ms` | editierbar | 28.0 | 28.4 | 27.6 | 37.0 | 37.0 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.8 | 0.9 | 0.7 | 0.9 | 0.7 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.5 | 0.6 | 0.5 | 0.6 | 0.5 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 27.1 | 27.7 | 26.4 | 27.9 | 27.1 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 28.0 ms – erreicht; p95 28.4 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.78,"settings_ms":0.04,"session_ms":0.01,"t_window_ms":22.90,"t_first_redraw_ms":22.85,"t_fonts_ms":2.69,"fonts_ms":0.71,"t_document_ms":2.48,"open_ms":0.50,"t_loaded_ms":22.33,"t_first_draw_ms":24.27,"t_first_frame_ms":36.98,"t_editable_ms":36.98,"rss_mb":27.13,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.78,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":13.73,"t_first_redraw_ms":13.69,"t_fonts_ms":2.79,"fonts_ms":0.85,"t_document_ms":2.52,"open_ms":0.56,"t_loaded_ms":13.18,"t_first_draw_ms":15.13,"t_first_frame_ms":28.14,"t_editable_ms":28.14,"rss_mb":27.31,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.77,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":13.66,"t_first_redraw_ms":13.62,"t_fonts_ms":2.76,"fonts_ms":0.83,"t_document_ms":2.50,"open_ms":0.54,"t_loaded_ms":13.11,"t_first_draw_ms":15.03,"t_first_frame_ms":27.73,"t_editable_ms":27.73,"rss_mb":27.42,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":13.74,"t_first_redraw_ms":13.70,"t_fonts_ms":2.69,"fonts_ms":0.84,"t_document_ms":2.40,"open_ms":0.53,"t_loaded_ms":13.17,"t_first_draw_ms":15.12,"t_first_frame_ms":28.01,"t_editable_ms":28.01,"rss_mb":27.02,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.95,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":13.81,"t_first_redraw_ms":13.77,"t_fonts_ms":2.95,"fonts_ms":0.84,"t_document_ms":2.65,"open_ms":0.52,"t_loaded_ms":13.26,"t_first_draw_ms":15.19,"t_first_frame_ms":28.07,"t_editable_ms":28.07,"rss_mb":27.94,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.02,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":14.12,"t_first_redraw_ms":14.08,"t_fonts_ms":3.03,"fonts_ms":0.84,"t_document_ms":2.76,"open_ms":0.54,"t_loaded_ms":13.57,"t_first_draw_ms":15.50,"t_first_frame_ms":28.37,"t_editable_ms":28.37,"rss_mb":27.40,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.78,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":13.96,"t_first_redraw_ms":13.92,"t_fonts_ms":2.77,"fonts_ms":0.84,"t_document_ms":2.48,"open_ms":0.52,"t_loaded_ms":13.40,"t_first_draw_ms":15.41,"t_first_frame_ms":28.22,"t_editable_ms":28.22,"rss_mb":26.95,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.76,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":14.03,"t_first_redraw_ms":13.99,"t_fonts_ms":2.79,"fonts_ms":0.87,"t_document_ms":2.48,"open_ms":0.52,"t_loaded_ms":13.46,"t_first_draw_ms":15.40,"t_first_frame_ms":28.06,"t_editable_ms":28.06,"rss_mb":27.45,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.74,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":13.55,"t_first_redraw_ms":13.51,"t_fonts_ms":2.74,"fonts_ms":0.85,"t_document_ms":2.45,"open_ms":0.54,"t_loaded_ms":13.00,"t_first_draw_ms":14.93,"t_first_frame_ms":27.70,"t_editable_ms":27.70,"rss_mb":27.56,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.79,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":13.72,"t_first_redraw_ms":13.68,"t_fonts_ms":2.78,"fonts_ms":0.84,"t_document_ms":2.50,"open_ms":0.52,"t_loaded_ms":13.16,"t_first_draw_ms":15.14,"t_first_frame_ms":28.05,"t_editable_ms":28.05,"rss_mb":26.53,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.70,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":13.64,"t_first_redraw_ms":13.60,"t_fonts_ms":2.71,"fonts_ms":0.84,"t_document_ms":2.43,"open_ms":0.53,"t_loaded_ms":13.07,"t_first_draw_ms":15.08,"t_first_frame_ms":27.83,"t_editable_ms":27.83,"rss_mb":26.73,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.74,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":13.59,"t_first_redraw_ms":13.55,"t_fonts_ms":2.75,"fonts_ms":0.83,"t_document_ms":2.45,"open_ms":0.52,"t_loaded_ms":13.03,"t_first_draw_ms":15.04,"t_first_frame_ms":27.73,"t_editable_ms":27.73,"rss_mb":27.68,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.71,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":13.86,"t_first_redraw_ms":13.82,"t_fonts_ms":2.70,"fonts_ms":0.84,"t_document_ms":2.41,"open_ms":0.53,"t_loaded_ms":13.29,"t_first_draw_ms":15.24,"t_first_frame_ms":28.12,"t_editable_ms":28.12,"rss_mb":26.91,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.68,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":13.59,"t_first_redraw_ms":13.55,"t_fonts_ms":2.70,"fonts_ms":0.84,"t_document_ms":2.40,"open_ms":0.53,"t_loaded_ms":13.04,"t_first_draw_ms":14.96,"t_first_frame_ms":27.68,"t_editable_ms":27.68,"rss_mb":26.82,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.77,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":13.74,"t_first_redraw_ms":13.70,"t_fonts_ms":2.77,"fonts_ms":0.84,"t_document_ms":2.46,"open_ms":0.51,"t_loaded_ms":13.16,"t_first_draw_ms":15.15,"t_first_frame_ms":27.98,"t_editable_ms":27.98,"rss_mb":27.11,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.73,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":13.77,"t_first_redraw_ms":13.73,"t_fonts_ms":2.73,"fonts_ms":0.83,"t_document_ms":2.43,"open_ms":0.53,"t_loaded_ms":13.21,"t_first_draw_ms":15.14,"t_first_frame_ms":28.03,"t_editable_ms":28.03,"rss_mb":26.43,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.75,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":13.69,"t_first_redraw_ms":13.66,"t_fonts_ms":2.78,"fonts_ms":0.87,"t_document_ms":2.48,"open_ms":0.55,"t_loaded_ms":13.13,"t_first_draw_ms":15.05,"t_first_frame_ms":27.71,"t_editable_ms":27.71,"rss_mb":26.95,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.72,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":13.59,"t_first_redraw_ms":13.55,"t_fonts_ms":2.73,"fonts_ms":0.84,"t_document_ms":2.43,"open_ms":0.52,"t_loaded_ms":13.03,"t_first_draw_ms":14.99,"t_first_frame_ms":27.63,"t_editable_ms":27.63,"rss_mb":26.66,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.71,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":13.81,"t_first_redraw_ms":13.77,"t_fonts_ms":2.72,"fonts_ms":0.86,"t_document_ms":2.42,"open_ms":0.53,"t_loaded_ms":13.26,"t_first_draw_ms":15.19,"t_first_frame_ms":28.18,"t_editable_ms":28.18,"rss_mb":27.10,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.75,"settings_ms":0.04,"session_ms":0.00,"t_window_ms":13.82,"t_first_redraw_ms":13.78,"t_fonts_ms":2.73,"fonts_ms":0.82,"t_document_ms":2.45,"open_ms":0.53,"t_loaded_ms":13.25,"t_first_draw_ms":15.20,"t_first_frame_ms":28.06,"t_editable_ms":28.06,"rss_mb":27.39,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
