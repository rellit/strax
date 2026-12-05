# Start mit `strax --diff` (M13): linux

Ziel aus `GOAL.md`, M13: Das erste Bild kommt wie bei einem normalen Start, die Unterschiede sind spätestens 50 ms danach zu sehen. Aus `docs/KONZEPT-LANG.md` („Zwei Dateien vergleichen“): zwei 10-MB-Dateien mit 1000 Änderungen in unter 1 s, die Oberfläche bleibt dabei bedienbar.

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-03 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | Xvfb `:77`, 1600 × 1000 × 24, ohne Fenstermanager; Strax-Fenster in Standardgröße, Skalierung 1 |
| Renderer | Software (tiny-skia). Xvfb hat keine GPU; GPU-Werte fehlen deshalb. |
| Programm | Release-Build (`lto = "fat"`), 22 178 288 Bytes, Commit 7ff242f |
| Einstellungen | settings.toml aus der Vorlage, eigener leerer Daten- und Konfigurationsordner unter `target/bench-startup-diff`, keine Sitzung |
| Last | Auf dem Rechner liefen zeitweise Builds einer anderen Sitzung. |

## Methode

- `cargo xtask bench-startup --renderer software --runs 20 --label m13 --diff LINKS RECHTS --binary PFAD` startet Strax 20-mal mit `--bench-startup --diff LINKS RECHTS`. `--binary` misst eine Kopie des Release-Builds, weil sich mehrere Arbeitsbäume ein `target/` teilen.
- t0 ist der Prozessstart aus Sicht des Messprogramms (`docs/spike/MESSMETHODE.md`). Die Läufe sind Warmstarts: Programm und Dateien liegen im Dateicache.
- Strax zeichnet mit `--diff` drei Tabs: beide Dateien und den Vergleich (aktiv). Der Lauf endet, sobald das erste Bild präsentiert ist, das die Unterschiede zeigt: Die rechte Seite des Vergleichs meldet ihr erstes präsentiertes Bild, nachdem das Ergebnis des Diff-Threads in der Oberfläche angekommen ist. Liegt das Ergebnis schon vor dem ersten Bild vor, zeigt bereits das erste Bild die Unterschiede (Abstand 0).
- Zum Vergleich startet derselbe Build mit nur der linken Datei (`--file LINKS`, „normaler Start“).
- Testdaten: `cargo xtask gen-testdata` schreibt `diff-100k-left.log`/`-right.log` (100 KB, 50 Unterschiede) und `diff-10mb-left.log`/`-right.log` (10 MB, 1000 Unterschiede). Links ist das Log aus `strax_testdata::write_log`, rechts eine Kopie mit gleichmäßig verteilten Änderungen, reihum: Zeile verlängert, Zeile eingefügt, Zeile entfernt. Ein Test in `xtask` prüft, dass der Vergleich genau so viele Unterschiede findet; `diff` aus GNU diffutils zählt dieselben 50 bzw. 1000.

Rohdaten und alle Messgrößen: `results-linux-software-diff-diff-100k-left-m13.md`, `results-linux-software-diff-100k-left-m13.md`, `results-linux-software-diff-diff-10mb-left-m13.md`, `results-linux-software-diff-10mb-left-m13.md`, vor dem parallelen Laden `results-linux-software-diff-diff-10mb-left-m13-nacheinander.md`.

## Ergebnis

Median über 20 Läufe, in Klammern p95, Zeiten in Millisekunden ab t0.

| Messgröße | 100 KB normal | 100 KB `--diff` | 10 MB normal | 10 MB `--diff` |
| --- | ---: | ---: | ---: | ---: |
| beide Dateien geladen (`t_document_ms`) | 2,4 | 2,5 | 23,7 | 25,1 |
| erstes Bild präsentiert (`t_first_frame_ms`) | 27,6 (27,8) | 32,0 (32,5) | 38,5 (39,3) | 44,3 (45,0) |
| Vergleich an den Diff-Thread gegeben | – | 13,4 | – | 25,1 |
| Dauer im Diff-Thread (`compare_ms`) | – | 0,4 | – | 37,3 (38,1) |
| Ergebnis in der Oberfläche (`t_compared_ms`) | – | 14,1 | – | 62,6 (63,6) |
| erstes Bild mit Unterschieden | – | 32,0 (32,5) | – | 68,0 (68,9) |
| **Unterschiede nach dem ersten Bild** | – | **0,0 (0,0)** | – | **23,5 (24,5)** |
| gefundene Unterschiede | – | 50 | – | 1000 (exakt, ohne Zeitlimit) |
| Arbeitsspeicher (RSS) in MiB | 23,4 | 25,1 | 34,8 | 53,1 |

Bewertung:

- **Unterschiede spätestens 50 ms nach dem ersten Bild: erreicht.** Bei 100 KB ist der Vergleich (0,4 ms) fertig, bevor das erste Bild gezeichnet wird; schon das erste Bild zeigt die Unterschiede. Bei 10 MB folgen sie 23,5 ms nach dem ersten Bild (p95 24,5 ms, Maximum 24,6 ms).
- **10 MB mit 1000 Änderungen unter 1 s: erreicht**, 37,3 ms im Diff-Thread, 68 ms vom Prozessstart bis zum Bild mit allen Unterschieden. Der Kern allein braucht für dieselbe Größe 14,3 ms (`results-linux-diff.md`); dazu kommen hier das Holen der Zeilen aus beiden Ropes, die Zeilenzuordnung in Reihen und die Konkurrenz mit dem gleichzeitig zeichnenden Hauptthread.
- **Erstes Bild wie bei einem normalen Start: knapp, nicht ganz.** Das erste Bild kommt 4,4 ms (100 KB) bzw. 5,8 ms (10 MB) später als mit einer Datei. Fast alles davon ist Zeichnen und Präsentieren in Software: Das Bild des Vergleichs hat zwei Textflächen, Kopfzeile, Mittelleiste und Übersichtsleiste (vom fertigen Zeichnen bis zum Präsentieren 17,1 statt 13,0 ms bei 100 KB). Die zweite 10-MB-Datei kostet nur noch 1,4 ms, weil beide Dateien gleichzeitig laden (siehe unten). Das Ziel „Kaltstart unter 150 ms“ bleibt mit 44 ms weit erreicht.
- **Oberfläche bleibt bedienbar:** Bei 10 MB ist das erste Bild 18 ms vor dem Ergebnis des Vergleichs präsentiert; der Hauptthread wartet also nicht auf den Diff-Thread. Von Hand geprüft (Xvfb, `xdotool`): In der 10-MB-Ansicht 22 Zeichen mit 15 ms Abstand getippt; jedes Zeichen erscheint, die Zählung zeigt erst die alte Zahl und nach dem Tippen „1001 differences“ (Entprellung 50 ms, dann neuer Vergleich im Hintergrund). Eine Bildzeit-Messung beim Tippen im Vergleich gibt es noch nicht.

## Beide Dateien gleichzeitig laden (Commit e80028d)

Vorher lud der Start-Thread alle Dateien nacheinander. Mit zwei 10-MB-Dateien kam das erste Bild dadurch 26 ms nach dem einer einzelnen Datei:

| 10 MB `--diff` | nacheinander (7a134c3) | gleichzeitig (7ff242f) |
| --- | ---: | ---: |
| beide Dateien geladen | 44,1 | 25,1 |
| erstes Bild präsentiert | 63,8 | 44,3 |
| erstes Bild mit Unterschieden | 83,9 | 68,0 |
| Unterschiede nach dem ersten Bild | 20,5 | 23,5 |

Der Abstand zwischen erstem Bild und Unterschieden wird etwas größer, weil der Vergleich jetzt früher beginnt und länger neben dem Zeichnen des ersten Bilds läuft (34,5 → 37,3 ms); die Unterschiede sind trotzdem 16 ms früher zu sehen.

## Programmgröße

22 178 288 Bytes. Der letzte gemessene Stand von main vor M13 (7781c54, M10 und M12 zusammengeführt, `results-linux-software-m10-merge-ribbon.md`) hatte 21 925 424 Bytes; die Vergleichsansicht kostet also rund 0,25 MB. Das Ziel „unter 30 MB“ ist erreicht; das bis 5. Dezember 2026 geltende Ziel „unter 20 MB“ war schon vor M13 verfehlt (seit der WebAssembly-Laufzeit für die Grammatiken, M11).
