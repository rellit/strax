# Startzeit: linux / software

> **Stand 0.2 (Git und Dateien auf einem Server, M21 und M22)**: Release-Build von Commit a9cf3b7, mit `--binary` gemessen. Vergleich: `results-linux-software-v02-vorher*.md` (Commit 51853ea, vor M21). Reihenfolge der Runden: `v02-vorher`, `v02`, `v02-2`, `v02-vorher-2` mit je 20 Läufen, danach `v02-3`, `v02-vorher-3`, `v02-4` mit je 40. Gemessen auf Xvfb `:77` (1920 × 1080 × 24); die Zeile „Anzeige“ nannte zuerst Wayland, weil `cargo xtask` ein leeres `WAYLAND_DISPLAY` für gesetzt hielt, und ist von Hand berichtigt. Zuletzt gegen den Stand nach 0.1.0 mit Update-Suche (Commit abf2c90, `v02-abf2c90`, danach `v02-5`): 47,3 gegen 47,4 ms. Die 28,1 ms des Warmstarts in `results-linux-software-v01.md` (3. Dezember 2026, Xvfb `:79`) misst derselbe Rechner heute also auch für den alten Stand nicht mehr; der Unterschied kommt von der Umgebung, nicht vom Code.

Erzeugt mit `cargo xtask bench-startup --renderer software --runs 20 --label v02`. Messmethode: `docs/spike/MESSMETHODE.md`. Alle Zeiten in Millisekunden ab Prozessstart (t0).

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-09 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über X11 (`DISPLAY=:77`, Xvfb 1920 × 1080 × 24) |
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
| Programm | 23429232 Bytes, Release-Build von Commit a9cf3b7 (`--binary`) |

| Messgröße | Bedeutung | Median | p95 | Min | Max | 1. Lauf |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `t_main_ms` | Prozessstart → `main` | 2.7 | 2.7 | 2.4 | 2.8 | 2.4 |
| `settings_ms` | Dauer settings.toml lesen | 0.1 | 0.1 | 0.1 | 0.1 | 0.1 |
| `session_ms` | Dauer Sitzung lesen | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| `t_document_ms` | Datei geladen (eigener Thread) | 3.9 | 4.0 | 3.5 | 4.0 | 3.5 |
| `t_fonts_ms` | Start-Schriften geladen (eigener Thread) | 4.3 | 4.4 | 3.9 | 4.4 | 3.9 |
| `t_first_redraw_ms` | erstes Neuzeichnen des Fensters | 23.5 | 24.3 | 20.6 | 24.5 | 20.9 |
| `t_window_ms` | Fenster offen (Ereignis `Opened`) | 23.6 | 24.4 | 20.6 | 24.5 | 21.0 |
| `t_loaded_ms` | Dokument in der Oberfläche | 22.7 | 23.6 | 19.9 | 23.6 | 20.1 |
| `t_first_draw_ms` | erster Frame mit Text gezeichnet | 26.2 | 26.8 | 22.6 | 27.0 | 23.6 |
| `t_first_frame_ms` | erster Frame mit Text präsentiert | 48.3 | 49.5 | 38.5 | 49.9 | 46.3 |
| `t_editable_ms` | editierbar | 48.3 | 49.5 | 38.5 | 49.9 | 46.3 |
| `fonts_ms` | Dauer Start-Schriften (mitgeliefert + Oberfläche) | 1.3 | 1.3 | 1.2 | 1.4 | 1.2 |
| `open_ms` | Dauer Datei laden und dekodieren | 0.9 | 0.9 | 0.8 | 0.9 | 0.8 |
| `rss_mb` | Arbeitsspeicher (RSS) in MiB | 24.7 | 24.9 | 24.4 | 24.9 | 24.4 |
| `tabs` | Tabs im Fenster | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |

Ziel „Kaltstart bis editierbar < 150 ms“: Median 48.3 ms – erreicht; p95 49.5 ms – erreicht. Die Läufe sind Warmstarts (Programm und Datei im Dateicache).

<details><summary>Rohdaten (JSON je Lauf)</summary>

```json
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.37,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":21.01,"t_first_redraw_ms":20.95,"t_fonts_ms":3.88,"fonts_ms":1.17,"t_document_ms":3.54,"open_ms":0.81,"t_loaded_ms":20.14,"t_first_draw_ms":23.58,"t_first_frame_ms":46.31,"t_editable_ms":46.31,"rss_mb":24.45,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.67,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":23.97,"t_first_redraw_ms":23.91,"t_fonts_ms":4.32,"fonts_ms":1.31,"t_document_ms":3.91,"open_ms":0.87,"t_loaded_ms":23.10,"t_first_draw_ms":26.58,"t_first_frame_ms":49.38,"t_editable_ms":49.38,"rss_mb":24.71,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.70,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":23.79,"t_first_redraw_ms":23.73,"t_fonts_ms":4.30,"fonts_ms":1.29,"t_document_ms":3.93,"open_ms":0.87,"t_loaded_ms":22.92,"t_first_draw_ms":26.37,"t_first_frame_ms":48.86,"t_editable_ms":48.86,"rss_mb":24.89,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.52,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":22.77,"t_first_redraw_ms":22.71,"t_fonts_ms":4.16,"fonts_ms":1.32,"t_document_ms":3.75,"open_ms":0.89,"t_loaded_ms":21.97,"t_first_draw_ms":25.11,"t_first_frame_ms":43.20,"t_editable_ms":43.20,"rss_mb":24.70,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.74,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":23.60,"t_first_redraw_ms":23.54,"t_fonts_ms":4.34,"fonts_ms":1.28,"t_document_ms":4.04,"open_ms":0.93,"t_loaded_ms":22.71,"t_first_draw_ms":26.26,"t_first_frame_ms":49.53,"t_editable_ms":49.53,"rss_mb":24.85,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.51,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":22.46,"t_first_redraw_ms":22.40,"t_fonts_ms":4.09,"fonts_ms":1.25,"t_document_ms":3.72,"open_ms":0.88,"t_loaded_ms":21.66,"t_first_draw_ms":24.71,"t_first_frame_ms":45.46,"t_editable_ms":45.46,"rss_mb":24.81,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.51,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":22.33,"t_first_redraw_ms":22.27,"t_fonts_ms":4.08,"fonts_ms":1.29,"t_document_ms":3.68,"open_ms":0.87,"t_loaded_ms":21.51,"t_first_draw_ms":24.57,"t_first_frame_ms":45.40,"t_editable_ms":45.40,"rss_mb":24.62,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.70,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":22.42,"t_first_redraw_ms":22.37,"t_fonts_ms":4.38,"fonts_ms":1.32,"t_document_ms":3.95,"open_ms":0.88,"t_loaded_ms":21.57,"t_first_draw_ms":24.67,"t_first_frame_ms":46.70,"t_editable_ms":46.70,"rss_mb":24.68,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.77,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":24.54,"t_first_redraw_ms":24.48,"t_fonts_ms":4.41,"fonts_ms":1.30,"t_document_ms":4.04,"open_ms":0.90,"t_loaded_ms":23.64,"t_first_draw_ms":26.98,"t_first_frame_ms":49.91,"t_editable_ms":49.91,"rss_mb":24.60,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.63,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":23.78,"t_first_redraw_ms":23.73,"t_fonts_ms":4.27,"fonts_ms":1.31,"t_document_ms":3.90,"open_ms":0.89,"t_loaded_ms":22.88,"t_first_draw_ms":26.41,"t_first_frame_ms":48.72,"t_editable_ms":48.72,"rss_mb":24.73,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.37,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":20.63,"t_first_redraw_ms":20.58,"t_fonts_ms":3.87,"fonts_ms":1.22,"t_document_ms":3.57,"open_ms":0.88,"t_loaded_ms":19.86,"t_first_draw_ms":22.62,"t_first_frame_ms":38.51,"t_editable_ms":38.51,"rss_mb":24.65,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.62,"settings_ms":0.10,"session_ms":0.00,"t_window_ms":24.16,"t_first_redraw_ms":24.10,"t_fonts_ms":4.26,"fonts_ms":1.30,"t_document_ms":3.85,"open_ms":0.87,"t_loaded_ms":23.29,"t_first_draw_ms":26.78,"t_first_frame_ms":49.29,"t_editable_ms":49.29,"rss_mb":24.83,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.64,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":23.56,"t_first_redraw_ms":23.51,"t_fonts_ms":4.22,"fonts_ms":1.29,"t_document_ms":3.83,"open_ms":0.87,"t_loaded_ms":22.74,"t_first_draw_ms":26.05,"t_first_frame_ms":48.08,"t_editable_ms":48.08,"rss_mb":24.68,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.70,"settings_ms":0.08,"session_ms":0.00,"t_window_ms":23.97,"t_first_redraw_ms":23.91,"t_fonts_ms":4.34,"fonts_ms":1.33,"t_document_ms":3.91,"open_ms":0.86,"t_loaded_ms":23.08,"t_first_draw_ms":26.63,"t_first_frame_ms":49.03,"t_editable_ms":49.03,"rss_mb":24.73,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.68,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":23.36,"t_first_redraw_ms":23.31,"t_fonts_ms":4.35,"fonts_ms":1.36,"t_document_ms":3.93,"open_ms":0.89,"t_loaded_ms":22.61,"t_first_draw_ms":25.47,"t_first_frame_ms":45.21,"t_editable_ms":45.21,"rss_mb":24.63,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.65,"settings_ms":0.09,"session_ms":0.00,"t_window_ms":23.81,"t_first_redraw_ms":23.75,"t_fonts_ms":4.24,"fonts_ms":1.27,"t_document_ms":3.84,"open_ms":0.86,"t_loaded_ms":23.01,"t_first_draw_ms":26.43,"t_first_frame_ms":48.57,"t_editable_ms":48.57,"rss_mb":24.51,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.36,"settings_ms":0.07,"session_ms":0.00,"t_window_ms":20.64,"t_first_redraw_ms":20.59,"t_fonts_ms":3.91,"fonts_ms":1.25,"t_document_ms":3.57,"open_ms":0.88,"t_loaded_ms":19.89,"t_first_draw_ms":22.66,"t_first_frame_ms":41.77,"t_editable_ms":41.77,"rss_mb":24.40,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.73,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":24.36,"t_first_redraw_ms":24.30,"t_fonts_ms":4.43,"fonts_ms":1.34,"t_document_ms":4.01,"open_ms":0.91,"t_loaded_ms":23.57,"t_first_draw_ms":26.65,"t_first_frame_ms":49.34,"t_editable_ms":49.34,"rss_mb":24.76,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.70,"settings_ms":0.08,"session_ms":0.01,"t_window_ms":23.47,"t_first_redraw_ms":23.42,"t_fonts_ms":4.32,"fonts_ms":1.30,"t_document_ms":3.90,"open_ms":0.85,"t_loaded_ms":22.67,"t_first_draw_ms":25.91,"t_first_frame_ms":47.71,"t_editable_ms":47.71,"rss_mb":24.66,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
{"renderer":"tiny-skia","renderer_requested":"software","backend":"","adapter":"","adapter_source":"","t0":"harness","t_main_ms":2.72,"settings_ms":0.09,"session_ms":0.01,"t_window_ms":24.18,"t_first_redraw_ms":24.13,"t_fonts_ms":4.35,"fonts_ms":1.30,"t_document_ms":3.97,"open_ms":0.89,"t_loaded_ms":23.36,"t_first_draw_ms":26.75,"t_first_frame_ms":49.29,"t_editable_ms":49.29,"rss_mb":24.62,"file_bytes":102402.00,"lines":1475.00,"tabs":1.00,"font":"JetBrains Mono","interface_font":"Adwaita Sans","os":"linux","version":"0.1.0"}
```

</details>
