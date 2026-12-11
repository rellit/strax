# Syntaxhervorhebung (M7): Parsezeiten, Speicher, Programmgröße – Linux

Messungen zum Syntax-Kern in `crates/strax-core/src/syntax/` (tree-sitter 0.27.2 mit 20 Grammatiken, ohne Oberfläche).

**Stand:** Die Grammatiken werden inzwischen nicht mehr ins Programm gelinkt, sondern als WebAssembly zur Laufzeit geladen (Abschnitt „WebAssembly-Grammatiken“ am Ende). Die Abschnitte davor messen die gelinkten, nativen Grammatiken; sie bleiben als Vergleich und als Begründung für Größengrenze und Wechsel stehen.

| Angabe | Wert |
| --- | --- |
| Datum | 2026-12-03 |
| System | Arch Linux, Kernel 7.3.6-arch1-1 |
| Prozessor | AMD Ryzen 7 5800X 8-Core Processor, 16 Threads, 32 GB RAM |
| Rust | 1.100.1, Release-Profil des Workspace (`lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`) |
| Grundlage | Commit 4bd3e58 plus Syntax-Kern (Branch `worktree-agent-aca29e0716a2f2d56`) |

## Messmethode

Zeiten:

```text
cargo build --release -p strax-core --example syntax_bench
./target/release/examples/syntax_bench
```

- **Beispieltexte:** je Sprache ein kurzer, typischer Ausschnitt (Funktionen, Strings, Kommentare, bei HTML mit `<script>` und `<style>`, bei Markdown mit Codeblöcken und Hervorhebungen, bei PHP mit HTML drumherum), mit laufender Nummer so oft wiederholt, wie in 100 KB, 1 MB (1 048 576 Bytes) oder 10 MB passt. Die Texte stehen in `crates/strax-core/examples/syntax_bench.rs`.
- **erstes Öffnen:** `Syntax::new`, `parse` und Hervorheben der ersten 60 Zeilen in einem frischen Prozess, also einschließlich Übersetzen der Abfragen (Highlights, Injections) der Sprache und eingebetteter Sprachen. Median aus 5 Prozessen.
- **Parsen:** vollständiges Parsen mit `Syntax::parse` samt eingebetteter Sprachen; Abfragen schon übersetzt. Median aus 11 Läufen (1 MB: 5).
- **neu Parsen nach 1 Zeichen:** ein Zeichen in der Mitte der Datei einfügen bzw. wieder löschen (abwechselnd, in einem Kommentar oder String), `Syntax::edit` und `Syntax::parse` inkrementell. Median aus 21 Läufen.
- **60 Zeilen hervorheben:** `highlight_lines` für 60 Zeilen ab der Dateimitte. Median aus 21 Läufen.
- **10 MB und Speicher:** oberhalb von `Syntax::MAX_BYTES` parst `Syntax` nicht; gemessen wird deshalb direkt mit der Grammatik des Dokuments, ohne eingebettete Sprachen. Speicher ist der Zuwachs des Resident Set (`VmRSS`) während der Baum lebt, in einem eigenen Kindprozess je Messung.

Programmgröße:

```text
cargo build --release -p strax-core --example syntax_size --example syntax_size_baseline
wc -c target/release/examples/syntax_size target/release/examples/syntax_size_baseline
```

`syntax_size` parst und hebt in jeder Sprache eine Zeile hervor, damit alle Grammatiken und Abfragen gelinkt werden; `syntax_size_baseline` macht dieselbe Schleife ohne Syntax. Die Differenz ist, was tree-sitter samt Grammatiken kostet. Die Aufteilung nach Grammatik ist Text plus Daten (`size`) der statischen Bibliotheken, die die Build-Skripte der Grammatik-Crates erzeugen (`target/release/build/tree-sitter-*/out/*.a`).

## 100 KB je Sprache

| Sprache | Bytes | Zeilen | erstes Öffnen (ms) | Parsen (ms) | neu Parsen nach 1 Zeichen (ms) | 60 Zeilen hervorheben (ms) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Shell | 102330 | 3895 | 27.24 | 20.60 | 1.39 | 0.12 |
| C | 102387 | 3334 | 26.60 | 20.75 | 0.18 | 0.18 |
| C++ | 102049 | 3498 | 49.60 | 25.39 | 0.22 | 0.17 |
| C# | 102130 | 3489 | 60.19 | 15.61 | 0.17 | 0.19 |
| CSS | 102213 | 3991 | 19.57 | 16.83 | 0.51 | 0.15 |
| Go | 102195 | 3786 | 15.80 | 10.97 | 0.23 | 0.16 |
| HTML | 102214 | 3418 | 25.67 | 15.02 | 0.21 | 0.21 |
| Java | 102320 | 3361 | 15.37 | 8.19 | 0.18 | 0.14 |
| JavaScript | 102330 | 2391 | 22.44 | 11.79 | 0.42 | 0.41 |
| JSON | 102326 | 886 | 12.17 | 9.02 | 0.50 | 0.71 |
| Markdown | 102390 | 6371 | 105.23 | 69.30 | 3.23 | 0.16 |
| PHP | 102154 | 3654 | 54.39 | 20.38 | 7.15 | 0.22 |
| Python | 102312 | 3345 | 21.25 | 12.50 | 0.37 | 0.22 |
| Ruby | 102270 | 5851 | 47.34 | 22.46 | 0.42 | 0.18 |
| Rust | 101913 | 2365 | 29.00 | 10.12 | 0.48 | 0.36 |
| SQL | 102224 | 3609 | 38.04 | 10.03 | 0.38 | 0.18 |
| TOML | 102331 | 4809 | 11.43 | 8.48 | 1.07 | 0.13 |
| TypeScript | 102306 | 4297 | 31.04 | 11.85 | 0.45 | 0.19 |
| TSX | 102170 | 3201 | 32.18 | 11.14 | 0.46 | 0.31 |
| XML | 102379 | 3297 | 15.38 | 11.58 | 0.99 | 0.25 |
| YAML | 102318 | 5461 | 17.78 | 9.45 | 5.53 | 0.11 |

Einordnung:

- Das erste Parsen einer 100-KB-Datei dauert 8–25 ms, Markdown 69 ms (jeder Absatz und jede Überschrift ist eine eigene eingebettete Inline-Ebene). Dazu kommen beim ersten Öffnen einer Sprache im Prozess 3–45 ms vor allem für das Übersetzen der Abfragen (Differenz der Spalten „erstes Öffnen“ und „Parsen“; am teuersten C# 45 ms, Markdown mit Inline-Grammatik 36 ms, PHP mit HTML 34 ms, Ruby 25 ms, C++ 24 ms). Beides läuft im Hintergrund-Thread nach dem ersten Frame und berührt das Kernversprechen nicht; der Text erscheint zuerst ungefärbt.
- Neu Parsen nach einem Tastendruck: unter 1,1 ms für die meisten Sprachen. Ausreißer: PHP 7 ms (das HTML um den PHP-Code ist eine einzige, aus allen Textstücken zusammengesetzte Ebene; sie wird bei jeder Änderung im ganzen Baum neu gesucht und inkrementell neu geparst), YAML 5,5 ms (Ursache nicht untersucht), Markdown 3,2 ms, Shell 1,4 ms.
- Hervorheben des sichtbaren Ausschnitts (60 Zeilen): 0,1–0,7 ms, unabhängig von der Dateigröße, weil die Abfrage auf den Bytebereich der Zeilen beschränkt ist.

## 1 MB und 10 MB

| Sprache | Parsen 1 MB (ms) | neu Parsen 1 MB (ms) | Speicher Baum 1 MB (MB) | Parsen 10 MB (ms) | Speicher Baum 10 MB (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Rust | 105.70 | 5.18 | 40.5 | 1157.44 | 391.2 |
| JavaScript | 123.34 | 4.98 | 39.6 | 1309.28 | 385.9 |
| Python | 129.58 | 4.24 | 46.0 | 1389.79 | 448.1 |
| C | 214.08 | 2.06 | 36.8 | 2214.18 | 355.5 |
| JSON | 92.96 | 5.45 | 41.1 | 1027.12 | 401.5 |
| HTML | 151.26 | 2.25 | 19.1 | 840.87 | 185.4 |
| Markdown | 719.42 | 57.77 | 85.0 | 2372.51 | 830.3 |
| YAML | 59.48 | 12.75 | 36.2 | 70.40 | 36.2 |

- Ein Syntaxbaum braucht rund 40 MB je MB Quelltext (HTML 19 MB, Markdown 85 MB, nur Blockgrammatik gemessen).
- **YAML ist nicht vergleichbar:** Der externe Scanner von tree-sitter-yaml 0.7.2 speichert Zeile und Spalte als `int16_t` (`src/scanner.c`). Ab Zeile 32 768 bricht der Parser ab: Die Wurzel ist ein `ERROR`-Knoten, der bei Byte 622 540 (Zeile 32 767) endet; der Rest der Datei bleibt ohne Baum. Die YAML-Werte bei 1 MB (≈ 63 000 Zeilen) und 10 MB messen deshalb nur die ersten 32 767 Zeilen. Folge für Strax: In YAML-Dateien mit mehr als 32 767 Zeilen endet die Hervorhebung dort, ohne Absturz.
- Markdown neu Parsen bei 1 MB: 58 ms. Das ist fast ganz die Blockgrammatik von tree-sitter-md selbst: allein mit ihr (ohne Strax, `Parser::parse` mit altem Baum nach einem eingefügten Zeichen) dauerte das inkrementelle Parsen derselben Datei 36–72 ms. Die Suche nach eingebetteten Sprachen ist auf den geänderten Bereich beschränkt; über den ganzen Baum kostete sie zuvor rund 90 ms.

## Größengrenze: `Syntax::MAX_BYTES` = 1 MiB

Dokumente über 1 048 576 Bytes bekommen keinen Syntaxbaum (`SyntaxError::TooLarge`): keine Hervorhebung, Kontext nach den Regeln für reinen Text. Begründung aus den Messungen oben:

| Größe | Parsen | Baum im Speicher | Bewertung |
| --- | --- | --- | --- |
| 100 KB | 8–25 ms (Markdown 69 ms) | ≈ 4 MB (linear geschätzt) | unkritisch |
| 1 MB | 60–215 ms (Markdown 720 ms) | 19–46 MB (Markdown 85 MB) | vertretbar: Färbung nach höchstens rund 0,2 s, neu Parsen 2–6 ms |
| 10 MB | 0,8–2,4 s | 185–830 MB | nicht vertretbar: Speicherziel „< 60 MB im Leerlauf“ um ein Vielfaches überschritten, Färbung erst nach Sekunden |

Bei 1 MiB bleibt der Baum für die meisten Sprachen unter 50 MB und das erste Parsen unter einer Viertelsekunde. Größere Dateien sind fast immer Logs, Datenexporte oder generierter Code, bei denen Färbung wenig bringt. Zwischen 1 und 10 MB wachsen Zeit und Speicher linear; eine Grenze von 2–3 MB würde 0,3–0,6 s und 80–140 MB kosten. Markdown liegt schon bei 1 MB über einer halben Sekunde; eine eigene, niedrigere Grenze dafür wäre möglich, ist aber nicht umgesetzt.

## Programmgröße mit gelinkten Grammatiken (überholt)

Überholt durch das Laden der Grammatiken als WebAssembly (Abschnitt „WebAssembly-Grammatiken“). Bleibt als Begründung für den Wechsel stehen.

| Binary | Bytes | xz -9 |
| --- | ---: | ---: |
| `syntax_size_baseline` (ohne Syntax) | 348 160 | 146 836 |
| `syntax_size` (alle 20 Grammatiken) | 38 032 376 | 2 306 460 |
| **Differenz: tree-sitter + Grammatiken + Abfragen** | **37 684 216** | 2 159 624 |

Das Programm ist heute 11 701 752 Bytes groß (`results-linux-auto.md`). Mit allen Grammatiken wären es rund **49,4 MB**: Das Ziel „Programmgröße < 30 MB“ ist **deutlich überschritten**. Die Parse-Tabellen der Grammatiken sind fast vollständig konstante Daten (`.rodata`); Optimierung auf Größe (`-Os`) würde daran nichts ändern. Komprimiert (xz) sind es nur 2,2 MB, für den Download also unkritisch, für die Programmgröße auf der Platte nicht.

Aufteilung (Text + Daten der statischen Bibliotheken, nur die tatsächlich gelinkten Teile):

| Grammatik | Bytes |
| --- | ---: |
| SQL (tree-sitter-sequel) | 13 368 764 |
| C# | 7 217 588 |
| C++ | 3 425 176 |
| TypeScript + TSX (zusammen) | 2 857 290 |
| Ruby | 2 098 415 |
| Shell (Bash) | 1 337 593 |
| Rust | 1 116 659 |
| PHP (ohne `php_only`) | ≈ 1 062 561 |
| Markdown (Block + Inline) | 691 669 |
| C | 618 983 |
| Python | 463 233 |
| Java | 414 893 |
| JavaScript (mit JSX) | 413 043 |
| Go | 217 101 |
| YAML | 192 013 |
| CSS | 115 524 |
| XML (ohne DTD) | ≈ 49 556 |
| TOML | 26 081 |
| HTML | 20 828 |
| JSON | 5 845 |
| tree-sitter-Laufzeit | 251 212 |
| Rest: Abfragen, regex, Strax-Code | ≈ 1 720 000 |

### Vorschlag (überholt)

Nicht umgesetzt: Statt Grammatiken wegzulassen, lädt Strax jetzt alle als WebAssembly aus Grammatik-Ordnern.

Allein SQL und C# machen 20,6 MB aus, zusammen mit C++, TypeScript/TSX, Ruby und PHP 30,1 MB. Vorschlag für den Kern:

- **mitliefern** (≈ 4,35 MB Grammatiken + ≈ 1,97 MB Laufzeit und Rest): JSON, TOML, YAML, XML, HTML, CSS, Markdown, JavaScript/JSX, Python, Rust, Go, Java, C. Programm dann ≈ **18,0 MB**.
- **optional:** Shell (+1,3 MB → ≈ 19,4 MB); TypeScript nur über die TSX-Grammatik (+1,4 MB statt 2,9 MB, TSX parst gewöhnliches TypeScript bis auf Typ-Assertions der Form `<T>x` und generische Pfeilfunktionen `<T>(x) => …`). Beides zusammen läge mit ≈ 20,8 MB knapp über dem Ziel.
- **weglassen oder getrennt laden:** SQL, C#, C++, Ruby, PHP. Diese Dateien würden ohne Hervorhebung geöffnet (Kommentar-Kürzel und Kontext wie heute aus `Language`).

Alternative, die Tim entscheiden muss: die großen Grammatiken als getrennt ausgelieferte Bibliothek, die erst beim ersten Öffnen einer solchen Datei geladen wird (dynamisches Laden, braucht `unsafe` und eine zusätzliche Datei neben dem Programm). Die Programmgröße bliebe unter dem Ziel, die Funktion vollständig; Kosten sind Komplexität beim Ausliefern und eine weitere Abhängigkeit (z. B. libloading, ISC).

Nebenbei: SQL und C# brauchen auch beim Übersetzen am längsten (`parser.c` hat 47 MB bzw. 38 MB, C++ 17 MB); jede weggelassene Grammatik verkürzt auch die CI.

Solange die Oberfläche `Syntax` nicht benutzt, wächst das Programm nicht: Der Release-Build von `strax-app` auf diesem Branch ist 11 701 608 Bytes groß, die Grammatiken werden erst gelinkt, wenn sie aufgerufen werden.

## WebAssembly-Grammatiken

Seit dem Wechsel stecken die Grammatiken nicht mehr im Programm. `cargo xtask build-grammars` übersetzt sie mit clang nach WebAssembly; Strax lädt sie beim ersten Öffnen einer Sprache aus Grammatik-Ordnern, übersetzt sie mit wasmtime in Maschinencode (seit Commit „Compile grammars with Winch“ mit Winch statt Cranelift, siehe unten) und führt Lexer und externe Scanner darin aus. Parse-Tabellen und Abfragen arbeiten weiter nativ in tree-sitter. Der Syntax-Thread parst alle Dokumente mit einem `SyntaxParser`; eine Grammatik wird einmal in dessen Store geladen und läuft dort für alle Dokumente.

| Angabe | Wert |
| --- | --- |
| Datum | 2026-12-03 |
| System | wie oben (Arch Linux, Ryzen 7 5800X, 32 GB) |
| Rust | 1.100.1, Release-Profil des Workspace wie oben; wasmtime, Cranelift und die Crates, die nur sie brauchen, mit `opt-level = "s"` |
| Grundlage | Branch `wasm-grammars`: Grammatiken als WebAssembly ab Commit 48b001a, gemeinsamer Store (Commit 4df71b3), `opt-level = "s"` (Commit 90952d1); tree-sitter 0.27.2 mit Feature `wasm`, wasmtime 48.0.10; Grammatiken mit `cargo xtask build-grammars` (clang und LLD 23.1.5) |
| Vorher | gelinkt: dieselben Beispiele auf Commit 48b001a, eigener Worktree und Build-Ordner; ein Store je Dokument: Commit 7250739 (Werte aus der ersten Fassung dieses Abschnitts) bzw. `syntax_bench --documents` mit eigenem Parser für das zweite Dokument; `opt-level = 3`: derselbe Stand mit dem Release-Profil von Commit 4df71b3, eigener Build |

### Messmethode

```text
cargo xtask build-grammars
cargo build --release -p strax-core --example syntax_size --example syntax_size_baseline \
    --example grammar_load --example syntax_bench
cargo build --release -p strax-app
wc -c target/release/examples/syntax_size target/release/examples/syntax_size_baseline target/release/strax
./target/release/examples/grammar_load target/grammars
./target/release/examples/syntax_bench --small
STRAX_GRAMMARS=$PWD/target/grammars ./target/release/examples/syntax_bench --small
STRAX_GRAMMARS=$PWD/target/grammars ./target/release/examples/syntax_bench --documents
du -sb target/grammars
tar -C target -cf - grammars | xz -9 | wc -c
```

- **Programmgröße:** wie oben über `syntax_size` und `syntax_size_baseline`; `syntax_size` lädt jetzt die Grammatiken aus `target/grammars`. xz-Werte mit `xz -9`.
- **Laden je Grammatik** (`grammar_load`): jede Grammatik in eigenen, frischen Prozessen, Median aus 5. „Wasm übersetzen“ ist `WasmStore::load_language` allein; „erstes Laden gesamt“ ist `Grammars::load` (Engine, Store, Wasm übersetzen, Abfragen übersetzen), so viel kostet das erste Dokument der Sprache. „Speicher Laden“ ist der Zuwachs des Resident Set (`VmRSS`) durch `load_language`, nachdem der Store zum Laden wieder freigegeben ist; „Speicher je weiterem Store“ ist der Zuwachs durch einen weiteren Store, in dem ein Parser die Grammatik ausführt – den bräuchte ein zweiter Syntax-Thread, vor dem gemeinsamen Store hielt ihn jedes offene Dokument.
- **100 KB, nativ gegen Wasm** (`syntax_bench --small`): Messung wie im Abschnitt „100 KB je Sprache“; „Parsen“ mit einem `SyntaxParser`, der die Grammatik schon geladen hat. „nativ“ sind die gelinkten Grammatik-Crates (seit dem Wechsel nur noch Dev-Abhängigkeiten für Tests und diesen Vergleich), Werte aus der ersten Messung; „Wasm“ die Ordner aus `build-grammars`, neu gemessen mit gemeinsamem Store und `opt-level = "s"`.
- **Erstes und zweites Dokument** (`syntax_bench --documents`): in einem frischen Prozess eine 100-KB-Datei öffnen (Grammatik samt eingebetteter laden, parsen, erste 60 Zeilen hervorheben), dann eine zweite 100-KB-Datei derselben Sprache, während die erste offen bleibt: mit demselben `SyntaxParser` („gemeinsamer Store“) oder mit einem eigenen, wie vor Commit 4df71b3 jedes Dokument einen eigenen Store hatte („eigener Store“). Zeit und Zuwachs des Resident Set je Schritt, Median aus 5 Prozessen je Variante.
- **`opt-level = 3` gegen `"s"`:** `grammar_load` und `syntax_bench --documents` aus beiden Builds unmittelbar nacheinander ausgeführt (Last auf dem Rechner durch parallele Builds anderer Worktrees, Load-Durchschnitt um 2,5).

### Programmgröße

| Binary | gelinkt (Bytes) | Wasm, `opt-level = 3` (Bytes) | Wasm, `"s"` (Bytes) | gelinkt, xz -9 | Wasm, `"s"`, xz -9 |
| --- | ---: | ---: | ---: | ---: | ---: |
| `syntax_size_baseline` (ohne Syntax) | 348 160 | 489 872 | 481 192 | 146 836 | 194 376 |
| `syntax_size` (alle Grammatiken) | 38 032 568 | 11 594 576 | 8 322 288 | 2 303 648 | 2 360 280 |
| **Differenz: Syntax** | **37 684 408** | **11 104 704** | **7 841 096** | 2 156 812 | 2 165 904 |
| `strax` (Oberfläche ruft `Syntax` noch nicht auf) | 13 412 088 | 13 570 000 | 13 552 016 | 4 012 572 | 4 059 676 |

- Syntax kostet jetzt **7,8 MB** statt 37,7 MB, fast alles wasmtime mit Cranelift. Mit Syntax läge das Programm bei rund **21,4 MB** und damit unter dem Ziel „< 30 MB“ (das bis 5. Dezember 2026 geltende Ziel „< 20 MB“ verfehlte es um 1,4 MB).
- **`opt-level = "s"`** für wasmtime, Cranelift und die Crates, die nur sie brauchen (Liste im Workspace-`Cargo.toml`), spart 3 263 608 Bytes (−29 %). Preis: Grammatiken übersetzen 18–25 % langsamer (Tabelle unten), das erste Öffnen einer Datei dauert 8–17 % länger, Parsen höchstens rund 8 % (siehe „100 KB“). Die erste Fassung dieses Abschnitts hatte das mit 18 Crates und eigenem Build-Ordner versucht und 3 271 456 Bytes Ersparnis gemessen.
- Auch ohne Aufruf von `Syntax` wächst das Programm um 139 928 Bytes (`syntax_size_baseline` um 133 032 Bytes): Teile der wasmtime-Laufzeit bleiben trotz LTO gelinkt (ihre Quellpfade stehen in der Binary ohne Syntax). Ursache nicht untersucht.
- Komprimiert kostet die Syntax mit WebAssembly so viel wie gelinkt (2,17 MB gegen 2,16 MB): Maschinencode komprimiert schlechter als Parse-Tabellen.

### Grammatik-Ordner

22 Grammatiken aus 20 Crates (tree-sitter-md liefert Block und Inline, tree-sitter-typescript TypeScript und TSX): **36 411 860 Bytes** auf der Platte, davon 36 330 166 Bytes `grammar.wasm`, der Rest Abfragen, `grammar.toml` und `LICENSE`. Als tar mit xz -9: **1 625 072 Bytes**. Größe je Grammatik: Spalte `grammar.wasm` unten; allein SQL (13,4 MB) und C# (7,3 MB) sind 57 %.

Gesamtbild: Programm-Anteil plus Ordner belegen 44,3 MB auf der Platte (vorher 37,7 MB im Programm), der Download wächst von ≈ 2,2 auf ≈ 3,8 MB (xz). Das Größenziel gilt dem Programm; welche Ordner mitgeliefert und welche nachgeladen werden, lässt sich jetzt je Sprache entscheiden, ohne neu zu bauen.

### Laden je Grammatik

| Grammatik | grammar.wasm (Bytes) | Wasm übersetzen (ms) | erstes Laden gesamt (ms) | Speicher Laden (MB) | Speicher je weiterem Store (MB) | Wasm übersetzen, opt-level 3 (ms) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| c | 644484 | 70.0 | 81.8 | 15.9 | 0.6 | 57.3 |
| cpp | 3469481 | 121.8 | 154.1 | 30.0 | 3.2 | 100.2 |
| csharp | 7285996 | 148.4 | 200.8 | 46.8 | 6.8 | 122.9 |
| css | 149073 | 81.2 | 90.6 | 20.5 | 0.2 | 68.1 |
| go | 229001 | 21.9 | 32.2 | 5.2 | 0.3 | 18.3 |
| html | 20196 | 14.8 | 23.9 | 2.1 | 0.1 | 12.5 |
| java | 429199 | 28.4 | 42.4 | 6.7 | 0.4 | 23.5 |
| javascript | 431545 | 45.2 | 61.7 | 10.4 | 0.4 | 37.4 |
| json | 7121 | 4.7 | 13.7 | 0.7 | 0.1 | 4.0 |
| markdown | 430803 | 131.4 | 143.6 | 28.6 | 0.3 | 110.7 |
| markdown_inline | 425701 | 136.1 | 149.5 | 36.5 | 0.3 | 110.1 |
| php | 1087760 | 60.9 | 100.0 | 12.8 | 1.0 | 50.4 |
| python | 462829 | 26.1 | 40.1 | 4.8 | 0.5 | 21.5 |
| ruby | 2125216 | 78.2 | 107.8 | 16.5 | 2.0 | 63.7 |
| rust | 1144450 | 44.0 | 69.7 | 10.5 | 1.1 | 36.6 |
| shell | 1404538 | 189.9 | 210.5 | 45.9 | 1.2 | 151.9 |
| sql | 13400353 | 96.0 | 137.6 | 36.9 | 12.8 | 81.4 |
| toml | 29162 | 17.0 | 26.1 | 3.7 | 0.1 | 14.1 |
| tsx | 1470103 | 51.5 | 79.7 | 12.0 | 1.4 | 42.6 |
| typescript | 1434853 | 43.4 | 70.2 | 10.9 | 1.4 | 35.6 |
| xml | 53679 | 26.1 | 35.2 | 4.3 | 0.1 | 21.5 |
| yaml | 194623 | 34.1 | 48.0 | 5.3 | 0.2 | 28.4 |

Engine erzeugen: 0.08 ms, Store erzeugen: 8.87 ms, Speicher für Engine und ersten Store: 5.7 MB (Median über alle 110 Prozesse); mit `opt-level = 3`: 0.07 ms, 7.87 ms, 7.3 MB.

- Die **Engine** kostet praktisch nichts (0,08 ms). Ein **Store** kostet 8,9 ms und 5,7 MB. Der Syntax-Thread braucht einen, mit der ersten Grammatik angelegt; Grammatiken werden direkt in ihn geladen. Nur `Grammars::load` (zum Prüfen) nimmt einen eigenen. Ursache der 8,9 ms nicht untersucht.
- **Übersetzen** hängt am Code der Grammatik (Lexer, externer Scanner), nicht an der Größe der Tabellen: SQL (13,4 MB) 96 ms, Shell (1,4 MB, großer Scanner) 190 ms, Markdown Block und Inline je ≈ 134 ms. Mit `opt-level = "s"` 18–25 % langsamer als mit 3 (letzte Spalte; „erstes Laden gesamt“ 13–29 %).
- Das erste Laden einer Sprache dauert 14 ms (JSON) bis 211 ms (Shell), einmal je Prozess und Sprache, im Hintergrund-Thread. Der erste Frame ist nicht betroffen; die Farben erscheinen später als mit gelinkten Grammatiken (siehe unten).

### 100 KB: WebAssembly gegen nativ

| Sprache | erstes Öffnen nativ (ms) | erstes Öffnen Wasm (ms) | Parsen nativ (ms) | Parsen Wasm (ms) | neu Parsen nach 1 Zeichen nativ (ms) | neu Parsen nach 1 Zeichen Wasm (ms) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Shell | 27.11 | 217.90 | 20.90 | 17.45 | 1.37 | 1.34 |
| C | 27.71 | 99.98 | 21.79 | 15.59 | 0.19 | 0.19 |
| C++ | 49.87 | 172.35 | 25.54 | 15.20 | 0.23 | 0.23 |
| C# | 59.80 | 225.25 | 16.02 | 23.37 | 0.18 | 0.18 |
| CSS | 19.49 | 105.67 | 17.11 | 13.43 | 0.52 | 0.53 |
| Go | 16.07 | 49.96 | 11.34 | 15.87 | 0.23 | 0.24 |
| HTML | 25.73 | 179.79 | 15.43 | 23.53 | 0.22 | 0.22 |
| Java | 15.72 | 55.27 | 8.52 | 13.04 | 0.19 | 0.19 |
| JavaScript | 22.72 | 81.18 | 12.05 | 18.90 | 0.43 | 0.49 |
| JSON | 12.99 | 30.08 | 9.51 | 13.53 | 0.51 | 0.51 |
| Markdown | 104.55 | 442.49 | 69.88 | 99.29 | 3.27 | 3.54 |
| PHP | 55.46 | 145.40 | 21.35 | 27.71 | 7.38 | 7.54 |
| Python | 20.88 | 62.96 | 12.65 | 20.34 | 0.38 | 0.45 |
| Ruby | 48.28 | 136.44 | 23.42 | 26.45 | 0.43 | 0.43 |
| Rust | 29.63 | 85.79 | 10.76 | 15.59 | 0.49 | 0.51 |
| SQL | 38.23 | 152.77 | 10.86 | 15.09 | 0.39 | 0.40 |
| TOML | 11.34 | 39.61 | 8.69 | 12.30 | 1.10 | 1.12 |
| TypeScript | 31.21 | 90.24 | 12.34 | 19.16 | 0.46 | 0.47 |
| TSX | 32.47 | 99.68 | 11.92 | 19.07 | 0.47 | 0.48 |
| XML | 15.99 | 56.33 | 12.17 | 18.17 | 1.00 | 0.99 |
| YAML | 18.45 | 64.29 | 9.85 | 14.92 | 5.73 | 8.66 |

60 Zeilen hervorheben dauert in beiden Varianten gleich lang (0,1–0,7 ms, Abweichung höchstens 0,01 ms): Abfragen laufen in beiden Fällen nativ.

- **Erstes Öffnen** dauert 2,3- bis 8-mal so lang: 30 ms (JSON) bis 442 ms (Markdown mit Inline-Grammatik und eingebettetem Rust), HTML mit JavaScript und CSS 180 ms, Shell 218 ms. Darin stecken der Store (8,9 ms) und das Übersetzen jeder Grammatik. Bei Markdown, C#, Shell und HTML ist die Verzögerung bis zur Färbung damit spürbar (0,2–0,4 s), der Text ist vorher schon ungefärbt sichtbar und editierbar. Gegenüber der ersten Messung (ein Store zum Laden und einer je Dokument, `opt-level = 3`) spart der gemeinsame Store 8–23 ms, `opt-level = "s"` kostet 2–56 ms (siehe „Erstes und zweites Dokument“).
- **Parsen** ist meist 1,1- bis 1,6-mal so langsam (z. B. Rust 15,6 statt 10,8 ms, Markdown 99,3 statt 69,9 ms); Shell, C, C++ und CSS parsen mit WebAssembly sogar schneller (Ursache nicht untersucht). Mit `opt-level = 3` parste Wasm bis zu 8 % schneller (Markdown 91,6 ms; Maschinencode der Grammatiken ist derselbe, langsamer sind vermutlich die Aufrufe über wasmtimes Laufzeit).
- **Neu parsen nach einem Tastendruck** ist gleich schnell (Abweichung ≤ 0,3 ms), nur YAML braucht 8,7 statt 5,7 ms.

### Erstes und zweites Dokument (100 KB)

| Sprache (eingebettete Grammatiken) | erstes Öffnen (ms) | Speicher erstes Öffnen nativ (MB) | Speicher erstes Öffnen Wasm (MB) | zweites Dokument, eigener Store (ms) | Speicher (MB) | zweites Dokument, gemeinsamer Store (ms) | Speicher (MB) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| JSON | 30.1 | 5.7 | 9.9 | 25.3 | 4.2 | 16.3 | 4.1 |
| Python | 61.9 | 7.5 | 14.3 | 31.4 | 5.0 | 23.2 | 4.5 |
| Rust | 87.2 | 7.6 | 18.8 | 27.1 | 3.9 | 18.0 | 2.8 |
| HTML (+ JavaScript, CSS) | 177.5 | 6.4 | 40.6 | 32.4 | 0.5 | 24.1 | 0.0 |
| Markdown (+ Inline, Rust) | 417.7 | 20.5 | 87.6 | 105.6 | 4.2 | 96.8 | 3.6 |
| C# | 225.8 | 13.5 | 56.4 | 33.3 | 7.1 | 23.2 | 0.2 |
| SQL | 151.1 | 19.3 | 56.0 | 27.8 | 15.9 | 17.3 | 3.1 |

„nativ“: Speicher beim ersten Öffnen mit gelinkten Grammatiken aus der ersten Messung. Erstes Öffnen im Vergleich (JSON / HTML / Markdown / C# / SQL, ms): ein Store je Dokument, `opt-level = 3` (Commit 7250739) 35,8 / 174,7 / 383,6 / 202,8 / 144,2; gemeinsamer Store, `opt-level = 3` 28,0 / 152,0 / 361,5 / 193,8 / 136,3; gemeinsamer Store, `"s"` (Tabelle) 30,1 / 177,5 / 417,7 / 225,8 / 151,1. Der Speicher beim ersten Öffnen lag mit `opt-level = 3` bei 11,4 / 42,3 / 89,0 / 58,9 / 57,6 MB, vor dem gemeinsamen Store bei 11,6 / 43,0 / 90,4 / 61,1 / 57,6 MB.

- **Weitere Dokumente** einer geladenen Sprache kosten mit dem gemeinsamen Store nur Parsen, Hervorheben und ihren Baum: SQL 17 statt 28 ms und 3,1 statt 15,9 MB, C# 23 statt 33 ms und 0,2 statt 7,1 MB, JSON 16 statt 25 ms. Der Store (8,9 ms) und eine zweite Instanz jeder Grammatik entfallen. Mit `opt-level = 3` gemessen: Speicher ±0,5 MB gleich, Zeiten bis 2 ms kürzer.
- Der Zuwachs des Resident Set unterschätzt die Bäume: Speicher, den das Übersetzen freigegeben, die C-Bibliothek aber behalten hat, nimmt sie auf. Daher bei HTML und C# 0,0–0,2 MB für das zweite Dokument; der Speicher eines Stores dagegen liegt in eigenen Seiten, die wasmtime vom System holt, und zeigt sich voll.
- **Erstes Öffnen:** Der gemeinsame Store ändert den Speicher kaum (der Store zum Laden wurde schon vorher gleich wieder freigegeben), `opt-level = "s"` spart 1,5 MB (Engine und Store 5,7 statt 7,3 MB).
- **Was bleibt** (Folge für das Ziel „RAM im Leerlauf, eine Datei offen < 60 MB“): Allein die Syntax einer Markdown-Datei kostet 88 MB, einer C#- oder SQL-Datei 56 MB, zusätzlich zum Speicher des Editors. Das ist fast ganz der Preis des Ladens je Grammatik (Spalte „Speicher Laden“, 0,7 MB JSON bis 47 MB Shell und C#): Speicher, den Cranelift beim Übersetzen belegt und wieder freigibt, den die C-Bibliothek aber nicht an das System zurückgibt; der übersetzte Maschinencode; die Kopie der Parse-Tabellen, die tree-sitter beim Laden aus dem Wasm-Speicher holt; die Daten der Grammatik im Speicher des Stores (einmal je Store). Den freigegebenen Übersetzer-Speicher gibt `malloc_trim` zurück (Versuch der ersten Fassung: Rust 3,7 MB, SQL 4,6 MB, Markdown 14,7 MB, C# 18,0 MB), das ist aber `unsafe` und gibt es nur in glibc; Strax ruft es nicht auf. Nicht untersucht: wasmtime-Einstellungen für das Übersetzen der Grammatiken (z. B. Cranelift-Optimierung), ein anderer Allokator.

### Winch statt Cranelift

wasmtime bringt zwei Übersetzer mit: Cranelift (optimierend, bis hier gemessen) und Winch (Baseline-Übersetzer: übersetzt in einem Durchgang, ohne Optimierung). Strax nutzt seit diesem Stand Winch (`Config::strategy(Strategy::Winch)` in `syntax/folder.rs`, Feature `winch` von wasmtime). Cranelift bleibt gelinkt, weil tree-sitter es verlangt.

| Angabe | Wert |
| --- | --- |
| Datum | 2026-12-03 |
| Grundlage | main nach dem Merge der WebAssembly-Grammatiken (Commit d523578) plus Winch; Grammatik-Ordner aus `cargo xtask build-grammars` wie oben |
| Vergleich | Größe: `syntax_size` auf d523578 und mit Winch, je Release-Build im selben Build-Ordner unmittelbar nacheinander. Zeiten und Speicher: zuerst ein Vorversuch mit beiden Übersetzern im selben Build (ohne LTO, Übersetzer per Umgebungsvariable umgeschaltet, nicht eingecheckt), dann die Werte unten mit dem Release-Profil |
| Last | Builds anderer Worktrees liefen parallel (Load-Durchschnitt 1,5–4) |

Methode wie oben: `syntax_bench --documents`, `syntax_bench --small`, `grammar_load` (das Beispiel nutzt jetzt ebenfalls Winch).

**Programmgröße:** `syntax_size` 8 322 032 → 8 829 424 Bytes (+507 392 Bytes für winch-codegen und wasmtime-internal-winch, beide mit `opt-level = "s"`). Das Programm läge mit Syntax bei rund **21,9 MB**.

**Erstes und zweites Dokument (100 KB), Winch:**

| Sprache | erstes Öffnen (ms) | Speicher erstes Öffnen (MB) | zweites Dokument, eigener Store (ms) | Speicher (MB) | zweites Dokument, gemeinsamer Store (ms) | Speicher (MB) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| JSON | 22.5 | 9.6 | 20.7 | 4.2 | 16.7 | 4.1 |
| Python | 39.1 | 12.1 | 28.4 | 5.0 | 24.0 | 4.5 |
| Rust | 48.0 | 13.4 | 23.8 | 5.0 | 19.4 | 3.8 |
| HTML | 64.1 | 11.6 | 34.0 | 3.9 | 30.2 | 3.3 |
| Markdown | 181.5 | 28.7 | 116.5 | 17.4 | 112.2 | 15.9 |
| C# | 103.1 | 31.9 | 38.3 | 11.6 | 33.3 | 4.7 |
| SQL | 72.6 | 48.7 | 25.0 | 16.9 | 18.8 | 4.1 |

Gegen Cranelift (Tabelle „Erstes und zweites Dokument“ oben, gleiche Methode): erstes Öffnen Markdown 417,7 → 181,5 ms und 87,6 → 28,7 MB, HTML 177,5 → 64,1 ms und 40,6 → 11,6 MB, C# 225,8 → 103,1 ms und 56,4 → 31,9 MB, SQL 151,1 → 72,6 ms und 56,0 → 48,7 MB, JSON 30,1 → 22,5 ms und 9,9 → 9,6 MB. Ein zweites Dokument derselben Sprache kostet mit Winch etwas mehr Speicher (Markdown 15,9 statt 2,7 MB im Vorversuch): Winch hinterlässt weniger freigegebenen, aber behaltenen Speicher, in den die Bäume weiterer Dokumente sonst unsichtbar fallen (siehe oben).

**Laden je Grammatik, Winch:**

| Grammatik | grammar.wasm (Bytes) | Wasm übersetzen (ms) | erstes Laden gesamt (ms) | Speicher Laden (MB) | Speicher je Parser-Store (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| c | 644484 | 11.3 | 18.7 | 2.6 | 0.6 |
| cpp | 3469481 | 21.3 | 50.1 | 7.0 | 3.4 |
| csharp | 7285996 | 24.5 | 72.8 | 14.7 | 6.9 |
| css | 149073 | 11.5 | 16.3 | 1.2 | 0.1 |
| go | 229001 | 3.9 | 10.2 | 0.8 | 0.3 |
| html | 20196 | 3.1 | 7.6 | 0.1 | 0.2 |
| java | 429199 | 4.8 | 14.3 | 1.2 | 0.4 |
| javascript | 431545 | 6.9 | 19.3 | 1.3 | 0.4 |
| json | 7121 | 1.6 | 6.0 | 0.0 | 0.2 |
| markdown | 430803 | 20.3 | 28.7 | 2.4 | 0.3 |
| markdown_inline | 425701 | 21.1 | 28.0 | 2.3 | 0.3 |
| php | 1087760 | 9.7 | 45.5 | 2.8 | 1.0 |
| python | 462829 | 5.1 | 14.7 | 0.9 | 0.6 |
| ruby | 2125216 | 13.7 | 38.2 | 4.5 | 2.0 |
| rust | 1144450 | 8.1 | 29.3 | 3.0 | 1.1 |
| shell | 1404538 | 25.0 | 34.1 | 3.8 | 1.2 |
| sql | 13400353 | 18.3 | 54.2 | 25.8 | 12.8 |
| toml | 29162 | 3.3 | 7.8 | 0.2 | 0.1 |
| tsx | 1470103 | 9.1 | 33.2 | 2.9 | 1.5 |
| typescript | 1434853 | 8.3 | 30.8 | 2.7 | 1.6 |
| xml | 53679 | 4.6 | 9.3 | 0.4 | 0.1 |
| yaml | 194623 | 5.9 | 14.8 | 0.8 | 0.2 |

Wasm übersetzen dauert 1,6 ms (JSON) bis 25 ms (Shell, C#) statt 4,6 bis 190 ms; der Speicher dafür sinkt bei Markdown von 28,9 auf 2,4 MB, bei Shell von 47,9 auf 3,8 MB, bei C# von 47,0 auf 14,7 MB. SQL bleibt mit 25,8 MB der teuerste Fall: Die Grammatik hat 13,4 MB WebAssembly, ihre Daten liegen im Store.

**100 KB, Winch:**

| Sprache | Bytes | Zeilen | erstes Öffnen (ms) | Parsen (ms) | neu Parsen nach 1 Zeichen (ms) | 60 Zeilen hervorheben (ms) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Shell | 102330 | 3895 | 57.36 | 20.84 | 1.52 | 0.12 |
| C | 102387 | 3334 | 42.90 | 22.28 | 0.19 | 0.19 |
| C++ | 102049 | 3498 | 73.93 | 21.58 | 0.23 | 0.17 |
| C# | 102130 | 3489 | 103.45 | 30.31 | 0.18 | 0.19 |
| CSS | 102213 | 3991 | 35.73 | 17.95 | 0.52 | 0.15 |
| Go | 102195 | 3786 | 29.61 | 17.13 | 0.24 | 0.16 |
| HTML | 102214 | 3418 | 64.34 | 28.42 | 0.22 | 0.21 |
| Java | 102320 | 3361 | 31.18 | 14.46 | 0.19 | 0.14 |
| JavaScript | 102330 | 2391 | 41.77 | 20.22 | 0.49 | 0.41 |
| JSON | 102326 | 886 | 23.54 | 14.24 | 0.50 | 0.73 |
| Markdown | 102390 | 6371 | 186.62 | 103.92 | 3.24 | 0.16 |
| PHP | 102154 | 3654 | 78.98 | 28.38 | 7.53 | 0.22 |
| Python | 102312 | 3345 | 39.66 | 21.58 | 0.47 | 0.22 |
| Ruby | 102270 | 5851 | 74.09 | 30.30 | 0.43 | 0.18 |
| Rust | 101913 | 2365 | 48.40 | 17.09 | 0.51 | 0.36 |
| SQL | 102224 | 3609 | 73.05 | 16.33 | 0.40 | 0.18 |
| TOML | 102331 | 4809 | 22.57 | 13.21 | 1.11 | 0.13 |
| TypeScript | 102306 | 4297 | 53.81 | 20.76 | 0.46 | 0.20 |
| TSX | 102170 | 3201 | 55.92 | 19.64 | 0.47 | 0.32 |
| XML | 102379 | 3297 | 32.17 | 19.65 | 0.99 | 0.25 |
| YAML | 102318 | 5461 | 34.66 | 16.69 | 9.27 | 0.11 |

Der übersetzte Code ist langsamer: ein vollständiger Parse dauert bis gut ein Drittel länger (Vorversuch: C# 26,4 → 34,2 ms, C 19,0 → 25,8 ms, Markdown 108 → 120 ms). Neu Parsen nach einem Tastendruck und Hervorheben bleiben gleich, denn dort arbeitet fast nur tree-sitter selbst, nicht der Lexer in WebAssembly.

**Bewertung:** Das erste Öffnen ist zwei- bis fünfmal schneller und braucht ein Drittel bis ein Viertel des Speichers; Tippen ist unverändert. Das Ziel „RAM < 60 MB mit einer Datei“ bleibt für SQL knapp gefährdet (49 MB allein für die Syntax), für Markdown, HTML und C# ist es mit Winch wieder erreichbar; gemessen wird es in M15 mit der ganzen App.

## Definitionen für die Funktionsliste (M30, 11. Dezember 2026)

`SyntaxTree::definitions` auf dem schon geparsten Baum, mit den WebAssembly-Grammatiken aus `cargo xtask build-grammars` (Abfragen `tags.scm`), Median aus 5 Läufen, AMD Ryzen 7 5800X, Linux, Release:

```text
STRAX_GRAMMARS=target/grammars cargo run --release -p strax-core --example syntax_bench -- --definitions
```

| Sprache | Definitionen in 100 KB | Zeit (ms) | Definitionen in 1 MiB | Zeit (ms) |
| --- | ---: | ---: | ---: | ---: |
| Shell | 354 | 3.70 | 3586 | 41.45 |
| C | 303 | 4.68 | 3072 | 50.86 |
| C++ | 1076 | 5.13 | 10928 | 55.11 |
| C# | 436 | 4.81 | 4442 | 55.01 |
| CSS | 0 | 0.00 | 0 | 0.00 |
| Go | 344 | 5.14 | 3491 | 56.18 |
| HTML | 0 | 1.52 | 0 | 15.93 |
| Java | 560 | 3.80 | 5670 | 41.01 |
| JavaScript | 239 | 6.03 | 2423 | 65.82 |
| JSON | 0 | 0.00 | 0 | 0.00 |
| Markdown | 455 | 5.83 | 4573 | 69.20 |
| PHP | 332 | 5.97 | 3360 | 70.00 |
| Python | 912 | 5.41 | 9228 | 60.38 |
| Ruby | 1350 | 8.15 | 13647 | 89.98 |
| Rust | 197 | 4.96 | 2013 | 53.18 |
| SQL | 0 | 0.00 | 0 | 0.00 |
| TOML | 0 | 0.00 | 0 | 0.00 |
| TypeScript | 1074 | 6.54 | 10845 | 69.79 |
| TSX | 320 | 5.78 | 3230 | 64.05 |
| XML | 0 | 0.00 | 0 | 0.00 |
| YAML | 0 | 0.00 | 0 | 0.00 |

Sprachen ohne `tags.scm` (CSS, JSON, SQL, TOML, XML, YAML) haben keine Definitionen; HTML findet die Funktionen in `<script>` (die Probe hat keine). Die Zeit wächst linear mit der Größe; über 1 MiB gibt es keinen Baum. Gerechnet wird auf einem eigenen Thread, wenn die Liste aufgeht: die Oberfläche wartet nicht darauf.
