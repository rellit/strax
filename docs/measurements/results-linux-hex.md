# Hex-Ansicht als Extension (M18)

Gemessen am 5. Dezember 2026 auf Ubuntu 24.04.5 LTS (Kernel 6.18.44), Intel Xeon @ 2,10 GHz, 4 Threads, Rust 1.100.1, Release-Profil des Workspace. Die Hex-Extension aus `cargo xtask build-extensions` (16 328 Bytes), die Datei `testdata/generated/log-100mb.log` (104 857 644 Bytes, 6 553 603 Hex-Zeilen) aus `cargo xtask gen-testdata`, im Dateicache.

Erzeugt mit:

```sh
STRAX_EXTENSIONS=$PWD/target/extensions cargo run --release -p strax-core \
    --example extension_bench -- testdata/generated/log-100mb.log
```

Das Beispiel ruft den Extension-Host direkt auf, so wie es der Extension-Thread der Oberfläche tut; Zeichnen ist nicht enthalten.

## Erstes Öffnen

| Schritt | Zeit |
| --- | ---: |
| Extensions suchen (`find_extensions`) | 0,067 ms |
| Laufzeit anlegen (`Runtime::new`) | 0,175 ms |
| Modul übersetzen (Winch) | 7,581 ms |
| Ansicht öffnen und Zeilen zählen | 0,071 ms |
| erster Bildschirm (60 Zeilen) | 0,153 ms |

Ein zweiter Lauf ergab 6,979 ms fürs Übersetzen und 0,176 ms für den ersten Bildschirm. Die Datei wird dabei nicht gelesen: Die Zahl der Zeilen folgt aus der Länge, der Bildschirm liest 960 Bytes.

## Scrollen

| 500 Bildschirme à 60 Zeilen | Median | p95 | Max |
| --- | ---: | ---: | ---: |
| springen (zufällige Stelle, wie Ziehen am Rollbalken) | 0,120 ms | 0,219 ms | 0,261 ms |
| scrollen (3 Zeilen weiter, wie ein Schritt des Mausrads) | 0,117 ms | 0,150 ms | 0,221 ms |

Ein Bildschirm kostet gleich viel, ob er am Anfang oder am Ende der 100-MB-Datei liegt: Die Extension liest über `strax.read` nur die Bytes der verlangten Zeilen.

## In der Oberfläche

Release-Programm (`cargo build --release -p strax-app`, 23 221 888 Bytes) auf Xvfb mit dem Software-Renderer, gestartet mit `--verbose` und der 100-MB-Datei, eigene leere Konfigurations- und Datenordner. Die Extensions findet das Programm in `target/extensions`. Ansicht › Anzeigen › Hex per Mausklick; die Zeit schreibt der Extension-Thread ins Protokoll („hex view opened: … in … ms“). Sie reicht von der Anfrage bis zur geöffneten Ansicht: Extensions suchen, Laufzeit anlegen, Modul übersetzen, Datei öffnen, Zeilen zählen.

| Start | erstes Öffnen | zweites Öffnen (Hex aus und wieder an) |
| --- | ---: | ---: |
| 1 | 8,6 ms | 0,1 ms |
| 2 | 7,6 ms | – |
| 3 | 8,5 ms | – |

Ab dem zweiten Öffnen ist das Modul übersetzt. Die Oberfläche wartet in keinem Fall: Bis die Antwort da ist, zeigt der Kopf „Opening …“.

## Rechenbudget

Eine Endlosschleife (`(loop $forever (br $forever))`) läuft 238,6 ms, bis das Budget eines Aufrufs (100 000 000 Einheiten) sie stoppt. So lange wartet höchstens die nächste Anfrage an den Extension-Thread; die Oberfläche wartet nie.
