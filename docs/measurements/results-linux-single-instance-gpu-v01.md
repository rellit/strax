# Zweiter Start bei laufender Instanz: linux

Erzeugt mit `cargo xtask bench-single-instance --renderer gpu --runs 20`.

Messmethode: Eine Instanz läuft mit eigenen Ordnern für Einstellungen (unveränderte Vorlage) und Daten (anfangs leer) unter `target/bench-single-instance`; sie zeigt anfangs eine Datei mit 40 Zeilen, jeder Lauf übergibt eine weitere. Gemessen wird die Laufzeit des zweiten Prozesses `strax <Datei>` vom Start bis zum Ende, mit 1-ms-Abfrage. Der zweite Prozess übergibt den Pfad über 127.0.0.1 und wartet, bis die laufende Instanz den Frame mit dem Tab als präsentiert meldet (`OPENED`); seine Laufzeit reicht also vom Prozessstart bis zum sichtbaren Tab. Zwischen den Läufen 300 ms Pause.

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-04 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über X11 (`DISPLAY=:79`) |
| Renderer der Instanz | gpu |
| Läufe je Reihe | 20 |
| Programm | 22658512 Bytes, Commit 5036dc6 (mit lokalen Änderungen) |

| Reihe | Median | p95 | Min | Max |
| --- | ---: | ---: | ---: | ---: |
| neue Datei (Tab lädt und wird gezeichnet) | 16.1 | 17.7 | 15.1 | 18.0 |
| schon offene Datei (Tab wird gezeigt) | 9.6 | 11.2 | 9.0 | 11.8 |

Ziel „Datei öffnen bei laufender Instanz < 50 ms“ (neue Datei): Median 16.1 ms – erreicht; p95 17.7 ms – erreicht.

<details><summary>Rohdaten (ms je Lauf)</summary>

- neue Datei (Tab lädt und wird gezeichnet): 16.8, 18.0, 17.1, 17.5, 17.4, 15.4, 15.1, 17.7, 17.4, 15.9, 15.6, 15.2, 15.7, 15.7, 16.1, 16.8, 16.1, 15.9, 16.6, 15.5
- schon offene Datei (Tab wird gezeigt): 9.5, 11.8, 9.2, 10.3, 9.2, 9.3, 9.0, 9.3, 10.2, 9.9, 9.3, 9.6, 9.2, 9.8, 11.2, 9.9, 10.0, 10.7, 9.7, 9.3

</details>
