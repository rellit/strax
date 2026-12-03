# Syntaxhervorhebung (M7): Parsezeiten, Speicher, Programmgröße – Linux

Messungen zum Syntax-Kern in `crates/strax-core/src/syntax/` (tree-sitter 0.27.2 mit 20 Grammatiken, ohne Oberfläche).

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

## Programmgröße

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

### Vorschlag

Allein SQL und C# machen 20,6 MB aus, zusammen mit C++, TypeScript/TSX, Ruby und PHP 30,1 MB. Vorschlag für den Kern:

- **mitliefern** (≈ 4,35 MB Grammatiken + ≈ 1,97 MB Laufzeit und Rest): JSON, TOML, YAML, XML, HTML, CSS, Markdown, JavaScript/JSX, Python, Rust, Go, Java, C. Programm dann ≈ **18,0 MB**.
- **optional:** Shell (+1,3 MB → ≈ 19,4 MB); TypeScript nur über die TSX-Grammatik (+1,4 MB statt 2,9 MB, TSX parst gewöhnliches TypeScript bis auf Typ-Assertions der Form `<T>x` und generische Pfeilfunktionen `<T>(x) => …`). Beides zusammen läge mit ≈ 20,8 MB knapp über dem Ziel.
- **weglassen oder getrennt laden:** SQL, C#, C++, Ruby, PHP. Diese Dateien würden ohne Hervorhebung geöffnet (Kommentar-Kürzel und Kontext wie heute aus `Language`).

Alternative, die Tim entscheiden muss: die großen Grammatiken als getrennt ausgelieferte Bibliothek, die erst beim ersten Öffnen einer solchen Datei geladen wird (dynamisches Laden, braucht `unsafe` und eine zusätzliche Datei neben dem Programm). Die Programmgröße bliebe unter 20 MB, die Funktion vollständig; Kosten sind Komplexität beim Ausliefern und eine weitere Abhängigkeit (z. B. libloading, ISC).

Nebenbei: SQL und C# brauchen auch beim Übersetzen am längsten (`parser.c` hat 47 MB bzw. 38 MB, C++ 17 MB); jede weggelassene Grammatik verkürzt auch die CI.

Solange die Oberfläche `Syntax` nicht benutzt, wächst das Programm nicht: Der Release-Build von `strax-app` auf diesem Branch ist 11 701 608 Bytes groß, die Grammatiken werden erst gelinkt, wenn sie aufgerufen werden.
