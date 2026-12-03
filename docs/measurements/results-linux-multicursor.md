# Mehrfachcursor im Kern: linux

Erzeugt mit `cargo test --release -p strax-core --test multi_cursor -- --ignored --nocapture` (Test `typing_at_ten_thousand_cursors_is_fast` in `crates/strax-core/tests/multi_cursor.rs`).

| Angabe | Wert |
| --- | --- |
| Datum | 2026-12-03 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor |
| Text | 10 000 Zeilen `item <n> = value;`, 248 890 Zeichen |
| Ablauf | Cursor auf `item`, Strg+Umschalt+L (10 000 Auswahlen), dann ein `x` tippen; 21 Läufe |

| Schritt | Median | Maximum |
| --- | ---: | ---: |
| ein Zeichen an 10 000 Cursorn tippen (Kern, ohne Zeichnen) | 6,2 ms | 8,4 ms |
| alle Vorkommen auswählen (ein Lauf) | 2,0 ms | – |

Verlauf (je drei Aufrufe, Median des mittleren):

| Stand | Tippen, Median |
| --- | ---: |
| M3, Tippen ohne Regeln | 4,2 ms |
| nach M4 (automatisches Schließen, Commit 4f7a225): Kontext für jeden Cursor bei jedem Zeichen | 9,8 ms |
| M5 ohne Gegenmaßnahme: Zeilenende-Zählung bei jeder Änderung | 11,7 ms |
| M5 mit schnellem Pfad: Kontext nur für Zeichen, auf die eine Regel reagiert; Zählung nur, wenn CR/LF betroffen sein können; Änderungen ohne HashMap zusammengeführt | 6,2 ms |

Gemessen ist nur der Kern: Text ändern, Undo-Schritt anlegen, Auswahlen neu berechnen. Das Ziel „unter 16 ms bis zum Bild im Software-Renderer“ prüft M11 mit dem Editor-Widget.
