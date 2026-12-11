# Drucken: Zeit und Größe des PDFs (linux)

Gemessen am 11. Dezember 2026 mit `crates/strax-app/examples/print_bench.rs` (Release), je drei Läufe; die Werte schwanken um weniger als 3 %, angegeben ist der mittlere. „Spans“ ist Parsen und Hervorheben aller Zeilen mit den WebAssembly-Grammatiken aus `target/grammars`; in Strax ist der Baum dann schon da, und es bleibt nur das Hervorheben. „PDF“ ist Umbrechen, Setzen und Schreiben in den Speicher.

| Angabe | Wert |
| --- | --- |
| System | Arch Linux, Kernel 7.3.7, AMD Ryzen 7 5800X (16 Threads) |
| Programm | Release-Build nach Commit 323b908 mit dem Druckmodul |
| Papier | A4, 64 Zeilen je Seite |

| Datei | Zeilen | Bytes | Spans | PDF | Seiten | PDF-Größe |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `crates/strax-core/src/syntax/definitions.rs` (Rust) | 222 | 7 963 | 38,8 ms | 1,2 ms | 4 | 646 165 |
| `crates/strax-app/src/app/*.rs` hintereinander (Rust) | 19 326 | 689 655 | 230 ms | 94 ms | 308 | 8 744 362 |
| `testdata/generated/log-100k.log` (ohne Grammatik) | 996 | 102 433 | – | 6,5 ms | 28 | 822 197 |
| `testdata/generated/long-line-1mb.txt` (eine Zeile) | 2 | 1 048 577 | – | 49,5 ms | 191 | 4 894 776 |

Aufruf:

```bash
cargo xtask build-grammars
cargo build --release -p strax-app --example print_bench
target/release/examples/print_bench DATEI AUSGABE.pdf
```

Geprüft mit `qpdf --check` (keine Fehler), `pdfinfo` (A4, Titel, Seitenzahl), `pdftotext -layout` (Text samt Umlauten und Typografie kommt über `ToUnicode` zurück, Zeilennummern und Umbruch an Leerzeichen stimmen) und `pdftoppm` (Farben, Kursiv der Kommentare, Kopf mit Linie).

## Was diese Messung nicht zeigt

- Wie das PDF in den Programmen unter Windows und macOS aussieht und gedruckt wird: Prüfschritt 27 in `docs/DESIGN.md`.
- Die Größe: Die Schrift wird ganz eingebettet (je Schnitt etwa 275 KB) und nichts komprimiert. Für den Druck spielt das keine Rolle; für weitergegebene PDFs wäre Komprimieren der nächste Schritt.
