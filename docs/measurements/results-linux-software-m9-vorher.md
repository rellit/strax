# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 10 --label m9-vorher`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

Gemessen wurde der Release-Build von Commit a600b22 (Stand vor M9): Er wurde an die Stelle von `target/release/strax` kopiert und mit `--no-build` gestartet. Dieser Stand liest weder Einstellungen noch Sitzung; die Zeilen „Sitzung“ und „Einstellungen“ beschreiben nur den Messaufbau. Vergleich mit M9: `results-linux-m9.md`.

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
| Einstellungen | settings.toml aus der Vorlage, unverändert (eigener Ordner unter `target/`) |
| Läufe | 10 |
| Programm | 13410776 Bytes, Commit a600b22 (Stand vor M9) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.5 | 1.6 | 1.4 | 1.6 | 1.5 |
| `settings_ms` | Dauer settings.toml lesen | – | – | – | – | – |
| `session_ms` | Dauer Sitzung lesen | – | – | – | – | – |
| `t_document_ms` | Datei geladen (eigener Thread) | 2.0 | 2.1 | 1.9 | 2.1 | 2.0 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.4 | 2.5 | 2.4 | 2.5 | 2.5 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 12.9 | 13.1 | 12.6 | 13.1 | 13.1 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 15.7 | 16.1 | 15.4 | 16.1 | 16.1 |
| `t_loaded_ms` | Dokument in der Oberfläche | 15.7 | 16.1 | 15.4 | 16.1 | 16.1 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 17.6 | 18.1 | 17.2 | 18.1 | 18.1 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 61.4 | 61.7 | 60.8 | 61.7 | 61.7 |
| `t_editable_ms` | editierbar | 61.4 | 61.7 | 60.8 | 61.7 | 61.7 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.8 | 0.9 | 0.8 | 0.9 | 0.8 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.4 | 0.4 | 0.4 | 0.4 | 0.4 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 22.5 | 22.8 | 21.8 | 22.8 | 22.8 |
| `tabs` | Tabs im Fenster | – | – | – | – | – |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 61.4 ms – erreicht; p95 61.7 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.52,"t_window_ms":16.08,"t_first_redraw_ms":13.09,"t_fonts_ms":2.45,"fonts_ms":0.85,"t_document_ms":2.00,"open_ms":0.38,"t_loaded_ms":16.08,"t_first_draw_ms":18.09,"t_first_frame_ms":61.68,"t_editable_ms":61.68,"rss_mb":22.75,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.42,"t_window_ms":15.79,"t_first_redraw_ms":12.85,"t_fonts_ms":2.38,"fonts_ms":0.85,"t_document_ms":1.94,"open_ms":0.39,"t_loaded_ms":15.79,"t_first_draw_ms":17.82,"t_first_frame_ms":61.58,"t_editable_ms":61.58,"rss_mb":22.07,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.41,"t_window_ms":15.43,"t_first_redraw_ms":12.56,"t_fonts_ms":2.35,"fonts_ms":0.84,"t_document_ms":1.92,"open_ms":0.39,"t_loaded_ms":15.43,"t_first_draw_ms":17.20,"t_first_frame_ms":60.80,"t_editable_ms":60.80,"rss_mb":22.41,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.48,"t_window_ms":15.91,"t_first_redraw_ms":13.08,"t_fonts_ms":2.43,"fonts_ms":0.86,"t_document_ms":1.98,"open_ms":0.40,"t_loaded_ms":15.91,"t_first_draw_ms":17.94,"t_first_frame_ms":61.62,"t_editable_ms":61.62,"rss_mb":22.57,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.59,"t_window_ms":15.97,"t_first_redraw_ms":13.13,"t_fonts_ms":2.53,"fonts_ms":0.87,"t_document_ms":2.09,"open_ms":0.38,"t_loaded_ms":15.97,"t_first_draw_ms":18.05,"t_first_frame_ms":61.56,"t_editable_ms":61.56,"rss_mb":22.53,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.43,"t_window_ms":15.76,"t_first_redraw_ms":12.92,"t_fonts_ms":2.36,"fonts_ms":0.85,"t_document_ms":1.93,"open_ms":0.40,"t_loaded_ms":15.76,"t_first_draw_ms":17.75,"t_first_frame_ms":61.54,"t_editable_ms":61.54,"rss_mb":22.66,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.57,"t_window_ms":15.73,"t_first_redraw_ms":12.86,"t_fonts_ms":2.54,"fonts_ms":0.86,"t_document_ms":2.09,"open_ms":0.39,"t_loaded_ms":15.73,"t_first_draw_ms":17.54,"t_first_frame_ms":61.12,"t_editable_ms":61.12,"rss_mb":22.36,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.48,"t_window_ms":15.47,"t_first_redraw_ms":12.71,"t_fonts_ms":2.40,"fonts_ms":0.83,"t_document_ms":1.96,"open_ms":0.38,"t_loaded_ms":15.47,"t_first_draw_ms":17.26,"t_first_frame_ms":61.23,"t_editable_ms":61.23,"rss_mb":22.49,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.40,"t_window_ms":15.42,"t_first_redraw_ms":12.56,"t_fonts_ms":2.35,"fonts_ms":0.85,"t_document_ms":1.91,"open_ms":0.39,"t_loaded_ms":15.42,"t_first_draw_ms":17.22,"t_first_frame_ms":61.19,"t_editable_ms":61.19,"rss_mb":22.76,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.49,"t_window_ms":15.55,"t_first_redraw_ms":12.71,"t_fonts_ms":2.45,"fonts_ms":0.85,"t_document_ms":2.00,"open_ms":0.39,"t_loaded_ms":15.55,"t_first_draw_ms":17.31,"t_first_frame_ms":60.93,"t_editable_ms":60.93,"rss_mb":21.84,"file_bytes":102402.00,"lines":1475.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
