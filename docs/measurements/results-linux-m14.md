# M14 unter Linux: Ordner, Schnell öffnen, In Dateien suchen

Drei Fragen zu M14, gemessen am 3. Dezember 2026:

1. Wird der Start langsamer, wenn die Sitzung ein Fenster mit geöffnetem Ordner und eingeblendetem Dateibaum wiederherstellt?
2. Wie lange dauert es in einem Ordner mit 50 000 Dateien von Strg+P bis zur ersten Liste?
3. Wie lange braucht „In Dateien suchen“ über die Testdaten?

Einzelergebnisse des Starts mit Rohdaten:

- `results-linux-software-m14-ohne-ordner.md`, `…-m14-ohne-ordner-2.md`: ohne Sitzung (Bezug)
- `results-linux-software-folder-m14.md`, `…-folder-m14-2.md`: Sitzung mit dem Ordner des Repositorys und offenem Dateibaum
- `results-linux-software-folder-m14-50k.md`: Sitzung mit einem Ordner von 50 000 Dateien und offenem Dateibaum
- `results-linux-software-m14-kalt-ohne-ordner.md`, `results-linux-software-folder-m14-kalt.md`: Kaltstart-Näherung ohne und mit Ordner

## Aufbau

| Angabe | Wert |
| --- | --- |
| System | Arch Linux, Kernel 7.3.6-arch1-1; `/tmp` ist tmpfs, die SSD (NVMe) hat btrfs |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | Xvfb `:78`, 1600 × 1000 × 24, ohne Fenstermanager; `WAYLAND_DISPLAY` entfernt; Strax-Fenster in Standardgröße, Skalierung 1 |
| Renderer | Software (tiny-skia), wie unter Linux voreingestellt; eine GPU gibt es in Xvfb nicht |
| Programm | Release-Build (`lto = "fat"`). Warmstarts und Schnell öffnen: Commit 4b1ac9c, 22 403 696 Bytes. Kaltstart-Näherung und In Dateien suchen: Commit ac1299b, 22 403 632 Bytes. Dazwischen ändert sich in der Anwendung nur, wann In Dateien suchen den ersten Treffer meldet (siehe dort). |
| Ordner | eigene Konfigurations- und Datenordner (`STRAX_CONFIG_DIR`, `STRAX_DATA_DIR`, `XDG_CONFIG_HOME`, `XDG_DATA_HOME`), Einstellungen unverändert |
| Last | Lastmittel 0,3–1,9; auf dem Rechner liefen zeitweise Builds einer anderen Sitzung. Einzelne Ausreißer sind in den Tabellen als Maximum zu sehen. |

## 1. Start mit Ordner und Dateibaum

**Methode:** `cargo xtask bench-startup --renderer software --runs 20 --no-build`, Datei `testdata/generated/utf8-100k.txt` (100 KB, 1475 Zeilen), Messgrößen und Verfahren wie in `docs/spike/MESSMETHODE.md`. Neu ist `--session-folder DIR` (Commit 29ccb85): Die Sitzung bekommt ein Fenster mit `folder = DIR` und `file_tree_open = true`; die Datei der Kommandozeile wird darin der einzige Tab. Ohne die Option gibt es keine Sitzung. Reihenfolge der Durchgänge: ohne, mit, ohne, mit, 50 000 Dateien, damit eine Drift der Maschine auffällt. Die Kaltstart-Näherung wirft vor jedem Lauf Programm, Datei, Schriften und Bibliotheken aus dem Seitencache (`--before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'`).

Ordner: `.` ist das Repository selbst (der Baum zeigt dessen oberste Ebene); `/tmp/files50k` ist der Ordner aus Abschnitt 2.

Median / p95 in ms, Arbeitsspeicher in MiB, je 20 Läufe:

| Messgröße | ohne (1) | mit `.` (1) | ohne (2) | mit `.` (2) | mit 50 000 Dateien |
| --- | ---: | ---: | ---: | ---: | ---: |
| erster Frame mit Text gezeichnet | 15,3 / 15,4 | 15,2 / 15,6 | 15,3 / 15,7 | 15,3 / 15,8 | 15,3 / 17,8 |
| **editierbar** (erster Frame präsentiert) | **27,9 / 28,1** | **28,3 / 28,6** | **28,1 / 28,5** | **28,3 / 28,9** | **28,4 / 31,1** |
| editierbar, Min–Max | 27,7–28,2 | 27,6–28,7 | 27,6–28,6 | 27,9–42,4 | 28,0–34,2 |
| Arbeitsspeicher (RSS) | 23,5 | 23,7 | 23,5 | 23,6 | 23,6 |

Kaltstart-Näherung, Median / p95 (Min–Max) in ms:

| Messgröße | ohne Ordner | mit `.` |
| --- | ---: | ---: |
| erster Frame mit Text gezeichnet | 35,7 / 37,5 | 35,8 / 36,2 |
| **editierbar** | **48,5 / 50,3** (40,1–51,9) | **49,0 / 49,4** (48,5–49,5) |

**Bewertung:**

- Bis zum gezeichneten ersten Frame ist kein Unterschied messbar (15,2–15,3 ms in allen Varianten). Vor dem ersten Bild wird kein Ordner gelesen und kein Beobachter gestartet; das bestätigt auch der Ordner mit 50 000 Dateien, der dieselben Zeiten hat wie das Repository.
- Bis „editierbar“ liegt der Start mit Ordner im Median 0,2–0,4 ms (warm) bzw. 0,5 ms (kalt) über dem ohne, also rund 1 %. Die beiden Bezugsdurchgänge unterscheiden sich untereinander um 0,2 ms; der Abstand liegt also am Rand des Rauschens, ist aber in allen Paaren gleich gerichtet und damit wohl echt. Er entsteht zwischen Zeichnen und Präsentieren: Im ersten Bild steht die Spalte des Baums mit Kopf (Ordnername, ×) und „Reading …“, deren Schrift und Icon tiny-skia zusätzlich rastert.
- Entscheidung: Die Spalte bleibt im ersten Bild. Käme sie erst danach, spränge der Text nach dem ersten Bild um 237 px zur Seite. 0,3 ms sind dagegen der kleinere Preis.
- Ziel „Kaltstart bis editierbar < 150 ms“: erreicht (warm 28,3 ms, Kaltstart-Näherung 49,0 ms im Median).

## 2. Schnell öffnen: Strg+P bis zur ersten Liste

**Methode:** Benchmark in der Anwendung (`crates/strax-app/src/app/folder_bench.rs`), eingeschaltet mit `STRAX_BENCH_FOLDER=quick-open`. Nach dem ersten präsentierten Bild wiederholt das Fenster, das seinen Ordner aus der Sitzung hat, einen Schritt: Es ruft dieselbe Funktion wie Strg+P auf und misst bis zum Präsentieren des Bildes, das die erste Liste aus den Dateien des Ordners zeigt („präsentiert“ wie beim Start: Beginn des folgenden Bildes). Dann schließt es Schnell öffnen. Je Prozess 10 kalte Schritte (vorher wird die Dateiliste vergessen, der Ordner also neu durchlaufen) und 10 warme (die Liste vom letzten Öffnen erscheint sofort, der Ordner wird im Hintergrund erneut durchlaufen). Drei Prozesse je Ordner.

Enthalten: Karte öffnen, Ordner im Hintergrund durchlaufen (`list_files` mit den Regeln von `ignore`), sortieren, ohne Suchtext ordnen (zuletzt geöffnete Dateien zuerst) in einem eigenen Thread, Aufbau der Oberfläche, Zeichnen und Präsentieren mit 12 Zeilen.

**Ordner:** 50 000 Dateien in 500 Ordnern (50 × 10, zwei Ebenen), je 100 Dateien mit Namen wie `golf_lima_026.rs`, Inhalt eine Zeile; erzeugt mit dem Skript unten. Einmal auf tmpfs (`/tmp/files50k`), einmal als Kopie auf der SSD (btrfs, unter `target/`). Die Dateien waren gerade geschrieben bzw. kopiert, der Seitencache also warm. Sitzung: ein Fenster mit diesem Ordner, Dateibaum geschlossen, ein leerer Tab.

Median der drei Prozesse, Min–Max über alle 30 Schritte, in ms:

| Ordner | kalt (neu durchlaufen) | kalt Min–Max | warm (Liste vorhanden) | warm Min–Max |
| --- | ---: | ---: | ---: | ---: |
| tmpfs | 86,9 / 86,2 / 87,1 | 84,9–89,8 | 10,4 / 10,3 / 10,3 | 10,3–10,8 |
| btrfs (SSD) | 99,0 / 99,0 / 99,1 | 97,5–107,1 | 10,3 / 10,4 / 10,3 | 10,2–11,3 |

**Bewertung:**

- Beim ersten Strg+P in einem Ordner mit 50 000 Dateien steht die Liste nach 86–99 ms. Davon ist etwa ein Bild (rund 10 ms, siehe warm) Zeichnen; der Rest ist das Durchlaufen des Ordners. Die Karte selbst erscheint sofort mit „Listing …“ im Feld, die Oberfläche bleibt bedienbar.
- Jedes weitere Strg+P zeigt nach gut 10 ms die vorige Liste, also im nächsten Bild.
- Nicht gemessen: kalter Seitencache (braucht Root-Rechte zum Leeren), Windows (NTFS, Virenscanner beim Lesen jedes Ordners) und Netzlaufwerke. Dort zählt vor allem die Zahl der Ordner und Dateien.

## 3. In Dateien suchen

**Methode:** derselbe Benchmark mit `STRAX_BENCH_FOLDER=find` und `STRAX_BENCH_QUERY=<Suchtext>`. Jeder Schritt öffnet die Karte mit dem Suchtext (die Suche beginnt sofort, ohne die Tipp-Pause von 120 ms) und misst bis zum Eintreffen der ersten Treffer im Fenster, bis zur Meldung „Suche fertig“ und bis zum Präsentieren des Bildes, das das Ende zeigt; dann schließt er die Karte. Optionen: Standard (ohne Groß-/Kleinschreibung, kein ganzes Wort, kein regulärer Ausdruck). Je Prozess 10 Schritte, drei Prozesse je Suchtext.

**Ordner:** `testdata/generated` aus `cargo xtask gen-testdata` auf der SSD (btrfs), Seitencache warm. Durchsucht werden 18 Textdateien mit zusammen 106 593 028 Bytes, darunter `log-100mb.log` (104 857 644 Bytes); `binary.bin` wird als Binärdatei übersprungen, die Verknüpfung in `editor-font/` nicht verfolgt. Die Suche geht die Dateien nach Namen sortiert durch.

Median der drei Prozesse (Min–Max über alle 30 Schritte), in ms:

| Suchtext | Treffer | erste Treffer | Suche fertig | Bild mit Ergebnis |
| --- | ---: | ---: | ---: | ---: |
| `render_line` | 262 | 60,0 / 60,2 / 60,0 (59,5–62,2) | 63,3 / 63,6 / 63,3 (62,8–66,1) | 74,9 / 75,4 / 75,0 (74,4–79,0) |
| `Übergröße` | 923 | 56,2 / 56,2 / 56,2 (55,8–76,9) | 68,5 / 68,8 / 68,6 (68,2–94,4) | 73,5 / 74,3 / 73,7 (73,2–100,9) |
| `id=929410` | 3 | 8,2 / 8,1 / 8,1 (6,0–8,3) | 84,3 / 84,7 / 85,6 (83,6–89,7) | 90,3 / 90,6 / 91,5 (89,5–95,8) |
| `ERROR` | 10 000 (Grenze) | 8,4 / 8,3 / 8,4 (6,0–8,5) | 60,1 / 60,0 / 60,0 (59,4–63,0) | 63,0 / 62,9 / 63,0 (62,3–65,9) |

**Vorher** (Commit 4b1ac9c): Die Treffer gingen in Schüben von 500 oder alle 40 ms ab Beginn der Suche an das Fenster. Der erste Treffer von `id=929410` und `ERROR` steht in `log-100k.log`, vor der großen Datei; trotzdem kam er erst nach 48,0–48,3 ms (Median), weil der erste Schub auf die 100-MB-Datei wartete. Seit Commit ac1299b geht der erste Treffer sofort ab: 8,1–8,4 ms. Die übrigen Zeiten änderten sich nicht (Abweichung unter 1 ms).

**Bewertung:**

- Über alle 107 MB ist die Suche nach 63–85 ms fertig, also 1,3–1,7 GB/s; das passt zur Messung des Kerns (`results-linux-folder-search.md`: 1,6–1,9 GB/s). Die 100-MB-Datei bestimmt die Zeit; `render_line` und `Übergröße` treffen erst in Dateien, die nach ihr kommen, daher ihre späten ersten Treffer.
- `id=929410` braucht länger als `render_line`, obwohl es fast nie trifft. Warum, ist nicht untersucht; die Geschwindigkeit hängt vom Suchtext ab (vermutlich vom Vorfilter des Ausdrucks ohne Groß-/Kleinschreibung).
- `ERROR` hört nach 10 000 Treffern in der 100-MB-Datei auf und sagt das in der Zusammenfassung; die Datei wird trotzdem erst ganz gelesen, daher auch hier 60 ms.
- Vom Ende der Suche bis zum präsentierten Bild vergehen 3–12 ms: ein Bild, bei vielen Treffern mit dem Aufbau der Liste.

## Aufrufe

Start (aus dem Wurzelordner des Repositorys, `DISPLAY=:78`):

```bash
cargo xtask bench-startup --renderer software --runs 20 --no-build --label m14-ohne-ordner
cargo xtask bench-startup --renderer software --runs 20 --no-build --label m14 --session-folder .
cargo xtask bench-startup --renderer software --runs 20 --no-build --label m14-50k --session-folder /tmp/files50k
cargo xtask bench-startup --renderer software --runs 20 --no-build --label m14-kalt --session-folder . \
    --before 'python3 -I docs/spike/evict-cache.py "$1" "$2"'
```

Schnell öffnen und In Dateien suchen (Sitzung mit `folder = "<Ordner>"` im Datenordner, je Lauf frisch kopiert):

```bash
STRAX_BENCH_FOLDER=quick-open target/release/strax --renderer software
STRAX_BENCH_FOLDER=find STRAX_BENCH_QUERY=render_line target/release/strax --renderer software
```

Ordner mit 50 000 Dateien:

```python
import os
root = "files50k"
words = ["alpha", "bravo", "charlie", "delta", "echo", "foxtrot", "golf", "hotel", "india", "juliet",
         "kilo", "lima", "mike", "november", "oscar", "papa", "quebec", "romeo", "sierra", "tango"]
exts = [".rs", ".txt", ".md", ".toml", ".json"]
n = 0
for a in range(50):
    for b in range(10):
        d = os.path.join(root, f"{words[a % 20]}_{a:02d}", f"{words[(a + b) % 20]}_{b}")
        os.makedirs(d, exist_ok=True)
        for c in range(100):
            name = f"{words[c % 20]}_{words[(c * 7 + a) % 20]}_{c:03d}{exts[c % 5]}"
            with open(os.path.join(d, name), "w") as f:
                f.write(f"file {n}\n")
            n += 1
```
