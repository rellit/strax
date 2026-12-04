# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 10 --file testdata/generated/log-100mb.log --label v01`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-03 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über X11 (`DISPLAY=:79`) |
| Renderer | tiny-skia (angefordert: software) |
| wgpu-Backend | – |
| Adapter | – (Quelle: –) |
| Schrift | JetBrains Mono |
| Oberflächenschrift | Adwaita Sans |
| t0-Quelle | harness |
| Datei | `testdata/generated/log-100mb.log` (104857644 Bytes, 1023828 Zeilen) |
| Vergleich | keiner |
| Sitzung | keine (eigener leerer Datenordner) |
| Einstellungen | settings.toml aus der Vorlage, unverändert (eigener Ordner unter `target/`) |
| Läufe | 10 |
| Programm | 22658512 Bytes, Commit 5036dc6 |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.8 | 1.9 | 1.7 | 1.9 | 1.8 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 207.8 | 208.9 | 207.2 | 208.9 | 207.8 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.8 | 3.0 | 2.7 | 3.0 | 2.9 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 13.6 | 14.0 | 13.4 | 14.0 | 14.0 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 16.6 | 17.0 | 16.4 | 17.0 | 17.0 |
| `t_loaded_ms` | Dokument in der Oberfläche | 207.9 | 208.9 | 207.3 | 208.9 | 207.8 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 209.2 | 210.2 | 208.6 | 210.2 | 209.2 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 223.0 | 224.1 | 222.1 | 224.1 | 222.9 |
| `t_editable_ms` | editierbar | 223.0 | 224.1 | 222.1 | 224.1 | 222.9 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.9 | 0.9 | 0.8 | 0.9 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 205.9 | 207.0 | 205.2 | 207.0 | 205.8 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 138.0 | 138.2 | 137.9 | 138.2 | 137.9 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 223.0 ms – verfehlt; p95 224.1 ms – verfehlt. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.79,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":17.03,"t_first_redraw_ms":14.00,"t_fonts_ms":2.86,"fonts_ms":0.87,"t_document_ms":207.79,"open_ms":205.78,"t_loaded_ms":207.84,"t_first_draw_ms":209.16,"t_first_frame_ms":222.86,"t_editable_ms":222.86,"rss_mb":137.95,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.73,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":16.55,"t_first_redraw_ms":13.62,"t_fonts_ms":2.80,"fonts_ms":0.85,"t_document_ms":207.73,"open_ms":205.78,"t_loaded_ms":207.79,"t_first_draw_ms":209.04,"t_first_frame_ms":223.06,"t_editable_ms":223.06,"rss_mb":137.96,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.89,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":16.58,"t_first_redraw_ms":13.52,"t_fonts_ms":2.99,"fonts_ms":0.90,"t_document_ms":208.50,"open_ms":206.40,"t_loaded_ms":208.55,"t_first_draw_ms":209.81,"t_first_frame_ms":223.36,"t_editable_ms":223.36,"rss_mb":138.05,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":16.95,"t_first_redraw_ms":13.86,"t_fonts_ms":2.70,"fonts_ms":0.85,"t_document_ms":208.54,"open_ms":206.66,"t_loaded_ms":208.59,"t_first_draw_ms":209.96,"t_first_frame_ms":223.54,"t_editable_ms":223.54,"rss_mb":138.04,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.79,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":16.61,"t_first_redraw_ms":13.58,"t_fonts_ms":2.88,"fonts_ms":0.86,"t_document_ms":207.25,"open_ms":205.23,"t_loaded_ms":207.31,"t_first_draw_ms":208.60,"t_first_frame_ms":222.10,"t_editable_ms":222.10,"rss_mb":137.91,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.84,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":16.44,"t_first_redraw_ms":13.49,"t_fonts_ms":2.91,"fonts_ms":0.86,"t_document_ms":208.34,"open_ms":206.29,"t_loaded_ms":208.40,"t_first_draw_ms":209.71,"t_first_frame_ms":223.53,"t_editable_ms":223.53,"rss_mb":138.10,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.72,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":16.64,"t_first_redraw_ms":13.66,"t_fonts_ms":2.77,"fonts_ms":0.86,"t_document_ms":207.45,"open_ms":205.51,"t_loaded_ms":207.49,"t_first_draw_ms":208.80,"t_first_frame_ms":222.40,"t_editable_ms":222.40,"rss_mb":137.96,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.71,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":16.36,"t_first_redraw_ms":13.38,"t_fonts_ms":2.77,"fonts_ms":0.86,"t_document_ms":208.88,"open_ms":206.96,"t_loaded_ms":208.93,"t_first_draw_ms":210.22,"t_first_frame_ms":224.09,"t_editable_ms":224.09,"rss_mb":137.96,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.67,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":16.96,"t_first_redraw_ms":13.66,"t_fonts_ms":2.74,"fonts_ms":0.86,"t_document_ms":207.82,"open_ms":205.93,"t_loaded_ms":207.87,"t_first_draw_ms":209.15,"t_first_frame_ms":222.75,"t_editable_ms":222.75,"rss_mb":138.05,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":1.88,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":16.97,"t_first_redraw_ms":13.94,"t_fonts_ms":2.98,"fonts_ms":0.89,"t_document_ms":207.33,"open_ms":205.22,"t_loaded_ms":207.39,"t_first_draw_ms":208.67,"t_first_frame_ms":222.45,"t_editable_ms":222.45,"rss_mb":138.16,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
