# Zeilenenden und Zeichensatz im Kern: linux

| Angabe | Wert |
| --- | --- |
| Datum | 2026-12-03 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor |
| Rust | 1.100.1, Release-Profil des Workspace |

## Zeilenenden der 100-MB-Datei umwandeln

Erzeugt mit `cargo test --release -p strax-core --test line_endings -- --ignored --nocapture` (Test `converting_a_100_mb_file_takes_under_a_second`), dreimal aufgerufen. Die Datei ist die Log-Datei aus `strax_testdata::write_log` (100 MiB, 1 023 828 Zeilen, LF). Gemessen wird `Command::ConvertLineEndings` im Kern: neuen Text in einem Durchgang aufbauen, Rope daraus bauen, Cursor auf gleiche Zeile und Spalte setzen, Undo-Schritt anlegen.

| Schritt | Zeiten (drei Aufrufe) | Ziel |
| --- | --- | --- |
| LF → CRLF | 177,4 / 178,1 / 177,3 ms | unter 1 s, erfüllt |
| CRLF → LF | 186,8 / 187,8 / 186,3 ms | unter 1 s, erfüllt |
| LF → CRLF (zweites Mal) | 174,3 / 174,6 / 186,6 ms | unter 1 s, erfüllt |
| Undo der Umwandlung | 0,8 / 1,0 / 1,0 µs | – |

Undo kostet fast nichts, weil der Undo-Schritt die alte Rope behält und nur zurücktauscht. Der Preis: Solange der Schritt in der Undo-Liste steht, liegen beide Fassungen im Speicher, bei 100 MB also etwa 200 MB Text.

## Zeichensatz raten

Erzeugt mit `cargo test --release -p strax-core --test encodings -- --ignored --nocapture` (Test `guessing_the_encoding_of_a_large_legacy_file_is_fast`), dreimal aufgerufen, je 21 Läufe. Gemessen wird `strax_core::detect` auf deutschem Text in Windows-1252: BOM-Prüfung, Binärprüfung, UTF-8-Prüfung (scheitert früh) und chardetng über höchstens das erste MiB.

| Dateigröße | Median (drei Aufrufe) |
| --- | --- |
| 100 KB | 3,47 / 3,47 / 3,48 ms |
| 4 MiB | 35,5 / 35,4 / 35,4 ms |

UTF-8-Dateien und Dateien mit BOM erreichen chardetng nie und zahlen nichts. Bei Altzeichensätzen wächst der Aufwand bis 1 MiB mit der Größe und bleibt danach gleich.
