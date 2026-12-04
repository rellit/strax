# Zweiter Start bei laufender Instanz: linux

Erzeugt mit `cargo xtask bench-single-instance --renderer software --runs 20`.

Messmethode: Eine Instanz läuft mit eigenen Ordnern für Einstellungen (unveränderte Vorlage) und Daten (anfangs leer) unter `target/bench-single-instance`; sie zeigt anfangs eine Datei mit 40 Zeilen, jeder Lauf übergibt eine weitere. Gemessen wird die Laufzeit des zweiten Prozesses `strax <Datei>` vom Start bis zum Ende, mit 1-ms-Abfrage. Der zweite Prozess übergibt den Pfad über 127.0.0.1 und wartet, bis die laufende Instanz den Frame mit dem Tab als präsentiert meldet (`OPENED`); seine Laufzeit reicht also vom Prozessstart bis zum sichtbaren Tab. Zwischen den Läufen 300 ms Pause.

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-03 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über X11 (`DISPLAY=:79`) |
| Renderer der Instanz | software |
| Läufe je Reihe | 20 |
| Programm | 22658512 Bytes, Commit 5036dc6 |

| Reihe | Median | p95 | Min | Max |
| --- | ---: | ---: | ---: | ---: |
| neue Datei (Tab lädt und wird gezeichnet) | 16.0 | 16.1 | 14.9 | 17.1 |
| schon offene Datei (Tab wird gezeigt) | 8.7 | 12.9 | 3.4 | 12.9 |

Ziel „Datei öffnen bei laufender Instanz < 50 ms“ (neue Datei): Median 16.0 ms – erreicht; p95 16.1 ms – erreicht.

<details><summary>Rohdaten (ms je Lauf)</summary>

- neue Datei (Tab lädt und wird gezeichnet): 17.1, 16.0, 16.1, 16.1, 16.1, 16.0, 16.1, 14.9, 16.0, 16.0, 16.0, 16.0, 14.9, 14.9, 14.9, 16.0, 16.0, 16.1, 16.1, 16.0
- schon offene Datei (Tab wird gezeigt): 3.4, 8.7, 7.6, 8.7, 8.6, 12.9, 11.8, 8.7, 8.7, 8.7, 8.6, 8.7, 9.7, 9.7, 10.7, 12.8, 10.8, 10.8, 12.9, 8.6

</details>
