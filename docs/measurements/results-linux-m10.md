# M10 und M12 unter Linux: Start mit Menüband, Themes und eigener Schrift

Messungen zu M10 (Oberfläche nach `docs/DESIGN.md`) und M12 (Themes): Was kosten Kopfzeile, Menüband, Icons, Tabs und Statusleiste bis zum ersten Bild, und was kosten ein eigenes Theme und eine eigene Schrift? Gemessen am 3. Dezember 2026.

Einzelergebnisse mit Rohdaten:

- `results-linux-software-m10-vorher.md`: Stand vor der neuen Oberfläche (Commit 3517ff7)
- `results-linux-software-m10-ribbon.md`: M10/M12 (Commit 4d47460), Menüband offen, eingebautes Theme „dark“
- `results-linux-software-m10-ribbon-eingeklappt.md`: dasselbe Programm, Menüband eingeklappt
- `results-linux-software-m10-ohne-icons.md`: Vergleichsbau von Commit 403b539 ohne iced-Feature `canvas`; die Icons sind leere Flächen derselben Größe
- `results-linux-software-m10-eigenes-theme.md`: eigenes Theme mit `extends` (Commit 4d47460)
- `results-linux-software-m10-eigene-schrift.md`: Editorschrift aus dem System (Commit cbb3a57)
- `results-linux-software-m10-kalt-vorher.md`, `…-kalt-ribbon.md`, `…-kalt-ribbon-eingeklappt.md`: Kaltstart-Näherung

## Aufbau

- AMD Ryzen 7 5800X (8 Kerne, 16 Threads), Arch Linux, Kernel 7.3.6.
- Die Fenster öffnen sich auf einem virtuellen X-Server (Xvfb, `DISPLAY=:77`, 1600 × 1000, 24 Bit); `WAYLAND_DISPLAY` ist für die Messung entfernt. Renderer: Software (tiny-skia), wie unter Linux voreingestellt; eine GPU gibt es in Xvfb nicht. Im Software-Renderer zeichnet Strax seit Commit 403b539 keine Schatten, alle Messungen mit der neuen Oberfläche sind also ohne Schatten.
- `cargo xtask bench-startup --renderer software --runs 20 --no-build --label m10-<Variante>`, Datei `testdata/generated/utf8-100k.txt` (100 KB, 1475 Zeilen). Strax läuft mit eigenen Ordnern unter `target/bench-startup` (`STRAX_CONFIG_DIR`, `STRAX_DATA_DIR`); die Einstellungen und die Sitzung des Benutzers spielen keine Rolle.
- Die Varianten entstehen über `--before`, also vor jedem Lauf und außerhalb der Messung (der Befehl steht jeweils in der Ergebnisdatei):
  - **eingeklappt:** Die Sitzung bekommt `ribbon_collapsed = true`.
  - **eigenes Theme:** `settings.toml` enthält nur `theme = "eigen"`; `themes/eigen.toml` erweitert „dark“ und ändert fünf Werte (Inhalt unten).
  - **eigene Schrift:** `settings.toml` enthält nur `font_family = "DejaVu Sans Mono"` (eine Systemschrift).
  - **Kaltstart-Näherung:** `python3 -I docs/spike/evict-cache.py "$1" "$2"` wirft Programm, Datei, Schriften und Bibliotheken aus dem Seitencache (ohne Root-Rechte, siehe `docs/spike/MESSMETHODE.md`). Programm und Datei lagen dafür auf der Festplatte, nicht in einem tmpfs.
- Gemessen wurde nur, wenn der Rechner ruhig war (Lastmittel unter 1,5). Ein erster Durchgang der eigenen Schrift lief, während auf demselben Rechner übersetzt wurde (Prozessstart → `main` 6,3 statt 2,3 ms). Er wurde verworfen und in einer ruhigen Phase wiederholt, mit dem offenen Menüband als Bezug unmittelbar davor.

Theme-Datei der Messung:

```toml
extends = "dark"
name = "Eigen"

[ui]
accent = "#E0A040"
chrome = "#1E2026"

[editor]
background = "#1A1C21"
cursor = "#E0A040"

[syntax]
keyword = "#C792EA"
```

## Warmstart: Menüband, Icons, Theme

Median / p95 in ms, Arbeitsspeicher in MiB, je 20 Läufe:

| Messgröße | vor M10 | Menüband offen | eingeklappt | offen, ohne Icons | eigenes Theme |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart → `main` | 2,3 / 2,3 | 2,3 / 2,4 | 2,2 / 2,3 | 2,3 / 2,4 | 2,3 / 2,4 |
| `settings.toml` lesen | 0,1 / 0,1 | 0,1 / 0,1 | 0,1 / 0,1 | 0,1 / 0,1 | 0,1 / 0,1 |
| Datei geladen (eigener Thread) | 3,0 / 3,1 | 3,1 / 3,2 | 3,0 / 3,1 | 3,0 / 3,2 | 3,1 / 3,2 |
| erstes Neuzeichnen | 14,4 / 14,9 | 14,8 / 15,2 | 14,6 / 14,8 | 14,8 / 15,2 | 14,8 / 15,3 |
| erster Frame mit Text gezeichnet | 16,1 / 16,6 | 16,1 / 16,5 | 16,0 / 16,2 | 16,1 / 16,4 | 16,1 / 16,6 |
| **editierbar** (erster Frame mit Text präsentiert) | **25,0 / 25,5** | **28,9 / 29,5** | **26,6 / 26,9** | **27,9 / 28,3** | **29,1 / 29,9** |
| Arbeitsspeicher (RSS) | 21,2 / 21,4 | 21,9 / 22,0 | 21,8 / 21,9 | 21,8 / 21,9 | 21,9 / 22,1 |

- **Menüband:** offen 28,9 ms, eingeklappt 26,6 ms, also **2,3 ms** für das Menüband im ersten Bild. Die Läufe überlappen nicht (offen 28,7–30,9 ms, eingeklappt 26,3–27,1 ms). Die Schwelle aus `docs/DESIGN.md` (mehr als 5 ms: nach dem ersten Bild nachzeichnen) ist nicht erreicht; das Menüband bleibt im ersten Bild.
- **Icons:** Ohne `canvas` (Icons als leere Fläche) liegt das offene Menüband bei 27,9 ms; die Vektor-Icons kosten also etwa **1,0 ms**. Im ersten Bild stehen die Icons des sichtbaren Reiters und die der Kopfzeile und der Tab-Leiste.
- **Die ganze neue Oberfläche** (Kopfzeile, Menüband, Tab-Pillen, Statusleiste mit Feldern) kostet gegenüber dem Stand davor 3,9 ms, eingeklappt 1,6 ms.
- **Wo die Zeit liegt:** Bis „erster Frame mit Text gezeichnet“ sind alle Varianten gleich (16,0–16,1 ms). Die Mehrkosten entstehen danach, zwischen dem Zeichnen und dem Präsentieren des Frames, vermutlich beim Rastern im Software-Renderer; weiter aufgeteilt ist das nicht.
- **Eigenes Theme:** 29,1 ms gegen 28,9 ms mit dem eingebauten Theme, +0,2 ms im Median; die Bereiche überlappen (28,6–34,9 gegen 28,7–30,9 ms). Das Lesen der einen Datei samt `extends` liegt damit im Rauschen der Messung. Die Dateibeobachtung des Ordners `themes` startet erst nach dem ersten Bild.

## Kaltstart-Näherung: mit und ohne Menüband

Median / p95 in ms, je 20 Läufe, vor jedem Lauf Seitencache geleert:

| Messgröße | vor M10 | Menüband offen | eingeklappt |
| --- | ---: | ---: | ---: |
| Prozessstart → `main` | 16,6 / 16,8 | 16,6 / 16,8 | 16,2 / 16,3 |
| erster Frame mit Text gezeichnet | 31,4 / 31,8 | 32,0 / 32,2 | 31,8 / 32,1 |
| **editierbar** | **40,4 / 40,7** | **44,6 / 44,9** | **42,5 / 42,9** |
| Arbeitsspeicher (RSS) | 21,3 / 21,4 | 22,2 / 22,3 | 22,0 / 22,2 |

Das Menüband kostet kalt **2,1 ms**, die ganze neue Oberfläche 4,2 ms. Ziel „Kaltstart bis editierbar < 150 ms“: erreicht, auch im p95. Der Arbeitsspeicher ist zwischen den Tabellen nicht vergleichbar: Bei den Warmstarts lag das Programm in einem tmpfs, bei den Kaltstarts auf der Festplatte, und das Betriebssystem blendet je nachdem unterschiedlich viele Seiten des Programms ein.

## Eigene Schrift

Strax liest die Systemschriften erst nach dem ersten Bild (Patch von iced_graphics, siehe `docs/DEPENDENCIES.md`). Eine eigene Editorschrift aus dem System ist vor dem ersten Bild deshalb noch nicht bekannt. Seit Commit cbb3a57 zeichnet Strax das erste Bild mit der mitgelieferten JetBrains Mono und wechselt zur eingestellten Schrift, sobald die Systemschriften gelesen sind. Gibt es die Schrift nicht, bleibt JetBrains Mono und ein Dialog sagt es einmal.

Median / p95 in ms, je 20 Läufe, unmittelbar nacheinander gemessen (Programm cbb3a57, diesmal von der Festplatte gestartet; der Arbeitsspeicher ist deshalb nicht mit der ersten Tabelle vergleichbar):

| Messgröße | mitgelieferte Schrift | `font_family = "DejaVu Sans Mono"` |
| --- | ---: | ---: |
| erster Frame mit Text gezeichnet | 16,0 / 16,8 | 15,8 / 16,5 |
| **editierbar** | **28,4 / 29,4** | **28,4 / 28,9** |
| Arbeitsspeicher (RSS) | 24,6 / 24,8 | 24,5 / 24,9 |

Vor dem ersten Bild kostet die eigene Schrift also nichts; sie wird dort noch gar nicht geladen. Sichtbar wird sie, sobald die Systemschriften gelesen sind. Das dauert laut `strax --verbose` warm 20,0 ms im Median (10 Starts, 19,8–20,6 ms) und nach geleertem Seitencache 383 ms (ein Start direkt nach den Kaltstart-Messungen; der Spike maß 381 ms). Danach formt der Editor den sichtbaren Text neu. Der Wechsel kommt also warm etwa 20 ms nach dem ersten Bild, kalt nach knapp 0,4 s.

Das Konzept sieht vor, nur die eingestellte Familie vor dem ersten Bild zu laden. Dafür müsste Strax die Datei der Familie finden, ohne alle Systemschriften zu lesen (fontconfig unter Linux, Registry unter Windows, CoreText unter macOS). Das ist nicht gebaut. Bis dahin wartet das erste Bild nie auf eine Schrift, zeigt aber kurz die mitgelieferte.

Der verworfene erste Durchgang lief noch mit dem Stand vor cbb3a57. Dort fand cosmic-text die Familie im ersten Bild nicht und zeichnete eine Ersatzschrift, die nicht dicktengleich sein muss; deshalb zeichnet Strax seitdem bis zum Wechsel die mitgelieferte JetBrains Mono.

## Programmgröße

14 332 488 → 14 674 152 Bytes (+341 664, +2,4 %), Linux x86_64, Release, Commit cbb3a57 gegen 3517ff7. Davon sind 81 136 Bytes iced's `canvas` mit lyon für die Icons (Vergleichsbau ohne `canvas` aus demselben Stand 403b539: 14 590 408 gegen 14 671 544 Bytes). Ziel „Programmgröße < 30 MB“: erreicht.

## Nach dem Zusammenführen mit M11

Am selben Tag wurde main (Commit 19a16db: Editor-Widget, Suchleiste, Zoom, Syntax-Thread, WebAssembly-Grammatiken) mit M10/M12 zusammengeführt und die Knöpfe von M11 angeschlossen. Die Messung ist mit derselben Methode wiederholt (`cargo xtask bench-startup --renderer software --runs 20 --no-build --label m10-merge-<Variante>`, Xvfb `:77`, dieselbe Datei, Lastmittel unter 1,5 vor jeder Variante). Anders als oben lagen diesmal alle Programme auf der Festplatte, auch bei den Warmstarts. Der Stand vor M10 ist neu gemessen, weil der Rechner sich seit dem ersten Durchgang anders verhält; nur Zahlen aus demselben Durchgang werden verglichen. Neu dazu kommt main ohne die neue Oberfläche, so lässt sich die Oberfläche von M11 trennen.

Einzelergebnisse: `results-linux-software-m10-merge-<Variante>.md` mit den Varianten `vorher` (3517ff7), `main` (19a16db), `ribbon` und `ribbon-eingeklappt` (7781c54, zusammengeführt), jeweils auch als `kalt-…`.

Warmstart, Median / p95 in ms, Arbeitsspeicher in MiB, je 20 Läufe:

| Messgröße | vor M10 | main (M11, alte Leiste) | zusammengeführt, Menüband offen | eingeklappt |
| --- | ---: | ---: | ---: | ---: |
| Prozessstart → `main` | 1,5 / 1,7 | 1,7 / 1,7 | 1,7 / 1,9 | 1,7 / 1,7 |
| Datei geladen (eigener Thread) | 2,3 / 2,5 | 2,4 / 2,5 | 2,4 / 2,7 | 2,4 / 2,5 |
| erstes Neuzeichnen | 13,0 / 13,5 | 13,2 / 13,6 | 13,7 / 14,0 | 13,4 / 13,9 |
| erster Frame mit Text gezeichnet | 14,7 / 15,1 | 14,9 / 15,3 | 15,1 / 15,4 | 14,8 / 15,3 |
| **editierbar** | **23,8 / 24,2** | **24,0 / 24,5** | **27,8 / 28,2** | **25,4 / 26,0** |
| Arbeitsspeicher (RSS) | 21,2 / 21,5 | 22,6 / 22,8 | 23,2 / 23,4 | 23,0 / 23,2 |

Kaltstart-Näherung (Seitencache vor jedem Lauf geleert), Median / p95 in ms, je 20 Läufe:

| Messgröße | vor M10 | main | zusammengeführt, offen | eingeklappt |
| --- | ---: | ---: | ---: | ---: |
| Prozessstart → `main` | 16,4 / 16,5 | 19,5 / 19,6 | 19,5 / 19,8 | 19,1 / 19,4 |
| erster Frame mit Text gezeichnet | 30,8 / 31,0 | 35,5 / 35,8 | 35,6 / 36,0 | 35,1 / 36,2 |
| **editierbar** | **39,8 / 40,1** | **44,5 / 45,1** | **48,3 / 48,9** | **45,9 / 46,9** |
| Arbeitsspeicher (RSS) | 21,2 / 21,4 | 22,5 / 22,6 | 23,2 / 23,4 | 22,9 / 23,1 |

- **Die neue Oberfläche** kostet nach dem Zusammenführen gegenüber main 3,8 ms warm und 3,8 ms kalt (vorher gemessen: 3,9 und 4,2 ms). Warm überlappen die Läufe nicht (27,4–28,2 gegen 23,6–24,5 ms), ausgenommen der jeweils erste Lauf jeder Variante, der direkt nach dem Kopieren des Programms 37–45 ms braucht. Kalt streuen einzelne Läufe nach unten (das Leeren des Seitencaches greift nicht immer ganz), die Mediane liegen aber so weit auseinander wie warm.
- **Das Menüband allein** (offen gegen eingeklappt) kostet 2,4 ms warm und 2,4 ms kalt, wie im ersten Durchgang (2,3 und 2,1 ms). Die Schwelle aus `docs/DESIGN.md` (über 5 ms: nach dem ersten Bild nachzeichnen) ist weiter nicht erreicht; das Menüband bleibt im ersten Bild.
- **M11 selbst** (main gegen vor M10) kostet warm 0,2 ms und kalt 4,7 ms. Der kalte Unterschied liegt schon vor `main` (16,4 → 19,5 ms): Das Programm ist mit wasmtime für die Grammatiken größer (14,3 → 21,6 MB), und mehr davon muss von der Platte gelesen werden.
- **Wo die Zeit liegt:** Wie oben sind die Varianten bis „erster Frame mit Text gezeichnet“ fast gleich (14,8–15,1 ms warm). Die Mehrkosten der Oberfläche entstehen danach, zwischen Zeichnen und Präsentieren.
- Ziel „Kaltstart bis editierbar < 150 ms“: erreicht, 48,9 ms im p95.

Programmgröße: 21 593 072 Bytes (main, 19a16db) → 21 925 424 Bytes (zusammengeführt, 7781c54), +332 352 Bytes (+1,5 %) für M10/M12. Das Programm liegt damit unter dem Ziel „< 30 MB“. Über dem bis 5. Dezember 2026 geltenden Ziel „< 20 MB“ lag es wegen der Syntax (siehe `GOAL.md`, M7), nicht wegen der Oberfläche.

## Was nur Tim prüfen kann

Die Zahlen stammen aus Xvfb ohne Compositor und ohne GPU. Unter Windows (DirectX 12) und auf dem echten Desktop fehlen Messungen; dort `cargo xtask bench-startup --runs 20` einmal so und einmal mit eingeklapptem Menüband laufen lassen. Für das eingeklappte Menüband braucht `--before` einen Befehl, der `target\bench-startup\data\session.toml` mit `version = 1` und `ribbon_collapsed = true` schreibt (unter Windows läuft er über `cmd /C`). Mit der GPU zeichnet Strax auch die Schatten, die im Software-Renderer vorerst fehlen (`docs/DESIGN.md`, „Bewegung und Remote-Modus“); ob sie messbar kosten, zeigt erst diese Messung.
