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
| ein Zeichen an 10 000 Cursorn tippen (Kern, ohne Zeichnen) | 4,2 ms | 5,2 ms |
| alle Vorkommen auswählen (ein Lauf) | 1,8 ms | – |

Gemessen ist nur der Kern: Text ändern, Undo-Schritt anlegen, Auswahlen neu berechnen. Das Ziel „unter 16 ms bis zum Bild im Software-Renderer“ prüft M11 mit dem Editor-Widget.
