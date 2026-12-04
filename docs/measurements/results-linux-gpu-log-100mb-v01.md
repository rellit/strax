# Startzeit: linux / gpu

Erzeugt mit `cargo xtask bench-startup --renderer gpu --runs 10 --file testdata/generated/log-100mb.log --label v01` mit `WGPU_BACKEND=gl`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-04 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über X11 (`DISPLAY=:79`) |
| Renderer | wgpu (angefordert: gpu) |
| wgpu-Backend | gl (erlaubt: `WGPU_BACKEND=gl`) |
| Adapter | llvmpipe (LLVM 23.1.5, 256 bits) (Quelle: probe) |
| Schrift | JetBrains Mono |
| Oberflächenschrift | Adwaita Sans |
| t0-Quelle | harness |
| Datei | `testdata/generated/log-100mb.log` (104857644 Bytes, 1023828 Zeilen) |
| Vergleich | keiner |
| Sitzung | keine (eigener leerer Datenordner) |
| Einstellungen | settings.toml aus der Vorlage, unverändert (eigener Ordner unter `target/`) |
| Läufe | 10 |
| Programm | 22658512 Bytes, Commit 5036dc6 (mit lokalen Änderungen) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 1.8 | 1.8 | 1.7 | 1.8 | 1.8 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 202.4 | 237.5 | 200.0 | 237.5 | 237.5 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 2.8 | 4.1 | 2.7 | 4.1 | 2.8 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 55.7 | 58.9 | 54.6 | 58.9 | 58.9 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 82.0 | 85.9 | 80.0 | 85.9 | 85.9 |
| `t_loaded_ms` | Dokument in der Oberfläche | 202.4 | 237.5 | 200.1 | 237.5 | 237.5 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 203.4 | 238.8 | 201.1 | 238.8 | 238.8 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 231.0 | 267.6 | 227.9 | 267.6 | 267.6 |
| `t_editable_ms` | editierbar | 231.0 | 267.6 | 227.9 | 267.6 | 267.6 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 0.8 | 2.1 | 0.8 | 2.1 | 0.8 |
| `open_ms` | Dauer Datei laden und dekodieren | 200.4 | 235.5 | 198.1 | 235.5 | 235.5 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 271.7 | 272.1 | 271.4 | 272.1 | 271.9 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 231.0 ms – verfehlt; p95 267.6 ms – verfehlt. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"wgpu","renderer_requested":"gpu","backend":"gl","adapter":"llvmpipe (LLVM 23.1.5, 256 bits)","adapter_source":"probe","t0":"harness","t_main_ms":1.78,"settings_ms":0.06,"session_ms":0.01,"t_window_ms":85.93,"t_first_redraw_ms":58.93,"t_fonts_ms":2.79,"fonts_ms":0.80,"t_document_ms":237.46,"open_ms":235.46,"t_loaded_ms":237.53,"t_first_draw_ms":238.81,"t_first_frame_ms":267.57,"t_editable_ms":267.57,"rss_mb":271.93,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"gl","adapter":"llvmpipe (LLVM 23.1.5, 256 bits)","adapter_source":"probe","t0":"harness","t_main_ms":1.81,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":83.21,"t_first_redraw_ms":56.27,"t_fonts_ms":4.07,"fonts_ms":2.08,"t_document_ms":202.35,"open_ms":200.34,"t_loaded_ms":202.41,"t_first_draw_ms":203.41,"t_first_frame_ms":231.07,"t_editable_ms":231.07,"rss_mb":271.73,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"gl","adapter":"llvmpipe (LLVM 23.1.5, 256 bits)","adapter_source":"probe","t0":"harness","t_main_ms":1.80,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":83.78,"t_first_redraw_ms":58.11,"t_fonts_ms":2.81,"fonts_ms":0.81,"t_document_ms":200.98,"open_ms":198.97,"t_loaded_ms":201.04,"t_first_draw_ms":202.04,"t_first_frame_ms":229.49,"t_editable_ms":229.49,"rss_mb":271.40,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"gl","adapter":"llvmpipe (LLVM 23.1.5, 256 bits)","adapter_source":"probe","t0":"harness","t_main_ms":1.76,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":81.31,"t_first_redraw_ms":55.93,"t_fonts_ms":2.83,"fonts_ms":0.87,"t_document_ms":202.40,"open_ms":200.42,"t_loaded_ms":202.46,"t_first_draw_ms":203.48,"t_first_frame_ms":230.97,"t_editable_ms":230.97,"rss_mb":271.67,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"gl","adapter":"llvmpipe (LLVM 23.1.5, 256 bits)","adapter_source":"probe","t0":"harness","t_main_ms":1.80,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":81.41,"t_first_redraw_ms":54.85,"t_fonts_ms":2.86,"fonts_ms":0.85,"t_document_ms":204.11,"open_ms":202.09,"t_loaded_ms":204.17,"t_first_draw_ms":205.17,"t_first_frame_ms":232.83,"t_editable_ms":232.83,"rss_mb":271.66,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"gl","adapter":"llvmpipe (LLVM 23.1.5, 256 bits)","adapter_source":"probe","t0":"harness","t_main_ms":1.83,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":83.10,"t_first_redraw_ms":57.11,"t_fonts_ms":2.83,"fonts_ms":0.82,"t_document_ms":202.90,"open_ms":200.87,"t_loaded_ms":202.96,"t_first_draw_ms":204.00,"t_first_frame_ms":231.33,"t_editable_ms":231.33,"rss_mb":271.54,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"gl","adapter":"llvmpipe (LLVM 23.1.5, 256 bits)","adapter_source":"probe","t0":"harness","t_main_ms":1.71,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":79.95,"t_first_redraw_ms":54.61,"t_fonts_ms":2.72,"fonts_ms":0.82,"t_document_ms":200.01,"open_ms":198.09,"t_loaded_ms":200.07,"t_first_draw_ms":201.06,"t_first_frame_ms":227.94,"t_editable_ms":227.94,"rss_mb":272.07,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"gl","adapter":"llvmpipe (LLVM 23.1.5, 256 bits)","adapter_source":"probe","t0":"harness","t_main_ms":1.80,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":80.32,"t_first_redraw_ms":55.46,"t_fonts_ms":2.84,"fonts_ms":0.84,"t_document_ms":201.40,"open_ms":199.40,"t_loaded_ms":201.46,"t_first_draw_ms":202.49,"t_first_frame_ms":229.04,"t_editable_ms":229.04,"rss_mb":271.98,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"gl","adapter":"llvmpipe (LLVM 23.1.5, 256 bits)","adapter_source":"probe","t0":"harness","t_main_ms":1.78,"settings_ms":0.06,"session_ms":0.00,"t_window_ms":82.52,"t_first_redraw_ms":55.24,"t_fonts_ms":2.77,"fonts_ms":0.80,"t_document_ms":210.51,"open_ms":208.52,"t_loaded_ms":210.58,"t_first_draw_ms":211.71,"t_first_frame_ms":241.02,"t_editable_ms":241.02,"rss_mb":271.41,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
{"renderer":"wgpu","renderer_requested":"gpu","backend":"gl","adapter":"llvmpipe (LLVM 23.1.5, 256 bits)","adapter_source":"probe","t0":"harness","t_main_ms":1.73,"settings_ms":0.05,"session_ms":0.00,"t_window_ms":80.18,"t_first_redraw_ms":54.86,"t_fonts_ms":2.71,"fonts_ms":0.77,"t_document_ms":200.79,"open_ms":198.84,"t_loaded_ms":200.86,"t_first_draw_ms":201.90,"t_first_frame_ms":229.51,"t_editable_ms":229.51,"rss_mb":271.75,"file_bytes":104857644.00,"lines":1023828.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.0.1"}
```

</details>
