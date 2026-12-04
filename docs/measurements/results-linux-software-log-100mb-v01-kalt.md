# Startzeit: linux / software

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 10 --file testdata/generated/log-100mb.log --label v01-kalt --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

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
| `t_main_ms` | Prozessstart → `main` | 12.1 | 12.2 | 11.5 | 12.2 | 12.1 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 233.9 | 235.4 | 232.2 | 235.4 | 235.4 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 13.3 | 13.4 | 12.7 | 13.4 | 13.2 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 29.5 | 30.4 | 29.3 | 30.4 | 29.5 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 32.6 | 33.6 | 32.3 | 33.6 | 32.5 |
| `t_loaded_ms` | Dokument in der Oberfläche | 234.0 | 235.5 | 232.3 | 235.5 | 235.5 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 235.3 | 236.8 | 233.6 | 236.8 | 236.8 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 248.9 | 251.6 | 247.1 | 251.6 | 250.3 |
| `t_editable_ms` | editierbar | 248.9 | 251.6 | 247.1 | 251.6 | 250.3 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.0 | 1.1 | 0.9 | 1.1 | 0.9 |
| `open_ms` | Dauer Datei laden und dekodieren | 221.6 | 223.5 | 219.8 | 223.5 | 223.1 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 137.5 | 137.9 | 137.3 | 137.9 | 137.6 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 248.9 ms – verfehlt; p95 251.6 ms – verfehlt. Vor jedem Lauf lief `python3 -I docs/spike/evict-cache.py "$1" "$2"` (außerhalb der Messung).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.10,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":32.51,"t_first_redraw_ms":29.47,"t_fonts_ms":13.23,"fonts_ms":0.94,"t_document_ms":235.42,"open_ms":223.09,"t_loaded_ms":235.48,"t_first_draw_ms":236.77,"t_first_frame_ms":250.27,"t_editable_ms":250.27,"rss_mb":137.57,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.05,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":32.47,"t_first_redraw_ms":29.41,"t_fonts_ms":13.22,"fonts_ms":0.97,"t_document_ms":232.55,"open_ms":220.27,"t_loaded_ms":232.59,"t_first_draw_ms":233.89,"t_first_frame_ms":247.58,"t_editable_ms":247.58,"rss_mb":137.53,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.02,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":32.34,"t_first_redraw_ms":29.34,"t_fonts_ms":13.21,"fonts_ms":0.98,"t_document_ms":234.40,"open_ms":222.16,"t_loaded_ms":234.46,"t_first_draw_ms":235.79,"t_first_frame_ms":249.40,"t_editable_ms":249.40,"rss_mb":137.65,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.14,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":32.62,"t_first_redraw_ms":29.53,"t_fonts_ms":13.31,"fonts_ms":0.95,"t_document_ms":234.18,"open_ms":221.81,"t_loaded_ms":234.23,"t_first_draw_ms":235.56,"t_first_frame_ms":249.11,"t_editable_ms":249.11,"rss_mb":137.89,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":11.49,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":33.15,"t_first_redraw_ms":30.07,"t_fonts_ms":12.72,"fonts_ms":1.01,"t_document_ms":235.18,"open_ms":223.47,"t_loaded_ms":235.24,"t_first_draw_ms":236.56,"t_first_frame_ms":250.33,"t_editable_ms":250.33,"rss_mb":137.69,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.07,"settings_ms":0.05,"session_ms":0.01,"t_window_ms":33.56,"t_first_redraw_ms":30.39,"t_fonts_ms":13.33,"fonts_ms":1.07,"t_document_ms":233.28,"open_ms":221.00,"t_loaded_ms":233.34,"t_first_draw_ms":234.64,"t_first_frame_ms":248.72,"t_editable_ms":248.72,"rss_mb":137.42,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.09,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":32.39,"t_first_redraw_ms":29.29,"t_fonts_ms":13.23,"fonts_ms":0.95,"t_document_ms":232.51,"open_ms":220.20,"t_loaded_ms":232.57,"t_first_draw_ms":233.91,"t_first_frame_ms":247.53,"t_editable_ms":247.53,"rss_mb":137.39,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.10,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":33.01,"t_first_redraw_ms":29.61,"t_fonts_ms":13.28,"fonts_ms":0.96,"t_document_ms":233.71,"open_ms":221.37,"t_loaded_ms":233.76,"t_first_draw_ms":235.06,"t_first_frame_ms":248.54,"t_editable_ms":248.54,"rss_mb":137.34,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.25,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":32.72,"t_first_redraw_ms":29.55,"t_fonts_ms":13.42,"fonts_ms":0.95,"t_document_ms":232.23,"open_ms":219.75,"t_loaded_ms":232.29,"t_first_draw_ms":233.59,"t_first_frame_ms":247.10,"t_editable_ms":247.10,"rss_mb":137.43,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":12.11,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":32.57,"t_first_redraw_ms":29.38,"t_fonts_ms":13.30,"fonts_ms":0.98,"t_document_ms":234.57,"open_ms":222.24,"t_loaded_ms":234.62,"t_first_draw_ms":235.92,"t_first_frame_ms":251.60,"t_editable_ms":251.60,"rss_mb":137.52,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
