# Zweiter Start bei laufender Instanz: linux

Erzeugt mit `cargo xtask bench-single-instance --renderer software --runs 20`.

Messmethode: Eine Instanz läuft mit eigenen Ordnern für Einstellungen (unveränderte Vorlage) und Daten (anfangs leer) unter `target/bench-single-instance`; sie zeigt anfangs eine Datei mit 40 Zeilen, jeder Lauf übergibt eine weitere. Gemessen wird die Laufzeit des zweiten Prozesses `strax <Datei>` vom Start bis zum Ende, mit 1-ms-Abfrage. Der zweite Prozess übergibt den Pfad über 127.0.0.1 und wartet, bis die laufende Instanz den Frame mit dem Tab als präsentiert meldet (`OPENED`); seine Laufzeit reicht also vom Prozessstart bis zum sichtbaren Tab. Zwischen den Läufen 300 ms Pause.

| Angabe | Wert |
| --- | --- |
| Datum (UTC) | 2026-12-03 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads |
| Anzeige | wayland (GNOME), Fenster über X11 (`DISPLAY=:77`) |
| Renderer der Instanz | software |
| Läufe je Reihe | 20 |
| Programm | 14295336 Bytes, Commit 9634574 |

| Reihe | Median | p95 | Min | Max |
| --- | ---: | ---: | ---: | ---: |
| neue Datei (Tab lädt und wird gezeichnet) | 18.1 | 30.8 | 16.0 | 48.7 |
| schon offene Datei (Tab wird gezeigt) | 5.5 | 9.7 | 2.3 | 9.7 |

Ziel „Datei öffnen bei laufender Instanz < 50 ms“ (neue Datei): Median 18.1 ms – erreicht; p95 30.8 ms – erreicht.

<details><summary>Rohdaten (ms je Lauf)</summary>

- neue Datei (Tab lädt und wird gezeichnet): 21.3, 16.0, 22.3, 26.5, 28.6, 30.8, 26.5, 24.5, 24.4, 48.7, 17.1, 17.0, 17.1, 17.1, 17.0, 18.2, 18.1, 17.1, 17.0, 17.0
- schon offene Datei (Tab wird gezeigt): 2.3, 5.4, 5.5, 5.4, 5.5, 5.4, 5.5, 5.4, 5.5, 5.5, 5.5, 5.5, 5.5, 6.6, 7.6, 7.6, 8.6, 9.7, 9.7, 6.5

</details>
