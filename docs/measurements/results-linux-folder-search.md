# In Dateien suchen (Kern): linux

Erzeugt mit `cargo test --release -p strax-core --test folder_search -- --ignored --nocapture`, dreimal hintereinander aufgerufen, einmal mit dem Testordner auf tmpfs (`/tmp`, Standard von `tempfile`) und einmal auf der SSD (`TMPDIR` auf einen Ordner unter `target/`). Die Messung steht als ignorierter Test in `crates/strax-core/tests/folder_search.rs` (`measure_searching_2000_files`). Alle Zeiten in Millisekunden.

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-03 |
| System | Arch Linux, Kernel 7.3.6-arch1-1; `/tmp` ist tmpfs, die SSD (NVMe) hat btrfs |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads (`/proc/cpuinfo`) |
| Rust | 1.100.1, Release-Profil des Workspace (`lto = "fat"`, `codegen-units = 1`) |
| Stand | Commit 640ec50 (`crates/strax-core/src/folder_search.rs`) |

## Methode

- Gemessen wird der ganze Aufruf `search_folder`: Ordner durchlaufen mit den Regeln von `ignore`, jede Datei lesen, Binärprüfung, Zeichensatz erkennen und dekodieren, suchen, für jeden Treffer Zeile, Spalte und Zeilentext bestimmen. Der Rückruf sammelt die Treffer in einem `Vec`. Ein Thread.
- Testordner (deterministisch erzeugt): 2 000 Dateien mit je rund 25 KB Rust-ähnlichem Text, zusammen 51 202 700 Bytes, verteilt auf 40 × 3 Unterordner. Jede 40. Datei enthält das Suchwort zweimal (`unusual_needle` und `UNUSUAL_NEEDLE`), insgesamt 100 Treffer ohne und 50 mit Groß-/Kleinschreibung.
- Jede Abfrage läuft in einem Prozess fünfmal; der Test meldet Median, Minimum und Maximum und prüft jedes Mal Trefferzahl und Dateizahl. Die Tabelle nennt den Median der drei Aufrufe, Minimum und Maximum über alle 15 Läufe.
- Die Dateien sind gerade geschrieben worden und liegen damit im Seitencache; gemessen ist also der warme Fall. Den kalten Fall (Cache geleert) misst diese Messung nicht, dafür braucht es Root-Rechte.

## Ergebnisse

| Abfrage | Dateisystem | Treffer | Median | Min | Max |
| --- | --- | ---: | ---: | ---: | ---: |
| Text, ohne Groß-/Kleinschreibung (Standard) | tmpfs | 100 | 29.9 | 29.6 | 36.8 |
| Text, mit Groß-/Kleinschreibung | tmpfs | 50 | 26.8 | 26.3 | 32.9 |
| Text, ohne Groß-/Kleinschreibung (Standard) | btrfs, warm | 100 | 31.7 | 31.2 | 38.8 |
| Text, mit Groß-/Kleinschreibung | btrfs, warm | 50 | 29.1 | 28.3 | 29.6 |

Mediane der drei Aufrufe: tmpfs 29.8 / 30.6 / 29.9 und 26.5 / 27.8 / 26.8; btrfs 31.7 / 32.1 / 31.5 und 29.1 / 29.0 / 29.2.

## Einordnung

- 51 MB in 2 000 Dateien in 27–32 ms, also 1,6–1,9 GB/s im warmen Fall. Die Suche läuft in der App im Hintergrund-Thread; die Oberfläche bleibt währenddessen bedienbar, und Abbrechen greift vor der nächsten Datei.
- Ohne Groß-/Kleinschreibung ist die Suche rund 10 % langsamer, weil der Ausdruck dann mehrere Schreibweisen zulässt.
- Offen und nur auf dem jeweiligen System prüfbar: kalter Cache, Windows (NTFS, Virenscanner beim Öffnen jeder Datei) und Netzlaufwerke. Dort zählt vor allem die Zahl der Dateien, nicht die Größe.
