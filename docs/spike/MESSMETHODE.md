# Messmethode Startzeit

Wie `strax --bench-startup <datei>` und `cargo xtask bench-startup` messen, was die Zahlen bedeuten und wo ihre Grenzen liegen. Code: `crates/strax-app/src/measure.rs`, `crates/strax-app/src/main.rs`, `crates/strax-app/src/editor.rs` (Messpunkte im Widget), `xtask/src/bench.rs` (Auswertung).

## Ablauf

1. `cargo xtask bench-startup` baut die Release-Binary (außer mit `--no-build`) und startet sie N-mal nacheinander mit `--bench-startup <datei> --renderer <r>`, dazwischen 300 ms Pause.
2. Die Binary misst sich selbst, schreibt nach dem ersten präsentierten Frame mit Text **eine** JSON-Zeile auf stdout und beendet sich.
3. xtask sammelt die Zeilen und schreibt Median, p95 (nächster Rang), Minimum, Maximum und den ersten Lauf je Messgröße nach `docs/spike/results-<os>-<renderer>[-<datei>][-<label>].md`, mit Rohdaten.

Ohne weitere Angaben sind die Läufe **Warmstarts**: Programm, Bibliotheken, Schriften und Datei liegen nach dem ersten Lauf im Dateicache des Systems. Der erste Lauf steht deshalb getrennt in der Tabelle.

Varianten: `--file` wählt eine andere Datei, `--label` hängt einen Namen an die Ergebnisdatei, `--before BEFEHL` führt vor jedem Lauf (außerhalb der Messung) einen Shell-Befehl aus; Programm und Datei bekommt er als `$1` und `$2`. Die Umgebungsvariablen `WGPU_BACKEND`, `WGPU_POWER_PREF` und `FONTCONFIG_FILE` gibt xtask an die Binary weiter und vermerkt sie in der Ergebnisdatei. Alle Linux-Messungen des Spike-Berichts wiederholt `sh docs/spike/bench-linux.sh`.

### Kaltstart-Näherung (Linux)

`--before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'` wirft vor jedem Lauf Programm, Datei, alle System- und Benutzerschriften, die Bibliotheken in `/usr/lib` (oberste Ebene und `dri/`) und die Vulkan-Treiberbeschreibungen aus dem Seitencache (`posix_fadvise(POSIX_FADV_DONTNEED)`, ohne Root-Rechte). Seiten, die ein anderer Prozess eingeblendet hat (etwa Bibliotheken der Desktop-Umgebung), bleiben im Speicher, wie beim ersten Start nach dem Anmelden. Das ist eine Näherung: Ein echter Kaltstart nach einem Neustart kann langsamer sein, weil dann auch Teile des Systems nicht im Cache liegen.

### Versuch „nur Editorschrift“ (Linux)

`sh docs/spike/only-editor-font.sh` legt `testdata/generated/editor-font.conf` an, eine fontconfig-Datei mit nur einem Verzeichnis, das die Editorschrift enthält. Mit `FONTCONFIG_FILE` auf diese Datei liest fontdb (über cosmic-text in iced) nur diese Schrift statt aller Systemschriften. So lässt sich messen, was ein Start ohne Schriftsuche kostet, ohne iced zu ändern. Zeichen, die der Editorschrift fehlen, erscheinen dann als Kästchen; der Versuch ist für ASCII-Dateien gedacht.

## t0: Prozessstart

Alle Zeiten zählen ab t0, dem Start des Prozesses, nicht ab `main`. So steckt die Zeit des Laders (dynamische Bibliotheken, Relokationen) mit drin.

| System | Quelle | Auflösung |
| --- | --- | --- |
| Windows | `GetProcessTimes` (Erzeugungszeit) gegen `GetSystemTimePreciseAsFileTime` | 100 ns |
| macOS | `proc_pidinfo(PROC_PIDTBSDINFO)`, Felder `pbi_start_tvsec/usec` | 1 µs |
| Linux | `/proc/self/stat`, Feld 22 (Start in Clock-Ticks nach Boot) gegen `clock_gettime(CLOCK_BOOTTIME)` | 10 ms (`_SC_CLK_TCK` = 100) |

Weil Linux nur auf 10 ms genau ist, nimmt die Binary dort bevorzugt einen Zeitstempel, den xtask unmittelbar vor dem Start setzt: `STRAX_BENCH_T0_NS` (Nanosekunden seit der Unix-Epoche). Er liegt etwas **vor** dem echten Prozessstart (fork/exec), die Werte sind also eher zu langsam als zu schnell. Das Feld `t0` im JSON sagt, welche Quelle galt: `harness`, `os` oder `main` (keine bessere Quelle verfügbar, t0 = `main`).

## Messpunkte

Alle Zeitpunkte nimmt die Binary mit `Instant::now()` (monotone Uhr) und rechnet sie in Millisekunden ab t0 um.

| Feld | Gemessen wo | Bedeutung |
| --- | --- | --- |
| `t_main_ms` | erste Zeile von `main` | Prozessstart → `main` (Lader) |
| `t_fonts_ms` | Thread „fonts“, nach dem Einlesen der Systemschriften | Schriftdatenbank fertig |
| `fonts_ms` | ebenda | Dauer der Schriftsuche (cosmic-text `load_system_fonts`) |
| `t_document_ms` | Thread „open“, nach Laden und Dekodieren | Dokument im Kern fertig |
| `open_ms` | ebenda | Dauer Datei laden und dekodieren |
| `t_first_redraw_ms` | Editor-Widget, erstes `RedrawRequested` | erstes Neuzeichnen des Fensters, mit oder ohne Text |
| `t_window_ms` | Nachricht aus `window::open_events()` in `update` | iced meldet das Fenster als offen |
| `t_loaded_ms` | Nachricht `Opened` in `update` | Dokument und Schrift sind in der Oberfläche angekommen |
| `t_first_draw_ms` | Editor-Widget, `draw` mit sichtbarem Text | erster Frame mit Text an den Renderer übergeben |
| `t_first_frame_ms` | Editor-Widget, nächstes `RedrawRequested` danach | erster Frame mit Text präsentiert (siehe unten) |
| `t_editable_ms` | wie `t_first_frame_ms` | editierbar |
| `rss_mb` | beim Schreiben des JSON | Arbeitsspeicher (Linux `VmRSS`, Windows `WorkingSetSize`, macOS `pti_resident_size`), MiB |

Dazu kommen beschreibende Felder: `renderer` (der tatsächlich zeichnende Renderer: `wgpu` oder `tiny-skia`), `renderer_requested`, `backend` und `adapter` (nur bei wgpu), `adapter_source`, `font`, `file_bytes`, `lines`, `os`, `version`.

### Warum `t_window_ms` und `t_loaded_ms` oft gleich sind

Fenster, Schriften und Datei entstehen parallel: Die beiden Threads sind nach ~23 ms fertig, das Fenster samt Renderer viel später. iced verarbeitet Nachrichten aber erst, wenn der Hauptthread nach dem Anlegen von Fenster und Renderer wieder frei ist. Darum kommen `Opened` und die Fenster-Nachricht im selben Durchgang an. `t_window_ms` ist damit „Fenster und Renderer fertig, Ereignisschleife läuft“, nicht der Moment, in dem das Betriebssystem das Fenster anlegt.

### „Erster präsentierter Frame“

iced gibt keine Rückmeldung, wann ein Frame tatsächlich auf dem Bildschirm ist. Die Messung nähert das so an:

1. Das Widget merkt sich in `draw` den ersten Aufruf, in dem Text sichtbar ist (`t_first_draw_ms`), und fordert danach ein weiteres Neuzeichnen an.
2. iced zeichnet einen Frame vollständig (Aufbau, Rendern, `present`), bevor es das nächste `RedrawRequested` zustellt. Unter Wayland kommt das nächste `RedrawRequested` außerdem erst nach dem Frame-Callback des Compositors, also wenn der vorige Frame übernommen wurde.
3. Der Zeitpunkt dieses nächsten `RedrawRequested` ist `t_first_frame_ms`.

Damit ist `t_first_frame_ms` eine **obere Schranke** für „Frame mit Text an das System übergeben“. Unter Wayland enthält sie die Wartezeit auf den Compositor (in den Messungen 12–26 ms nach `t_first_draw_ms`), unter X11, Windows und macOS nur das Rendern und `present`. Ob das Bild in diesem Moment schon auf dem Monitor leuchtet, hängt am Compositor und an der Bildwiederholrate; das misst keine Software im Prozess.

`t_editable_ms` ist gleich `t_first_frame_ms`: Das Dokument ist in der Oberfläche, bevor der erste Frame mit Text gezeichnet wird, und von da an verarbeitet das Widget Tastendrücke. Ab dem sichtbaren Text kann man also tippen.

### Renderer und Adapter

- Der tatsächlich zeichnende Renderer wird im Widget aus dem Renderer-Typ gelesen (`iced::Renderer::Primary` = wgpu, `Secondary` = tiny-skia), nicht aus der Anforderung. Bei `auto` sieht man so, ob iced auf Software ausgewichen ist.
- Backend und Adapter: Mit `--verbose` liest Strax sie aus iceds eigener Log-Meldung („Selected: …“, `adapter_source: log`). Im Messmodus ist kein Logger aktiv, weil iced_wgpu bei aktivem Info-Log zusätzlich alle Adapter aufzählt, also vor dem ersten Frame mehr arbeitet als im normalen Start. Dann fragt Strax **nach** der Messung wgpu mit denselben Einstellungen (`WGPU_BACKEND`, `WGPU_POWER_PREF`) nach dem Adapter (`adapter_source: probe`). Das kostet Zeit, zählt aber nicht mehr mit.
- Renderer-Einstellungen: `--renderer` setzt `ICED_BACKEND` (`wgpu`, `tiny-skia` oder nichts für `auto`). Das wgpu-Backend ist unter Windows fest DirectX 12, unter macOS Metal, unter Linux Vulkan (dort kann `WGPU_BACKEND` für Versuche überschrieben werden). `WGPU_POWER_PREF` steht auf `low`, wenn nicht gesetzt. Geprüft in den Quellen von iced 0.14 und wgpu 27.

## Grenzen

- **Kaltstart:** Ohne `--before` sind alle Läufe Warmstarts. Die Kaltstart-Näherung (oben) gibt es nur unter Linux. Echter Kaltstart von Hand: Linux `sync; echo 3 | sudo tee /proc/sys/vm/drop_caches`, dann ein Lauf mit `--runs 1`; Windows und macOS Neustart, dann ein Lauf mit `--runs 1`.
- **Präsentation:** Siehe oben; obere Schranke für „an das System übergeben“, keine Messung am Bildschirm. Wer es genau wissen will, braucht eine Hochgeschwindigkeitskamera oder einen Fotosensor.
- **Linux-t0:** Mit der Quelle `os` nur auf 10 ms genau. xtask setzt deshalb immer `STRAX_BENCH_T0_NS`. Startet man `strax --bench-startup` von Hand, gilt die grobe Quelle.
- **Bildschirm und Compositor:** Unter GNOME/Wayland bestimmt der Compositor mit, wann der Frame-Callback kommt. Messungen über Xvfb, in einer VM oder über Remote Desktop sind nicht mit denen am echten Bildschirm vergleichbar.
- **Schriften:** `fonts_ms` hängt an der Zahl der installierten Schriften (hier 1441 Dateien). Fehlen dem Text Zeichen in der Editor-Schrift (z. B. Chinesisch ohne installierte CJK-Schrift), durchsucht cosmic-text beim ersten Zeichnen alle Systemschriften nach Ersatz; das verschiebt `t_first_draw_ms` und `rss_mb` deutlich. Die Standard-Datei `utf8-100k.txt` enthält solche Zeichen absichtlich, `log-100k.log` ist reines ASCII.
- **RSS:** Ein Zeitpunkt (nach dem ersten Frame), kein Spitzenwert. Unter wgpu zählen Treiberpuffer mit, die das System teilweise mit anderen Prozessen teilt.
- **Ein Rechner:** Zahlen gelten für das in der Ergebnisdatei genannte System. Vergleiche nur zwischen Ergebnisdateien desselben Rechners.
