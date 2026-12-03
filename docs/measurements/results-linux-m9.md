# M9 unter Linux: Start, Sitzung mit 50 Tabs, zweiter Start

Zusammenfassung der Messungen zu M9 (Tabs, mehrere Fenster, Sitzung, eine Instanz, Wiederherstellung) und dem App-Teil von M2 (Einstellungen live). Programm: Commit 6534db4; Messwerkzeug: Commit 9634574. Gemessen am 3. Dezember 2026.

Einzelergebnisse mit Rohdaten:

- `results-linux-software-m9-vorher.md`: Stand vor M9 (Commit a600b22)
- `results-linux-software-m9-nachher.md`: M9, eine Datei
- `results-linux-software-tabs50-m9.md`: M9, wiederhergestellte Sitzung mit 50 Tabs
- `results-linux-single-instance.md`: zweiter Start bei laufender Instanz

## Aufbau

- AMD Ryzen 7 5800X (8 Kerne, 16 Threads), Arch Linux, Kernel 7.3.6.
- Die Fenster öffnen sich auf einem virtuellen X-Server (Xvfb, `DISPLAY=:77`, 1600 × 1000, 24 Bit); `WAYLAND_DISPLAY` ist für die Messung entfernt. Renderer: Software (tiny-skia).
- Strax läuft mit eigenen Ordnern unter `target/` (`STRAX_CONFIG_DIR`, `STRAX_DATA_DIR`): `settings.toml` ist die unveränderte Vorlage, der Datenordner ist anfangs leer. Die Einstellungen und die Sitzung des Benutzers spielen keine Rolle, und kein Messlauf übergibt seine Datei an ein laufendes Strax.
- Warmstarts: Programm und Dateien liegen im Dateicache. Einen Kaltstart misst `cargo xtask bench-startup` nur mit geleertem Cache, und das braucht Root-Rechte (`/proc/sys/vm/drop_caches`). Er wurde deshalb nicht neu gemessen; der letzte Kaltstart steht in `results-linux-software-cold.md` (Stand vor M9).
- Gemessen wurde erst, als der Rechner ruhig war (Lastmittel unter 1,5). Ein erster Durchgang lief, während andere Programme übersetzt wurden (Lastmittel 19). Er ergab Ausreißer bis 356 ms schon beim Prozessstart und wurde verworfen.

## Start mit einer Datei

`cargo xtask bench-startup --renderer software --runs 10 --no-build --label …`, Datei `testdata/generated/utf8-100k.txt` (100 KB, 1475 Zeilen). Median / p95 in ms, Arbeitsspeicher in MiB:

| Messgröße | vor M9 | M9, eine Datei | M9, Sitzung mit 50 Tabs |
| --- | ---: | ---: | ---: |
| Prozessstart → `main` | 1,5 / 1,6 | 1,6 / 1,6 | 1,7 / 1,8 |
| `settings.toml` lesen | – | 0,1 / 0,1 | 0,1 / 0,1 |
| Sitzung lesen | – | 0,0 / 0,0 | 0,1 / 0,1 |
| Datei geladen (eigener Thread) | 2,0 / 2,1 | 2,4 / 2,4 | 2,6 / 2,7 |
| erster Frame mit Text gezeichnet | 17,6 / 18,1 | 14,6 / 24,7 | 15,7 / 16,0 |
| **editierbar** (erster Frame mit Text präsentiert) | **61,4 / 61,7** | **23,6 / 33,8** | **25,8 / 26,4** |
| Arbeitsspeicher (RSS) | 22,5 / 22,8 | 21,1 / 21,2 | 21,7 / 21,9 |

Ziel „Kaltstart bis editierbar < 150 ms“ (hier warm gemessen): in allen drei Fällen erreicht, auch p95. Ziel „RAM im Leerlauf < 60 MB“: erreicht.

Was M9 vor dem ersten Frame tut: `settings.toml` und die Sitzung lesen (zusammen 0,1–0,2 ms) und für jedes Fenster nur den aktiven Tab laden, im selben Hintergrund-Thread wie die Schriften. Erst nach dem ersten Frame starten der Schreiber für Sitzung und Wiederherstellungskopien, der Server für die eine Instanz und die Dateibeobachtung (notify). Die Dialoge (rfd) laden ihre Bibliothek erst, wenn ein Dialog aufgeht.

**Sitzung mit 50 Tabs:** `--session-tabs 50` schreibt eine Sitzung mit einem Fenster und 49 Tabs; die gemessene Datei kommt über die Befehlszeile als 50. Tab dazu und ist aktiv. Geladen wird nur dieser Tab (die Ladezeit der Datei bleibt bei 2,6 ms). Gegenüber einer einzelnen Datei kostet die Sitzung 2,2 ms im Median: 0,1 ms davon für das Lesen der Sitzung; der Rest ist nicht weiter aufgeteilt. Im ersten Frame stehen bereits alle 50 Beschriftungen der Tab-Leiste.

**Erster Frame früher als vor M9:** Der Frame mit Text wird mit M9 nach 23,6 ms präsentiert statt nach 61,4 ms. Gemessen wird in beiden Ständen gleich: präsentiert ist der Frame, sobald iced das nächste Neuzeichnen liefert (`docs/spike/MESSMETHODE.md`). Das Zeichnen selbst dauert etwa gleich lang (erster Frame gezeichnet: 17,6 bzw. 14,6 ms). Vor M9 lagen zwischen Zeichnen und dem nächsten Neuzeichnen in jedem Lauf gleichmäßig etwa 44 ms, mit M9 sind es etwa 9 ms. Die Ursache ist nicht untersucht. Die auffälligste Änderung an dieser Stelle: Strax läuft jetzt als `iced::daemon` und öffnet seine Fenster selbst (`window::open`) statt über `iced::application`. Deshalb ist auch `t_window_ms` nicht mehr vergleichbar: Das Ergebnis von `window::open` kommt erst nach dem ersten Frame an.

## Zweiter Start bei laufender Instanz

`cargo xtask bench-single-instance --runs 20 --no-build`. Gemessen wird die Laufzeit des zweiten Prozesses `strax <Datei>` vom Start bis zum Ende. Er übergibt den Pfad über 127.0.0.1 (Token aus der Instanzdatei mit Rechten 0600) und endet erst, wenn die laufende Instanz meldet, dass der Frame mit dem Tab präsentiert ist. Die Zeit reicht also vom Prozessstart bis zum sichtbaren Tab. Millisekunden:

| Reihe | Median | p95 | Min | Max |
| --- | ---: | ---: | ---: | ---: |
| neue Datei (Tab wird geladen und gezeichnet) | 18,1 | 30,8 | 16,0 | 48,7 |
| schon offene Datei (vorhandener Tab wird gezeigt) | 5,5 | 9,7 | 2,3 | 9,7 |

Ziel „Datei öffnen bei laufender Instanz < 50 ms“: erreicht (Median 18,1 ms, p95 30,8 ms). Der langsamste von 20 Läufen lag mit 48,7 ms knapp darunter. In der zweiten Reihe hat die Instanz durchgehend 21 Tabs; trotzdem liegen die ersten 13 Läufe bei 2,3–5,5 ms und die letzten sieben bei 6,5–9,7 ms. Die Ursache ist nicht untersucht, das Ziel bleibt weit entfernt.

## Programmgröße

13 410 776 → 14 295 336 Bytes (+884 560, +6,6 %), Linux x86_64, Release. Davon notify 288 856 und rfd 126 696 Bytes (Einzelheiten in `docs/DEPENDENCIES.md`). Ziel „Programmgröße < 20 MB“: erreicht.

## Was nur Tim prüfen kann

Die Zahlen stammen aus Xvfb ohne Compositor und ohne GPU. Unter Windows (DirectX 12) und auf dem echten Desktop fehlen Messungen; dort zuerst `cargo xtask bench-startup --renderer software --runs 10` und `cargo xtask bench-single-instance --runs 20` laufen lassen.
