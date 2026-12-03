# Vergleich (Diff-Kern): linux

Erzeugt mit `cargo test --release -p strax-core --test diff -- --ignored --nocapture --test-threads=1`, dreimal hintereinander aufgerufen. Die Messungen stehen als ignorierte Tests in `crates/strax-core/tests/diff.rs` (`measure_*`). Alle Zeiten in Millisekunden.

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-03 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads (`/proc/cpuinfo`) |
| Rust | 1.100.1, Release-Profil des Workspace (`lto = "fat"`, `codegen-units = 1`) |
| Stand | Commit 4bd3e58 plus Diff-Kern (`crates/strax-core/src/diff.rs`) |

## Methode

- Gemessen wird nur der Aufruf `diff_lines` auf fertigen Zeilenlisten (`&[&str]`, ohne Zeilenenden), in einem Thread, mit Standardoptionen und ohne Zeitlimit. Nicht enthalten: Datei lesen und dekodieren, Zeilen aus der Rope holen, Zeichnen.
- Jedes Szenario läuft in einem Prozess mehrmals (10 MB: 9 Läufe, 100 KB: 21 Läufe); der Test meldet Median, Minimum und Maximum. Die Tabelle nennt den Median der drei Aufrufe, Minimum und Maximum über alle Läufe.
- Jeder Lauf prüft das Ergebnis: `exact` ist wahr, und A plus Hunks ergibt genau B.
- Zusätzlich wird `diff_inline` für alle Zeilenpaare der geänderten Hunks gemessen (je ein Durchgang).

Testdaten (deterministisch erzeugt):

- **Log:** `strax_testdata::write_log`, derselbe Generator wie `cargo xtask gen-testdata` (`log-*.log`). Fast jede Zeile ist einmalig (Zeitstempel, Request-ID).
- **Repetitiv:** zufällig aus 24 Code-Zeilen (`}`, Leerzeile, `return None;` …) zusammengesetzt; jede Zeile kommt in 10 MB rund 20 000-mal vor. Damit hilft die Abkürzung für Zeilen, die nur auf einer Seite vorkommen, nicht – das ist der schwerere Fall für Myers.
- **Änderungen:** an zufälligen Stellen (Startwert 13), zu gleichen Teilen: Zeile geändert (` retry=1` angehängt), neue Zeile eingefügt, Zeile gelöscht, vorige Zeile verdoppelt, zwei Nachbarzeilen vertauscht. Verdoppelte und vertauschte Zeilen sind nicht einmalig, die Suche muss sie also wirklich zuordnen.

## Ergebnisse

| Szenario | Zeilen A / B | Hunks | geänderte Zeilen | Median | Min | Max | Ziel |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 10 MB Log, 1000 Änderungen | 102 433 / 102 593 | 1 187 | 1 394 | 14.3 | 12.9 | 23.3 | < 1 s – erreicht |
| 10 MB repetitiv, 1000 Änderungen | 473 221 / 473 382 | 1 189 | 1 381 | 40.5 | 38.2 | 45.8 | < 1 s – erreicht |
| 100 KB Log, 50 Änderungen | 996 / 1 003 | 55 | 65 | 0.07 | 0.06 | 0.16 | deutlich unter 50 ms – erreicht |
| 100 KB repetitiv, 50 Änderungen | 4 683 / 4 691 | 56 | 66 | 0.27 | 0.27 | 0.57 | deutlich unter 50 ms – erreicht |

Mediane der drei Aufrufe: 10 MB Log 14.26 / 14.98 / 14.08; 10 MB repetitiv 40.50 / 38.51 / 40.45; 100 KB Log 0.07 / 0.07 / 0.06; 100 KB repetitiv 0.27 / 0.27 / 0.27.

Mehr Hunks als Änderungen, weil eine Vertauschung zwei Hunks ergibt (eine Zeile wandert). Weniger als 1000 bzw. 50 Änderungen gibt es nur, wenn zwei Zufallsstellen zusammenfallen.

`diff_inline` für alle Zeilenpaare der Hunks: 10 MB Log 202 Paare in 1.64–1.69 ms (rund 8 µs je Paar), 10 MB repetitiv 191 Paare in 0.49 ms, 100 KB 9 Paare in 0.03–0.11 ms. Die Oberfläche braucht das nur für die sichtbaren Zeilen.

## Zeitlimit

Zwei unabhängige Texte mit je 5 000 000 Zeilen aus den Werten `x`, `y`, `z` (je rund 10 MB): Der minimale Vergleich bräuchte hier sehr lange. Mit einem Zeitlimit von 200 ms endet `diff_lines` im Median 0.75–0.79 ms nach dem Limit (Median aus 5 Läufen, drei Aufrufe). Das Ergebnis ist als nicht exakt markiert, und A plus Hunks ergibt weiterhin genau B.

## Einordnung

- Kriterium „zwei 10-MB-Logdateien mit 1000 Änderungen in unter 1 s“: der Kern braucht 14 ms, im schweren repetitiven Fall 41 ms. Dass die Oberfläche währenddessen bedienbar bleibt, ist Sache des Hintergrund-Threads in der App.
- Kriterium „100 KB mit 50 Änderungen, Unterschiede spätestens 50 ms nach dem ersten Bild“: der Kern-Anteil liegt unter 0.3 ms; der Rest des Budgets gehört dem Holen der Zeilen und dem Zeichnen.
- Im Log-Fall sind die geänderten Zeilen einmalig. Zeilen, die nur auf einer Seite vorkommen, nimmt der Kern vor der Suche heraus (das ändert die Minimalität nicht); deshalb ist der Log-Fall trotz gleicher Dateigröße schneller als der repetitive, der viermal so viele Zeilen hat und in dem keine Zeile herausfällt.
