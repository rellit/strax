# Automatisches Schließen: Latenz je Tastendruck (linux)

Erzeugt mit `cargo test --release -p strax-core --test auto_close -- --ignored --nocapture` (Test `a_key_press_with_rules_stays_fast_in_100_kb_html` in `crates/strax-core/tests/auto_close.rs`).

| Angabe | Wert |
| --- | --- |
| Datum | 2026-12-03 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor |
| Datei | 100 KB HTML (sich wiederholende `div`/`span`/`a`-Blöcke), Cursor in der Mitte |
| Methode | Je Fall 21 Läufe, je ein Tastendruck über `Document::apply`; Zeit nur für den Kern (Kontext ermitteln, Regeln auswerten, Text ändern), ohne Zeichnen |

| Fall | Median | Maximum |
| --- | ---: | ---: |
| Buchstabe im Text (`<p>a</p>`) | 0,64 / 0,66 ms | 3,7 / 4,9 ms |
| Buchstabe im Tag-Namen, verknüpftes Umbenennen (`<spxan>` … `</spxan>`) | 2,16 / 5,07 ms | 3,0 / 6,6 ms |
| `>` schließt ein Tag (`<li>` → `</li>`) | 0,64 / 0,66 ms | 1,1 / 4,1 ms |

Zwei Läufe direkt nacheinander; während beider liefen auf dem Rechner zwei Rust-Builds im Hintergrund (tree-sitter-Grammatiken), daher die Streuung. Ausgabe des zweiten Laufs:

```text
text: median 663.863µs, max 4.924516ms (102420 bytes)
tag name (linked): median 5.070407ms, max 6.557985ms (102416 bytes)
closing tag: median 659.193µs, max 4.113401ms (102413 bytes)
```

Ziel „unter 8 ms (GPU), unter 16 ms (Software) bis zum Bild“: Der Kern verbraucht davon im ungünstigsten Fall (verknüpftes Umbenennen, unter Last) 5,1 ms im Median, sonst unter 1 ms. Der Kontext kommt bis zur Anbindung von tree-sitter aus einer Abtastung von höchstens 64 KB vor dem Cursor (`context.rs`, `markup.rs`).
