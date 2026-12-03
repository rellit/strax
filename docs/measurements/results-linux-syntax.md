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

Das Programm ist heute 11 701 752 Bytes groß (`results-linux-auto.md`). Mit allen Grammatiken wären es rund **49,4 MB**: Das Ziel „Programmgröße < 20 MB“ ist **deutlich überschritten**. Die Parse-Tabellen der Grammatiken sind fast vollständig konstante Daten (`.rodata`); Optimierung auf Größe (`-Os`) würde daran nichts ändern. Komprimiert (xz) sind es nur 2,2 MB, für den Download also unkritisch, für die Programmgröße auf der Platte nicht.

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

Alternative, die Tim entscheiden muss: die großen Grammatiken als getrennt ausgelieferte Bibliothek, die erst beim ersten Öffnen einer solchen Datei geladen wird (dynamisches Laden, braucht `unsafe` und eine zusätzliche Datei neben dem Programm). Die Programmgröße bliebe unter 20 MB, die Funktion vollständig; Kosten sind Komplexität beim Ausliefern und eine weitere Abhängigkeit (z. B. libloading, ISC).

Nebenbei: SQL und C# brauchen auch beim Übersetzen am längsten (`parser.c` hat 47 MB bzw. 38 MB, C++ 17 MB); jede weggelassene Grammatik verkürzt auch die CI.

Solange die Oberfläche `Syntax` nicht benutzt, wächst das Programm nicht: Der Release-Build von `strax-app` auf diesem Branch ist 11 701 608 Bytes groß, die Grammatiken werden erst gelinkt, wenn sie aufgerufen werden.

## WebAssembly-Grammatiken

Seit dem Wechsel stecken die Grammatiken nicht mehr im Programm. `cargo xtask build-grammars` übersetzt sie mit clang nach WebAssembly; `Grammars` lädt sie beim ersten Öffnen einer Sprache aus Grammatik-Ordnern, übersetzt sie mit wasmtime (Cranelift) in Maschinencode und führt Lexer und externe Scanner darin aus. Parse-Tabellen und Abfragen arbeiten weiter nativ in tree-sitter.

| Angabe | Wert |
| --- | --- |
| Datum | 2026-12-03 |
| System | wie oben (Arch Linux, Ryzen 7 5800X, 32 GB) |
| Rust | 1.100.1, Release-Profil des Workspace wie oben |
| Grundlage | Branch `wasm-grammars` auf Commit 48b001a; tree-sitter 0.27.2 mit Feature `wasm`, wasmtime 48.0.10; Grammatiken mit `cargo xtask build-grammars` (clang und LLD 23.1.5) |
| Vorher | dieselben Beispiele auf Commit 48b001a (Grammatiken gelinkt), eigener Worktree und Build-Ordner |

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
./target/release/examples/syntax_bench --open-memory
STRAX_GRAMMARS=$PWD/target/grammars ./target/release/examples/syntax_bench --open-memory
du -sb target/grammars
tar -C target -cf - grammars | xz -9 | wc -c
```

- **Programmgröße:** wie oben über `syntax_size` und `syntax_size_baseline`; `syntax_size` lädt jetzt die Grammatiken aus `target/grammars`. xz-Werte mit `xz -9`.
- **Laden je Grammatik** (`grammar_load`): jede Grammatik in eigenen, frischen Prozessen, Median aus 5. „Wasm übersetzen“ ist `WasmStore::load_language` allein; „erstes Laden gesamt“ ist `Grammars::load` (Engine, Store, Wasm übersetzen, Abfragen übersetzen). „Speicher Laden“ ist der Zuwachs des Resident Set (`VmRSS`) durch `load_language`, nachdem der Store zum Laden wieder freigegeben ist; „Speicher je Parser-Store“ ist der Zuwachs durch einen weiteren Store, in dem ein Parser die Grammatik ausführt – den hält jedes offene Dokument.
- **100 KB, nativ gegen Wasm** (`syntax_bench --small`): Messung wie im Abschnitt „100 KB je Sprache“. „nativ“ sind die gelinkten Grammatik-Crates (seit dem Wechsel nur noch Dev-Abhängigkeiten für Tests und diesen Vergleich), „Wasm“ die Ordner aus `build-grammars`. Je Variante zwei Durchläufe; die Tabelle zeigt den zweiten. Der erste stimmte bis auf ±3 % überein, nur nativ TSX und XML lagen im ersten Durchlauf deutlich höher (Last auf dem Rechner).
- **Speicher beim ersten Öffnen** (`syntax_bench --open-memory`): 100-KB-Datei in einem frischen Prozess öffnen (Grammatik samt eingebetteter laden, parsen, erste 60 Zeilen hervorheben), Zuwachs des Resident Set, Median aus 3 Prozessen.

### Programmgröße

| Binary | gelinkt (Bytes) | Wasm (Bytes) | gelinkt, xz -9 | Wasm, xz -9 |
| --- | ---: | ---: | ---: | ---: |
| `syntax_size_baseline` (ohne Syntax) | 348 160 | 489 872 | 146 836 | 197 288 |
| `syntax_size` (alle Grammatiken) | 38 032 568 | 11 593 552 | 2 303 648 | 2 900 252 |
| **Differenz: Syntax** | **37 684 408** | **11 103 680** | 2 156 812 | 2 702 964 |
| `strax` (Oberfläche ruft `Syntax` noch nicht auf) | 13 412 088 | 13 570 000 | 4 012 572 | 4 062 016 |

- Syntax kostet jetzt **11,1 MB** statt 37,7 MB, fast alles wasmtime mit Cranelift. Mit Syntax läge das Programm bei rund **24,7 MB**: Das Ziel „< 20 MB“ bleibt überschritten, um 4,7 MB statt um 29 MB.
- Auch ohne Aufruf von `Syntax` wächst das Programm um 157 912 Bytes (`syntax_size_baseline` um 141 712 Bytes): Teile der wasmtime-Laufzeit bleiben trotz LTO gelinkt (ihre Quellpfade stehen in der Binary ohne Syntax). Ursache nicht untersucht.
- Komprimiert wird die Syntax größer (2,7 statt 2,2 MB), weil Maschinencode schlechter komprimiert als Parse-Tabellen.
- **Versuch `opt-level = "s"` nur für wasmtime und Cranelift** (nicht eingeschaltet): gebaut mit `--config 'profile.release.package."<crate>".opt-level="s"'` für cranelift-assembler-x64, cranelift-bforest, cranelift-codegen, cranelift-frontend, cranelift-control, cranelift-entity, cranelift-native, pulley-interpreter, regalloc2, wasmparser, wasmtime, wasmtime-c-api-impl, wasmtime-environ, wasmtime-internal-cranelift, wasmtime-internal-core, wasmtime-internal-unwinder, gimli und object, eigener Build-Ordner. `syntax_size` 11 593 552 → **8 322 096 Bytes** (−3 271 456; xz 2 361 084), das Programm läge dann bei ≈ 21,4 MB. Preis: Grammatiken übersetzen rund 20 % langsamer (`grammar_load`: Shell 145 → 176 ms, C# 119 → 158 ms, Markdown 103 → 131 ms, Store 7,7 → 8,8 ms). Parsen sollte nicht betroffen sein, Cranelift erzeugt denselben Maschinencode (nicht gemessen). Entscheidung offen.

### Grammatik-Ordner

22 Grammatiken aus 20 Crates (tree-sitter-md liefert Block und Inline, tree-sitter-typescript TypeScript und TSX): **36 411 860 Bytes** auf der Platte, davon 36 330 166 Bytes `grammar.wasm`, der Rest Abfragen, `grammar.toml` und `LICENSE`. Als tar mit xz -9: **1 625 072 Bytes**. Größe je Grammatik: Spalte `grammar.wasm` unten; allein SQL (13,4 MB) und C# (7,3 MB) sind 57 %.

Gesamtbild: Programm-Anteil plus Ordner belegen 47,5 MB auf der Platte (vorher 37,7 MB im Programm), der Download wächst von ≈ 2,2 auf ≈ 4,3 MB (xz). Das Größenziel gilt dem Programm; welche Ordner mitgeliefert und welche nachgeladen werden, lässt sich jetzt je Sprache entscheiden, ohne neu zu bauen.

### Laden je Grammatik

| Grammatik | grammar.wasm (Bytes) | Wasm übersetzen (ms) | erstes Laden gesamt (ms) | Speicher Laden (MB) | Speicher je Parser-Store (MB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| c | 644484 | 55.9 | 66.3 | 17.2 | 0.6 |
| cpp | 3469481 | 97.1 | 127.6 | 31.1 | 3.2 |
| csharp | 7285996 | 118.0 | 168.3 | 47.4 | 6.8 |
| css | 149073 | 64.0 | 72.7 | 21.9 | 0.1 |
| go | 229001 | 17.9 | 27.2 | 5.2 | 0.3 |
| html | 20196 | 12.3 | 20.1 | 2.1 | 0.1 |
| java | 429199 | 22.9 | 36.1 | 6.8 | 0.4 |
| javascript | 431545 | 37.2 | 52.1 | 10.5 | 0.4 |
| json | 7121 | 3.9 | 11.8 | 0.7 | 0.1 |
| markdown | 430803 | 103.0 | 114.5 | 28.9 | 0.3 |
| markdown_inline | 425701 | 106.5 | 116.4 | 36.9 | 0.3 |
| php | 1087760 | 50.0 | 87.4 | 12.9 | 1.0 |
| python | 462829 | 21.4 | 34.6 | 4.9 | 0.5 |
| ruby | 2125216 | 62.6 | 90.1 | 15.8 | 2.0 |
| rust | 1144450 | 36.4 | 60.7 | 10.5 | 1.1 |
| shell | 1404538 | 146.0 | 157.5 | 47.3 | 1.2 |
| sql | 13400353 | 79.6 | 117.8 | 36.9 | 12.8 |
| toml | 29162 | 13.9 | 21.9 | 3.7 | 0.1 |
| tsx | 1470103 | 42.1 | 69.0 | 12.0 | 1.4 |
| typescript | 1434853 | 35.0 | 59.6 | 10.9 | 1.4 |
| xml | 53679 | 21.1 | 29.7 | 4.3 | 0.1 |
| yaml | 194623 | 27.9 | 39.9 | 5.4 | 0.2 |

Engine erzeugen: 0.07 ms, Store erzeugen: 7.73 ms, Speicher für Engine und ersten Store: 7.3 MB (Median über alle 110 Prozesse).

- Die **Engine** kostet praktisch nichts (0,07 ms). Ein **Store** kostet 7,7 ms und beim ersten 7,3 MB; `Grammars::load` braucht einen zum Laden, jedes Dokument (`Syntax::new`) einen eigenen. Ursache der 7,7 ms nicht untersucht.
- **Übersetzen** hängt am Code der Grammatik (Lexer, externer Scanner), nicht an der Größe der Tabellen: SQL (13,4 MB) 80 ms, Shell (1,4 MB, großer Scanner) 146 ms, Markdown Block und Inline je ≈ 105 ms.
- Das erste Laden einer Sprache dauert 12 ms (JSON) bis 168 ms (C#), einmal je Prozess und Sprache, im Hintergrund-Thread. Der erste Frame ist nicht betroffen; die Farben erscheinen später als mit gelinkten Grammatiken (siehe unten).

### 100 KB: WebAssembly gegen nativ

| Sprache | erstes Öffnen nativ (ms) | erstes Öffnen Wasm (ms) | Parsen nativ (ms) | Parsen Wasm (ms) | neu Parsen nach 1 Zeichen nativ (ms) | neu Parsen nach 1 Zeichen Wasm (ms) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Shell | 27.11 | 183.34 | 20.90 | 17.89 | 1.37 | 1.38 |
| C | 27.71 | 92.23 | 21.79 | 16.31 | 0.19 | 0.18 |
| C++ | 49.87 | 153.26 | 25.54 | 17.19 | 0.23 | 0.23 |
| C# | 59.80 | 202.77 | 16.02 | 23.96 | 0.18 | 0.18 |
| CSS | 19.49 | 95.50 | 17.11 | 13.75 | 0.52 | 0.52 |
| Go | 16.07 | 51.91 | 11.34 | 16.62 | 0.23 | 0.24 |
| HTML | 25.73 | 174.67 | 15.43 | 24.05 | 0.22 | 0.22 |
| Java | 15.72 | 56.02 | 8.52 | 12.68 | 0.19 | 0.19 |
| JavaScript | 22.72 | 79.50 | 12.05 | 19.79 | 0.43 | 0.48 |
| JSON | 12.99 | 35.77 | 9.51 | 14.22 | 0.51 | 0.51 |
| Markdown | 104.55 | 383.55 | 69.88 | 92.52 | 3.27 | 3.27 |
| PHP | 55.46 | 142.47 | 21.35 | 26.59 | 7.38 | 7.46 |
| Python | 20.88 | 62.94 | 12.65 | 19.74 | 0.38 | 0.45 |
| Ruby | 48.28 | 130.95 | 23.42 | 27.77 | 0.43 | 0.42 |
| Rust | 29.63 | 85.98 | 10.76 | 16.47 | 0.49 | 0.51 |
| SQL | 38.23 | 144.18 | 10.86 | 17.76 | 0.39 | 0.39 |
| TOML | 11.34 | 42.77 | 8.69 | 12.37 | 1.10 | 1.11 |
| TypeScript | 31.21 | 87.55 | 12.34 | 19.48 | 0.46 | 0.46 |
| TSX | 32.47 | 95.78 | 11.92 | 18.73 | 0.47 | 0.47 |
| XML | 15.99 | 56.55 | 12.17 | 17.98 | 1.00 | 0.99 |
| YAML | 18.45 | 63.90 | 9.85 | 14.48 | 5.73 | 8.05 |

60 Zeilen hervorheben dauert in beiden Varianten gleich lang (0,1–0,7 ms, Abweichung höchstens 0,01 ms): Abfragen laufen in beiden Fällen nativ.

- **Erstes Öffnen** dauert 2,6- bis 6,8-mal so lang: 36 ms (JSON) bis 384 ms (Markdown mit Inline-Grammatik und eingebettetem Rust), HTML mit JavaScript und CSS 175 ms. Darin stecken Übersetzen jeder Grammatik und zwei Stores (Laden, Dokument) zu je 7,7 ms. Bei Markdown, C#, Shell und HTML ist die Verzögerung bis zur Färbung damit spürbar (0,2–0,4 s), der Text ist vorher schon ungefärbt sichtbar und editierbar.
- **Parsen** ist meist 1,2- bis 1,6-mal so langsam (z. B. Rust 16,5 statt 10,8 ms, Markdown 92,5 statt 69,9 ms); Shell, C, C++ und CSS parsen mit WebAssembly sogar schneller (Ursache nicht untersucht).
- **Neu parsen nach einem Tastendruck** ist gleich schnell (Abweichung ≤ 0,08 ms), nur YAML braucht 8,1 statt 5,7 ms.

### Arbeitsspeicher beim ersten Öffnen (100 KB)

| Sprache (eingebettete Grammatiken) | nativ (MB) | Wasm (MB) |
| --- | ---: | ---: |
| JSON | 5.7 | 11.6 |
| Python | 7.5 | 16.1 |
| Rust | 7.6 | 20.5 |
| HTML (+ JavaScript, CSS) | 6.4 | 43.0 |
| Markdown (+ Inline, Rust) | 20.5 | 90.4 |
| C# | 13.5 | 61.1 |
| SQL | 19.3 | 57.6 |

- Das ist der deutlichste Preis des Wechsels. Gelinkte Grammatiken sind Konstanten in der Binary, die das System nur bei Bedarf und geteilt einblendet. Mit WebAssembly kommen hinzu: einmalig 7,3 MB für Engine und ersten Store, je geladener Grammatik der übersetzte Code samt Kopie der Tabellen und Arbeitsspeicher, den der Übersetzer freigibt, die C-Bibliothek aber behält (Spalte „Speicher Laden“: 0,7 MB JSON bis 47 MB Shell und C#), und je Dokument die Kopie im Parser-Store (SQL 12,8 MB je offenem SQL-Dokument).
- Folge für das Ziel „RAM im Leerlauf, eine Datei offen < 60 MB“: Allein die Syntax einer Markdown-, C#- oder SQL-Datei kostet 58–90 MB, zusätzlich zum Speicher des Editors. Das Ziel ist damit für diese Sprachen nicht zu halten, solange nichts davon gespart wird.
- Ansätze, nicht umgesetzt: (1) Stores zwischen Dokumenten teilen (ein Vorrat im `Grammars`, aus dem ein Parser vor dem Parsen einen Store nimmt und danach zurückgibt) spart die Kopie je Dokument und 7,7 ms je `Syntax::new`; (2) einen Store zum Laden für alle Grammatiken behalten spart 7,7 ms je weiterer Grammatik; (3) freigegebenen Übersetzer-Speicher an das System zurückgeben: In einem Versuch mit einem Wegwerf-Beispiel, das nach `load_language` `malloc_trim(0)` aufrief, kamen bei Rust 3,7 MB, SQL 4,6 MB, Markdown 14,7 MB und C# 18,0 MB zurück.
