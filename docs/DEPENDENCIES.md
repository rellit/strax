# Abhängigkeiten

Jede Abhängigkeit steht hier mit Zweck, Lizenz und Einfluss auf Größe und Startzeit. Regel aus `CLAUDE.md`: Im Zweifel keine Abhängigkeit. Erlaubte Lizenzen: siehe `CLAUDE.md` und `deny.toml`; geprüft mit `cargo deny check licenses bans sources` (CI-Job „Licenses and sources“).

Rust: stable, mindestens 1.100 (`rust-version` im Workspace).

## strax-core (Editor-Kern, ohne GUI)

| Crate | Lizenz | Zweck | Größe / Startzeit |
| --- | --- | --- | --- |
| regex 1.13 (nur `std`, `unicode`, `perf`) | MIT oder Apache-2.0; mit regex-automata und regex-syntax (beide MIT oder Apache-2.0) und memchr (MIT oder Unlicense) | Suchen und Ersetzen mit regulären Ausdrücken (Konzept Phase 1), Gruppen `$1` beim Ersetzen; Textsuche läuft über dieselbe Maschine mit maskiertem Muster. Garantiert lineare Laufzeit, kein Backtracking | keine Startkosten: Muster werden erst beim Suchen übersetzt. Die Programmgröße wird gemessen, sobald die Suchleiste die Suche nutzt (M11); vorher entfernt LTO den ungenutzten Code |
| ropey 1.6 | MIT | Textspeicher (Rope). Ohne Standard-Feature `unicode_lines`: nur LF, CR, CRLF trennen Zeilen. strax-app nutzt es direkt für die Textkopie des Syntax-Threads (dieselbe Version, nichts kommt hinzu) | klein; Laden einer Datei kostet einmal das Kopieren in die Rope-Blöcke |
| chardetng 1.0 (ohne Standard-Features, also ohne rayon) | MIT oder Apache-2.0; zieht cfg-if (MIT oder Apache-2.0) und memchr (MIT oder Unlicense) nach, beide stecken über futures-util und quick-xml ohnehin im Programm | Zeichensatz raten, wenn eine Datei weder BOM hat noch gültiges UTF-8 ist (Konzept: „Zeichensatz erkennen“). Die Erkennung von Firefox, passt zu encoding_rs | +100 840 Bytes Programmgröße zusammen mit dem übrigen M5-Code (11 827 128 → 11 927 968, Linux x86_64, Release). Keine Kosten bei UTF-8-Dateien; bei Altzeichensätzen 3,5 ms für 100 KB und 35 ms ab 1 MiB (höchstens das erste MiB wird angesehen; Median aus 21 Läufen, `guessing_the_encoding_of_a_large_legacy_file_is_fast` in `crates/strax-core/tests/encodings.rs`) |
| encoding_rs 0.8 | (MIT oder Apache-2.0) und BSD-3-Clause | Zeichensätze lesen und schreiben (Windows-1252 usw.) | Tabellen für alle WHATWG-Zeichensätze, einige hundert KB; keine Startkosten |
| ignore 0.4 (Standard-Features) | Unlicense oder MIT; zieht globset, walkdir, same-file und unter Windows winapi-util (alle Unlicense oder MIT) sowie bstr, crossbeam-deque und crossbeam-epoch (MIT oder Apache-2.0) nach. memchr, log, aho-corasick, regex-automata, regex-syntax und crossbeam-utils stecken ohnehin im Programm | „In Dateien suchen“ (M6): Ordner durchlaufen mit denselben Regeln wie Git und ripgrep – `.gitignore`, `.git/info/exclude` und globale Git-Excludes innerhalb eines Git-Repositorys, `.ignore` überall, versteckte Dateien und Ordner übersprungen. Selbst geschrieben wäre das ein eigener gitignore-Matcher mit allen Sonderfällen. Der Durchlauf ist einfädig; die crossbeam-Crates braucht nur der parallele Durchlauf | keine Startkosten: läuft erst beim Suchen, im Hintergrund-Thread. +246 384 Bytes für `search_folder` samt ignore-Baum, gemessen an einem Testprogramm mit dem Release-Profil des Workspace (Linux x86_64, `Document::open` und Suche ohne / mit `search_folder`: 2 063 632 → 2 310 016 Bytes). Im Editor wird die Größe gemessen, sobald die Oberfläche die Ordnersuche aufruft; vorher entfernt LTO den Code. Laufzeit: `docs/measurements/results-linux-folder-search.md` |
| memchr 2.8 | MIT oder Unlicense | Suche nach Bytes im Hex-Editor (M20, `byte_search.rs`): `memmem` findet eine Bytefolge vorwärts und rückwärts mit SIMD. Selbst geschrieben wäre es eine naive Suche oder ein eigener Two-Way-Algorithmus | steckt über regex, aho-corasick und chardetng ohnehin im Programm, als direkte Abhängigkeit kommt nichts hinzu; keine Startkosten, läuft erst beim Suchen im eigenen Thread. 100 MiB ohne Treffer in 16 ms vorwärts, 33 ms rückwärts (M20 in `GOAL.md`) |
| memmap2 0.9 | MIT oder Apache-2.0 | große Dateien einblenden statt in einen Puffer kopieren | winzig |
| toml 1.2 (nur `std` und `parse`, ohne serde) | MIT oder Apache-2.0; mit serde_spanned, toml_datetime, toml_parser, winnow (alle MIT oder Apache-2.0) | Einstellungen, Sitzung und Themes lesen, mit Byte-Positionen für Meldungen mit Zeile (`DeTable`). Geschrieben wird die Sitzung von Hand, dafür braucht es kein serde | Parser ohne serde-Ableitungen; eine Einstellungsdatei lesen kostet Mikrosekunden (Messung in M2-Notiz) |
| unicode-segmentation 1.x | MIT oder Apache-2.0 | Cursor springt über ganze Graphem-Cluster (Emoji, CRLF, kombinierende Zeichen) | steckt über cosmic-text ohnehin im Programm, kostet nichts extra |

Nur für Tests: tempfile (MIT oder Apache-2.0), strax-testdata (eigene Crate), wat 1.264 (Apache-2.0 WITH LLVM-exception oder Apache-2.0 oder MIT; zieht wast, wasm-encoder und wasmparser in neueren Versionen als wasmtime nach, gleiche Lizenzen). wat übersetzt die kleinen Testmodule des Extension-Hosts aus WebAssembly-Text (`tests/extension_host.rs`, M18), damit jeder Test sein Modul lesbar in sich trägt statt als Binärdatei. Nicht im Programm.

### Syntaxhervorhebung (M7)

Die Grammatiken stecken **nicht** im Programm. `cargo xtask build-grammars` übersetzt sie nach WebAssembly; Strax lädt sie zur Laufzeit aus Grammatik-Ordnern (`<Wurzel>/<id>/grammar.wasm`, `highlights.scm`, optional `injections.scm` und `tags.scm` für die Funktionsliste, dazu `grammar.toml` und `LICENSE`), und zwar erst, wenn ein Dokument die Sprache braucht. Im Programm stecken die tree-sitter-Laufzeit und wasmtime, das die Grammatiken übersetzt und ausführt. Grammatik-Ordner, auch selbst hinzugefügte im Benutzer-Ordner, gelten als so vertrauenswürdig wie installierte Programme, denn eine defekte `grammar.wasm` kann den ganzen Prozess abbrechen (tree-sitters Wasm-Lader fängt nicht jeden Fehler ab, und alle Grammatiken eines Parsers teilen sich einen Speicher). Messwerte: `docs/measurements/results-linux-syntax.md`, Abschnitt „WebAssembly-Grammatiken“.

| Crate | Lizenz | Zweck | Größe / Startzeit |
| --- | --- | --- | --- |
| tree-sitter 0.27.2 mit Feature `wasm` | MIT | Parser-Laufzeit, Abfragen (Highlights, Injections), inkrementelles Parsen; lädt Grammatiken aus WebAssembly (`WasmStore`) | Laufzeit ≈ 0,25 MB. Nichts vor dem ersten Frame: Grammatik und Abfragen einer Sprache werden beim ersten Öffnen geladen und übersetzt, im Hintergrund-Thread |
| wasmtime 48.0.10 mit wasmtime-c-api-impl, wasmtime-environ und den Crates `wasmtime-internal-*` (cranelift, core, unwinder, jit-icache-coherence, component-util, c-api-macros, versioned-export-macros) | Apache-2.0 WITH LLVM-exception | über tree-sitter: WebAssembly-Laufzeit, in der die Grammatiken laufen. Eingeschaltet ist nur, was tree-sitter verlangt (`cranelift`, `gc`, `gc-null`, `runtime`, `std`); abschalten lässt sich davon von außen nichts | zusammen mit Cranelift fast alles von **+7,8 MB** Programmgröße, auf Größe übersetzt (siehe unten). Keine Startkosten: Die Engine entsteht erst beim ersten Laden einer Grammatik (0,08 ms); der Syntax-Thread hat einen `SyntaxParser`, dessen Store alle Dokumente teilen (einmal 8,9 ms und ≈ 5,7 MB Arbeitsspeicher, mit der ersten Grammatik) |
| winch-codegen, wasmtime-internal-winch 48.0.10 (Feature `winch` von wasmtime, direkt als Abhängigkeit von strax-core eingetragen, damit es eingeschaltet werden kann) | Apache-2.0 WITH LLVM-exception | Winch, der Baseline-Übersetzer von wasmtime: übersetzt die Grammatiken statt Cranelift | **+507 392 Bytes**. Dafür öffnet die erste Datei einer Sprache zwei- bis fünfmal schneller und mit einem Drittel bis einem Viertel des Speichers (Markdown 418 → 182 ms, 88 → 29 MB); eine Grammatik übersetzen dauert 1,6 ms (JSON) bis 25 ms (Shell) statt bis 190 ms. Ein vollständiger Parse ist bis gut ein Drittel langsamer, Neu-Parsen nach einem Tastendruck unverändert |
| cranelift-codegen, -frontend, -bforest, -bitset, -entity, -control, -native, -codegen-shared, -assembler-x64 0.135.10; regalloc2 0.15; pulley-interpreter 48.0.10; target-lexicon 0.13 | Apache-2.0 WITH LLVM-exception | über wasmtime: Cranelift, der optimierende Übersetzer. tree-sitter schaltet ihn ein; Strax nutzt Winch, Teile von Cranelift (Codeerzeugung) braucht auch Winch | im Wert oben enthalten |
| wasmparser, wasm-encoder, wasmprinter 0.254 | Apache-2.0 WITH LLVM-exception oder Apache-2.0 oder MIT | über wasmtime: WebAssembly lesen und prüfen | im Wert oben enthalten |
| gimli 0.33, object 0.39 | MIT oder Apache-2.0 | über wasmtime: Unwind-Tabellen und Objektformat des übersetzten Codes | im Wert oben enthalten |
| anyhow, arbitrary, bitflags, bumpalo, cfg-if, cobs, crc32fast, either, fnv, hashbrown, indexmap, itertools, leb128fmt, libc, log, memfd, once_cell, postcard, semver, serde, sha2 (mit digest, block-buffer, crypto-common, cpufeatures, typenum), smallvec, thiserror; rustix und linux-raw-sys (zusätzlich Apache-2.0 WITH LLVM-exception); unter macOS mach2 (BSD-2-Clause oder MIT oder Apache-2.0), unter Windows windows-sys | MIT oder Apache-2.0 | über wasmtime: Hilfs-Crates | im Wert oben enthalten |
| generic-array 0.14, libm 0.2, tracing 0.1 (mit tracing-core); foldhash 0.2 | MIT; foldhash Zlib | über wasmtime bzw. hashbrown | im Wert oben enthalten |
| tree-sitter-language 0.1.9 | MIT | über tree-sitter: gemeinsamer Typ für die Grammatik-Funktion | winzig |
| streaming-iterator 0.1.9 | MIT oder Apache-2.0 | über tree-sitter: Iterator über Abfrage-Treffer | winzig |
| regex 1.13, regex-automata 0.4, regex-syntax 0.8, aho-corasick 1.1 | MIT oder Apache-2.0 (aho-corasick: Unlicense oder MIT) | über tree-sitter: Prädikate `#match?` in Abfragen | ohnehin Abhängigkeit des Kerns (Suchen und Ersetzen); Übersetzen der Muster gehört zum ersten Öffnen einer Sprache |

Nur beim Bauen: cc (übersetzt den C-Teil von tree-sitter), serde_json, itoa und zmij über das Build-Skript von tree-sitter, dazu die Proc-Macro- und Generator-Crates von wasmtime und Cranelift (cranelift-codegen-meta, cranelift-isle, cranelift-srcgen, cranelift-assembler-x64-meta, pulley-macros, async-trait, heck, proc-macro2, quote, syn); alle MIT oder Apache-2.0 bzw. Apache-2.0 WITH LLVM-exception. Nicht im Programm. Weitere Crates im Lockfile (addr2line, cpp_demangle, rustc-demangle, stable_deref_trait, embedded-io, wasmtime-internal-fiber, wasmtime-internal-jit-debug) gehören zu Features von wasmtime, die nicht eingeschaltet sind, und werden nicht gebaut.

**Die 34 Grammatik-Crates** (tree-sitter-bash, -c, -cpp, -c-sharp, -css, -go, -html, -java, -javascript, -json, -md, -php, -python, -ruby, -rust, -sequel, -toml-ng, -typescript, -xml, -yaml; seit M32 dazu tree-sitter-batch, -cmake, -dart, -diff, -haskell, -lua, -make, -pascal, -powershell, -r, -swift, -zig, alle MIT, sowie tree-sitter-elixir und tree-sitter-ini, beide Apache-2.0) sind keine Abhängigkeit des Programms mehr:

- `grammars/Cargo.toml` (eigener Workspace, wird nie gebaut) legt ihre Versionen fest; `cargo xtask build-grammars` holt die Quellen über `cargo metadata` und übersetzt `parser.c` und `scanner.c` mit clang (siehe „Werkzeuge“). Die Versionen sind zusammen gewählt: Grammatik-ABI 14 oder 15, tree-sitter 0.27 lädt 13–15.
- Für die Tests von strax-core sind sie Dev-Abhängigkeiten: Die Tests laufen mit den nativ gelinkten Grammatiken und brauchen kein clang (`crates/strax-core/tests/support/native_grammars.rs`).
- Ihre Lizenzen liegen den Grammatik-Ordnern als `LICENSE` bei; cargo-about erfasst Dev-Abhängigkeiten nicht, `about.hbs` verweist deshalb auf die Ordner.
- Eigene Kopien: die Abfrage `queries/injections-text.scm` von tree-sitter-php (MIT) steht in `tests/support/native_grammars.rs`, die Abfrage `queries/highlights.scm` von tree-sitter-pascal (MIT) in `tests/support/pascal-highlights.scm`, weil die Crates sie nicht exportieren; `build-grammars` liest beide aus der Quelle der Crate.
- Auswahl für M32 (11. Dezember 2026): verbreitete Sprachen, deren Crate eigene Highlight-Abfragen mitbringt, nur `tree-sitter-language` als Abhängigkeit hat und deren Parser nicht übergroß ist. Nicht aufgenommen: tree-sitter-perl und tree-sitter-dockerfile (hängen an tree-sitter 0.26 bzw. 0.20, das sich nicht mit 0.27 der Tests verträgt), tree-sitter-kotlin-ng, -groovy, -hcl, -latex und -verilog (keine Abfragen in der Crate), tree-sitter-julia, -fortran, -scala, -objc und -ocaml (Parser-Quellen 20 bis 53 MB), tree-sitter-nix, -erlang und -vhdl (seltener gebraucht; jederzeit nachzureichen).
- Einige Abfragen sind für Neovim geschrieben und filtern mit `#lua-match?` (tree-sitter-cmake, -zig), das tree-sitter nicht kennt. Strax schreibt das beim Laden in `#match?` mit gleichbedeutendem regulärem Ausdruck um (`strax_core::syntax::predicates`).
- Für die Übersetzung nach WebAssembly brauchte tree-sitter-swift zwei Ergänzungen der eigenen Header in `xtask/wasm-include/`: `exit` hält an wie `abort`, und `fprintf` ist ein Makro, weil clang einen Aufruf mit festem Text sonst in `fwrite` verwandelt, das die Laufzeit nicht hat.

Grammatik-Ordner zusammen (36 Grammatiken aus 34 Crates: tree-sitter-md liefert Block und Inline, tree-sitter-typescript TypeScript und TSX): 51 183 748 Bytes, davon 50 979 451 Bytes WebAssembly; als tar mit xz -9 2 429 176 Bytes (vor M32 mit 22 Grammatiken 36 411 860 bzw. 1 625 072 Bytes; gemessen mit `du -sb target/grammars` und `tar -C target -cf - grammars | xz -9 -T1 | wc -c` nach `cargo xtask build-grammars`). Am meisten bringen Swift (4,3 MB), Haskell (3,9 MB), Dart (1,5 MB), Elixir (1,5 MB) und PowerShell (1,1 MB) mit. Programmgröße und Start ändern sich nicht: Grammatiken werden erst geladen, wenn eine Datei der Sprache offen ist.

**Größe insgesamt:** Syntax kostet +7 841 096 Bytes Programmgröße statt +37 684 408 Bytes mit gelinkten Grammatiken (Beispiele `syntax_size` und `syntax_size_baseline`, Linux x86_64). Mit Winch (siehe oben) kommen 507 392 Bytes dazu. Das Programm läge mit Syntax bei rund 21,9 MB (heute 13 552 016 Bytes), unter dem Ziel „< 30 MB“; das bis 5. Dezember 2026 geltende Ziel „< 20 MB“ verfehlte es um rund 1,9 MB. Ein kleiner Teil von wasmtime landet auch ohne Aufruf von `Syntax` im Programm (Teile der wasmtime-Laufzeit, die LTO nicht entfernt; Ursache nicht untersucht): +139 928 Bytes (13 412 088 → 13 552 016).

**Auf Größe optimiert:** wasmtime, Cranelift und die Crates, die nur sie brauchen (cranelift-\*, gimli, object, pulley-interpreter, regalloc2, wasm-encoder, wasmparser, wasmprinter, wasmtime-\*), übersetzt das Release-Profil mit `opt-level = "s"` statt 3 (Liste im Workspace-`Cargo.toml`). Gemessen am 3. Dezember 2026 auf demselben Stand, je Variante eigener Build:

| | `opt-level = 3` | `opt-level = "s"` |
| --- | ---: | ---: |
| Syntax (`syntax_size` − `syntax_size_baseline`, Bytes) | 11 104 704 | 7 841 096 |
| `syntax_size` (Bytes) | 11 594 576 | 8 322 288 |
| `strax` ohne Aufruf von `Syntax` (Bytes) | 13 570 000 | 13 552 016 |
| Grammatik übersetzen, Shell / C# / Markdown / JSON (ms) | 152 / 123 / 111 / 4,0 | 190 / 148 / 131 / 4,7 |
| Store erzeugen (ms) | 7,9 | 8,9 |
| erstes Öffnen 100 KB, JSON / HTML / Markdown / C# (ms) | 28 / 152 / 362 / 194 | 30 / 178 / 418 / 226 |

Das spart 3 263 608 Bytes Syntax (−29 %); Grammatiken übersetzen 18–25 % langsamer, das erste Öffnen einer Datei dauert 8–17 % länger. Parsen ist höchstens rund 8 % langsamer (Markdown 91,6 → 99,3 ms für 100 KB; der Maschinencode der Grammatiken ist derselbe, langsamer sind vermutlich die Aufrufe über wasmtimes Laufzeit), ein weiteres Dokument derselben Sprache kostet gleich viel. Methode und alle Werte: `docs/measurements/results-linux-syntax.md`.

**Arbeitsspeicher:** Der Preis für die kleinere Binary. Grammatiken liegen nicht mehr als Konstanten in der Binary, sondern werden übersetzt und ihre Tabellen kopiert: einmalig ≈ 5,7 MB für Engine und Store, dazu je geladener Grammatik 0,7 MB (JSON) bis 47 MB (Shell, C#), etwa Rust 10,5 MB, Markdown 29 MB plus 37 MB für die Inline-Grammatik, SQL 37 MB. Alle Dokumente des Syntax-Threads teilen sich einen Store, ein weiteres Dokument derselben Sprache kostet nur seinen Baum (früher zusätzlich eine Kopie des Grammatik-Speichers je Dokument, SQL 12,8 MB). Eine 100-KB-Datei zum ersten Mal öffnen kostet dadurch z. B. bei HTML 41 statt 6 MB, bei Markdown 88 statt 21 MB. Messwerte und was davon bleibt: `docs/measurements/results-linux-syntax.md`.

### Extensions (M18)

Der Extension-Host (`strax_core::extension`, `docs/EXTENSIONS.md`) braucht keine neue Abhängigkeit. Er nutzt dasselbe wasmtime mit Winch wie die Grammatiken, aber eine eigene Engine: nur sie zählt Fuel (`consume_fuel`), das Rechenbudget je Aufruf; die Grammatiken bezahlen dafür nichts. Die Engine entsteht erst, wenn jemand eine Ansicht öffnet (0,2 ms), das Modul wird dann übersetzt (Hex: 7 ms). Größe: siehe M18 unter „strax-app“.

Nur für Tests nutzt auch strax-app wat (wie oben): Die Tests des Extension-Threads (`crates/strax-app/tests/extension_thread.rs`) schreiben ihre Testmodule als WebAssembly-Text in einen temporären Ordner. Nicht im Programm.

## strax-app (Oberfläche)

| Crate | Lizenz | Zweck | Größe / Startzeit |
| --- | --- | --- | --- |
| iced 0.14 | MIT | Fenster, Eingabe, Renderer (wgpu und tiny-skia) | der Löwenanteil der Programmgröße, siehe unten |
| iced_graphics 0.14 (gepatcht) | MIT | Teil von iced; liegt als Kopie in `patches/iced_graphics` und wird per `[patch.crates-io]` eingebunden. Die Schriftdatenbank beginnt ohne Systemschriften, `FontSystem::add_faces` fügt Schriften später hinzu. Mehr als drei Schadensbereiche werden zu einem zusammengefasst. Ausgerichteter Text meldet den Bereich, in dem er gezeichnet wird. Begründung und Pflege: `patches/iced_graphics/STRAX-PATCH.md` | spart vor dem ersten Frame das Einlesen der Systemschriften: warm 21 ms, kalt 381 ms (Spike); Software-Renderer beim Scrollen und Zoomen 81–96 → 6–7 ms pro Bild (`docs/measurements/results-linux-m11.md`) |
| sys-locale 0.3 (über den Patch) | MIT oder Apache-2.0 | Sprache des Systems für cosmic-text, die das Original über `FontSystem::new` selbst ermittelt | steckt über cosmic-text ohnehin im Programm |
| log 0.4 | MIT oder Apache-2.0 | Ausgabe mit `--verbose` | winzig |
| libc 0.2 (nur Unix) | MIT oder Apache-2.0 | Startzeitmessung (Z5): Prozessstart und Arbeitsspeicher unter Linux (`sysconf`, `clock_gettime`) und macOS (`proc_pidinfo`). Pseudokonsole des Terminals (M17): `openpty`, `setsid`, `ioctl` (`TIOCSCTTY`, `TIOCSWINSZ`), `waitid`, `kill` (`terminal/unix.rs`) | steckt über winit, wgpu und memmap2 ohnehin im Programm; reine Funktionsdeklarationen, keine Startkosten |
| windows-sys 0.61 (nur Windows) | MIT oder Apache-2.0 | Startzeitmessung (Z5): `GetProcessTimes`, `GetSystemTimePreciseAsFileTime`, `GetProcessMemoryInfo`. Programm-Icon am Fenster: `GetModuleHandleW`, `LoadImageW`, `GetSystemMetrics`, `SendMessageW` mit `WM_SETICON` (`app/window_icon.rs`). Sprache der Oberfläche (M33, `locale.rs`): `GetUserDefaultUILanguage` aus dem Feature-Modul `Win32_Globalization`. Pseudokonsole des Terminals (M17, `terminal/windows.rs`): `CreatePseudoConsole`, `ResizePseudoConsole`, `ClosePseudoConsole`, `CreatePipe`, `CreateProcessW` mit Attributliste, `WaitForSingleObject`, `GetExitCodeProcess`; dafür kommen die Feature-Module `Win32_Security` (Typ der Sicherheitsattribute in den Signaturen) und `Win32_System_Pipes` hinzu. Ausgaben fürs Terminal, seit das Release-Programm unter Windows ein GUI-Programm ohne Konsolenfenster ist: `AttachConsole`, `GetStdHandle`, `SetStdHandle`, `GetConsoleMode` (`console.rs`) | dieselbe Version zieht softbuffer (über iced) ohnehin herein; nur Deklarationen, eingeschaltet sind zehn Feature-Module (dazu `Win32_System_LibraryLoader` und `Win32_UI_WindowsAndMessaging` für das Icon, `Win32_System_Console` für die Terminal-Ausgabe). Das Icon wird erst gesetzt, wenn das Fenster offen ist. Die Konsole wird nur bei `--help`, `--version`, Aufruffehlern, `--verbose`, `--bench-startup` und den Messungen über `STRAX_BENCH_FRAMES`/`STRAX_BENCH_FOLDER` angebunden und nur, wenn die Ausgabe nicht in eine Datei oder Pipe geht; ein normaler Start ruft keine dieser Funktionen auf |
| etcetera 0.11 | MIT oder Apache-2.0; zieht cfg-if (MIT oder Apache-2.0) und unter Windows windows-sys nach, beide ohnehin im Programm | Ordner für Einstellungen (`settings.toml`) und Daten (Sitzung, Wiederherstellungskopien, Instanzdatei) nach den Regeln des Systems: XDG unter Linux, `~/Library/…` unter macOS, `%APPDATA%` unter Windows. `STRAX_CONFIG_DIR` und `STRAX_DATA_DIR` ersetzen sie (Tests, Messungen, portable Nutzung) | im Release-Programm vollständig eingebettet, keine eigenen Symbole, darum nicht getrennt messbar. Vor dem ersten Frame werden nur Umgebungsvariablen gelesen, kein Dateizugriff |
| notify 9.0 | CC0-1.0; mit notify-types (MIT oder Apache-2.0), walkdir und same-file (Unlicense oder MIT), xxhash-rust (BSL-1.0); unter Linux inotify und inotify-sys (ISC) und mio (MIT), unter macOS objc2-core-services (Zlib, Apache-2.0 oder MIT), unter BSD kqueue und kqueue-sys (MIT) | `settings.toml` ohne Neustart übernehmen (M9): beobachtet den Konfigurationsordner, nicht rekursiv; nach 150 ms Ruhe wird die Datei neu gelesen. Seit M12 beobachtet ein zweiter Beobachter den Ordner `themes` darin, ebenfalls nicht rekursiv und nur, wenn es ihn gibt: Theme-Dateien wirken ohne Neustart. Seit M14 beobachtet der Dateibaum die Ordner, deren Einträge er zeigt, jeden für sich und nicht rekursiv, erst nach dem ersten Frame und nur, solange der Baum sichtbar ist | +288 856 Bytes (14 006 352 → 14 295 208, Linux x86_64, Release; gemessen durch Bauen derselben Quellen ohne notify). Keine Startkosten: der Beobachter (ein inotify-Thread) startet erst nach dem ersten Frame und nur, wenn der Konfigurationsordner existiert |
| rfd 0.18 (ohne Standard-Features, mit `xdg-portal` und `wayland`) | MIT; zieht pollster (MIT oder Apache-2.0) nach, unter macOS block2 und objc2-app-kit (MIT bzw. Zlib, Apache-2.0 oder MIT) | Dialoge Öffnen, Speichern unter und Ordner öffnen (M9), asynchron, die Oberfläche bleibt bedienbar. Unter Linux über das xdg-desktop-portal statt GTK: kein GTK im Programm, libdbus wird erst beim ersten Dialog per `dlopen` geladen; unter Windows `IFileDialog`, unter macOS `NSOpenPanel` | +126 696 Bytes (14 168 512 → 14 295 208, Linux x86_64, Release; gemessen durch Bauen ohne rfd). Keine Startkosten: vor dem ersten Dialog wird nichts geladen oder verbunden |
| objc2 0.6, objc2-foundation 0.3 und objc2-app-kit 0.3 (nur macOS; objc2-foundation ohne Standard-Features mit `NSAppleEventDescriptor`, `NSAppleEventManager`, `NSArray`, `NSLocale`, `NSNotification`, `NSString`, `NSURL` und `objc2-core-services`, objc2-app-kit mit `NSApplication`) | objc2 und objc2-foundation MIT, objc2-app-kit und objc2-core-services Zlib oder Apache-2.0 oder MIT | Dateien aus dem Finder: Doppelklick, „Öffnen mit“ und Ablegen auf dem Dock-Symbol übergeben sie unter macOS als Apple Event (`kAEOpenDocuments`), nicht als Argument, beim Start wie an ein laufendes Strax. iced 0.14 und winit 0.30.13 reichen das Event nicht weiter, und den App-Delegate belegt winit selbst; `crates/strax-app/src/open_documents.rs` ersetzt darum AppKits Handler für dieses eine Event über `NSAppleEventManager`. Dieselben Versionen zieht rfd ohnehin herein, ins Programm kommt keine Crate hinzu. Seit M33 liest `locale.rs` beim Start die erste bevorzugte Sprache (`NSLocale.preferredLanguages`), dafür die Features `NSLocale` und `NSArray`. Im Lockfile steht dadurch objc2-security (Zlib oder Apache-2.0 oder MIT): Cargo führt es wegen des schwachen Features `objc2-security?/objc2` in objc2-core-services auf, baut es aber nicht (`cargo tree --target all -i objc2-security` findet nichts) | Vor dem ersten Frame eine Objective-C-Klasse anlegen und zwei Beobachter beim Notification Center eintragen, sonst nichts; den Handler selbst trägt Strax erst ein, wenn AppKit `applicationWillFinishLaunching` meldet. Programmgröße und Startzeit noch nicht gemessen: Das Programm lässt sich nur unter macOS bauen, und dort hat bisher nur die CI gebaut |
| vt100 0.18.1 (Feature `std`) | MIT; zieht vte 0.15 (Apache-2.0 oder MIT) nach, dazu arrayvec, memchr, itoa und unicode-width (alle MIT oder Apache-2.0), die ohnehin im Programm stecken | Emulator des Terminals (M17, `crates/strax-app/src/terminal.rs`): liest die Ausgabe der Shell und hält Bildschirm, Rückblick, Farben, Attribute, Cursor und Modi (zweiter Bildschirm, Anwendungs-Cursortasten, „bracketed paste“). Statusanfragen, die vt100 nicht selbst beantwortet, beantwortet Strax über dessen Rückruf-Schnittstelle (`terminal/replies.rs`). Verworfen: alacritty_terminal (Apache-2.0, bringt Pseudokonsole und Ereignisschleife mit, aber auch parking_lot, polling, regex-automata, signal-hook, rustix-openpty und mehr) und portable-pty (MIT, zieht nix, serial2, shared_library und das alte winapi nach). Die Pseudokonsole ist eigener Code über das schon vorhandene libc (`openpty`) bzw. windows-sys (ConPTY), rund 450 Zeilen | Größe: siehe M17 unten. Keine Startkosten: Code läuft erst, wenn jemand ein Terminal öffnet |
| ttf-parser 0.25.1 (ohne Standard-Features, mit `std`) | MIT oder Apache-2.0 | Drucken (M31, `crates/strax-app/src/print.rs`): Glyphen und Maße der Editorschrift für das PDF, das Strax selbst schreibt. Verworfen: pdf-writer und subsetter (MIT oder Apache-2.0); das PDF braucht nur wenige Objekte, und die ganze Schrift einzubetten spart das Zerlegen | steckt in derselben Version über fontdb (cosmic-text) ohnehin im Programm. Drucken insgesamt +69 920 Bytes (23 708 752 → 23 778 672, +0,29 %, Linux x86_64, Release, 11. Dezember 2026). Keine Startkosten: Code läuft erst beim Drucken |
| sha2 0.10.9 (ohne Standard-Features) | MIT oder Apache-2.0; mit digest, block-buffer, crypto-common, cpufeatures und typenum (MIT oder Apache-2.0) | prüft ein heruntergeladenes Update gegen seine Summe aus `SHA256SUMS`, bevor etwas ersetzt oder gestartet wird (`update/fetch.rs`, siehe „Updates“) | steckt in derselben Version über wasmtime (cranelift-codegen) ohnehin im Programm |
| lyon 1.0 (über iced, Feature `canvas`) | MIT oder Apache-2.0; mit lyon_algorithms, lyon_geom, lyon_path und lyon_tessellation (MIT oder Apache-2.0) und float_next_after (MIT) | Zeichnet die Icons des Menübands, der Kopfzeile und der Tabs (M10) als Striche aus den Pfaddaten in `crates/strax-app/src/icons.rs`: scharf in jeder Skalierung, in der Textfarbe und ohne Dateien. Die Striche werden je Icon, Farbe und Größe einmal zerlegt und dann aus dem Cache gezeichnet. Verworfen: iced's `svg` (resvg/usvg, liest zur Laufzeit XML und ist deutlich größer) und fertige Bitmaps (`image`, unscharf bei 150 % und je Farbe eine Datei) | +81 136 Bytes (14 590 408 → 14 671 544, Linux x86_64, Release; gemessen durch Bauen derselben Quellen, Stand 403b539, ohne `canvas` und mit den Icons als leerer Fläche). Startzeit: Die Icons des sichtbaren Reiters werden im ersten Frame zerlegt und gezeichnet, etwa 1,0 ms bis zum ersten Bild (Software-Renderer, warm; `docs/measurements/results-linux-m10.md`) |

M9 (Tabs, Fenster, Sitzung, eine Instanz, Dialoge) vergrößert das Programm insgesamt um 884 560 Bytes (13 410 776 → 14 295 336, Linux x86_64, Release, Commit a600b22 gegen 6534db4). Davon sind 288 856 Bytes notify und 126 696 Bytes rfd; der Rest ist der neue Code selbst samt den Teilen von iced und der Standardbibliothek, die er zusätzlich benutzt. Die Vergleichsbauten ohne notify und ohne rfd stammen aus einem Stand kurz davor, dessen volles Programm 14 295 208 Bytes hatte (128 Bytes weniger; danach wurde nur `main` in kleinere Funktionen aufgeteilt).

M10 und M12 (Kopfzeile, Menüband, Menüs, Tabs, Statusleiste, Dialoge, Themes) vergrößern das Programm um 341 664 Bytes (14 332 488 → 14 674 152, +2,4 %, Linux x86_64, Release, Commit cbb3a57 gegen 3517ff7). Davon sind 81 136 Bytes iced's `canvas` mit lyon für die Icons; der Rest ist der neue Code samt den Teilen von iced, die er zusätzlich benutzt. Weitere Abhängigkeiten kommen nicht dazu: Hell/Dunkel nach System liest unter Linux das Programm `gdbus`, Theme-Dateien beobachtet das schon vorhandene notify.

M14 (Dateibaum, Schnell öffnen, In Dateien suchen) vergrößert das Programm um 478 208 Bytes (21 925 424 → 22 403 632, +2,2 %, Linux x86_64, Release, Commit ac1299b gegen cf5fcf1). Neue Abhängigkeiten kommen nicht dazu: Ordner lesen und durchsuchen übernimmt das schon vorhandene ignore im Kern, Änderungen meldet notify.

M16 (Logo, Einstellungsdialog, 14 mitgelieferte Themes, eigene Titelleiste) vergrößert das Programm um 124 288 Bytes (22 658 512 → 22 782 800, +0,55 %, Linux x86_64, Release, Commit 26a5e6b gegen d48b868). Neue Abhängigkeiten kommen nicht dazu: Fensterknöpfe, Ziehen und Größe ändern bietet iced selbst (`window::drag`, `drag_resize`, `toggle_maximize`), der Ordnerdialog ist das schon vorhandene rfd.

M17 (Terminal je Tab) vergrößert das Programm um 157 984 Bytes (23 028 256 → 23 186 240, +0,69 %, Linux x86_64, Release, Arbeitsstand des Commits „[app/terminal] Show a terminal below each tab's text“ gegen b49395d). Darin stecken vt100 mit vte, die eigene Pseudokonsole und die Oberfläche des Terminals; die übrigen Teile (libc, windows-sys, unicode-width) waren schon im Programm. Startzeit und Arbeitsspeicher bleiben gleich: Vor dem ersten Bild läuft vom Terminal nichts (Messung unter M17 in `GOAL.md`).

M18 (Extension-Host und Hex-Ansicht) vergrößert das Programm um 199 168 Bytes (23 022 720 → 23 221 888, +0,87 %, Linux x86_64, Release, Stand von Commit 74cfc86 gegen 4631425). Darin stecken der Extension-Host im Kern, den der Linker vorher verwarf, weil die Oberfläche ihn noch nicht aufrief, der Extension-Thread und die Oberfläche der Hex-Ansicht. Neue Abhängigkeiten kommen nicht dazu: wasmtime mit Winch war für die Grammatiken schon im Programm. Die Hex-Extension selbst liegt nicht im Programm, sondern daneben im Ordner `extensions/hex` (`extension.wasm` 16 328 Bytes). Startzeit und Arbeitsspeicher bleiben gleich (Messung unter M18 in `GOAL.md`).

### Updates

Die Suche nach Updates (`docs/RELEASE.md`, „Updates“) lädt mit dem `curl` des Systems, das Windows 10 ab 1803, Windows 11, macOS und die meisten Linux-Systeme mitbringen, sonst mit `wget` (`crates/strax-app/src/update/fetch.rs`). Strax enthält keinen eigenen HTTP- oder TLS-Code. Verworfen: ein HTTP-Client im Programm wie ureq mit rustls (MIT oder Apache-2.0, mit ring oder aws-lc-rs). Er brächte Kryptografie, Zertifikatsprüfung und Wurzelzertifikate ins Programm, deren Sicherheitsupdates mit Strax ausgeliefert werden müssten; `curl` nutzt Zertifikatsspeicher und Proxy-Einstellungen des Systems und wird mit ihm aktualisiert. Wie groß ein solcher Client wäre, ist nicht gemessen. Einzige Abhängigkeit ist sha2 für die Prüfsummen, die über wasmtime schon im Programm steckt. Die Update-Suche samt Dialog vergrößert das Programm um 102 176 Bytes (22 955 504 → 23 057 680, +0,45 %, Linux x86_64, Release, Commit abf2c90 gegen a9046f9, beide am 9. Dezember 2026 auf demselben Rechner gebaut).

### Git und SSH

Git (M21) und Dateien auf einem Server (M22) bringen keine Abhängigkeit mit. Strax startet die Programme des Systems mit `std::process::Command`: `git` (`git status`, `git cat-file --batch`, immer mit `--no-optional-locks`) und `sftp` von OpenSSH im Batch-Modus (`crates/strax-app/src/git.rs`, `crates/strax-app/src/sftp.rs`). Gesucht werden sie im `PATH` erst, wenn sie gebraucht werden. Verworfen: gix (MIT oder Apache-2.0) und russh (Apache-2.0), wie im Konzept geplant. Beide hätten viele Crates ins Programm gebracht, russh dazu eigene Kryptografie; russh versteht nur einen Teil von `~/.ssh/config` (ProxyJump, Match, Include, Zertifikate, FIDO-Schlüssel), das `sftp` des Systems alles, was `ssh` beim Benutzer kann. Begründung: `docs/KONZEPT-LANG.md`, „Git und SSH ohne Extension“.

M21 und M22 zusammen vergrößern das Programm um 101 152 Bytes (23 328 080 → 23 429 232, Linux x86_64, Release, Commit a9cf3b7 gegen 51853ea, beide auf demselben Rechner gebaut). Darin stecken das Lesen der Ausgaben von Git, der Zeilenvergleich mit dem Commit, das Lesen der `ssh://`-Namen, Holen und Senden und die Oberfläche dazu.

Das Programm-Icon (docs/DESIGN.md, „Logo“) kommt ohne neue Abhängigkeit aus. Unter Windows schreibt `crates/strax-app/build.rs` die Ressourcendatei (`.res`) selbst aus `assets/icon/strax.ico`, rund 70 Zeilen; link.exe und lld-link nehmen sie direkt an. Verworfen: embed-resource (MIT) und winresource (MIT), beide verbreitet und freizügig lizenziert. Sie rufen beim Bauen den Ressourcen-Compiler auf (rc.exe aus dem Windows SDK bzw. windres) und ziehen Build-Abhängigkeiten nach, embed-resource etwa cc, rustc_version, toml, vswhom samt vswhom-sys (übersetzt C++) und winreg, winresource toml und version_check. Für ein einziges Icon wäre das mehr Werkzeugkette als Nutzen; reicht das eigene Skript nicht mehr (Versionsinfo, Manifest), ist embed-resource der Kandidat. Unter Linux liegt das 64-px-Icon als rohe RGBA-Bytes im Programm (16 384 Bytes), dekodiert wird nichts. Das Programm wächst dadurch um 15 616 Bytes (22 783 056 → 22 798 672, Linux x86_64, Release, gegen 775685e aus demselben Arbeitsordner gebaut).

iced läuft **ohne** Standard-Features. Eingeschaltet: `wgpu`, `tiny-skia`, `crisp`, `web-colors`, `thread-pool`, `x11`, `wayland`, `advanced`, `canvas` (Icons, siehe lyon oben).

`web-colors` lässt den wgpu-Renderer Farben und Kantenglättung im sRGB-Raum mischen, wie tiny-skia und wie Browser. Ohne das Feature mischt wgpu linear (sRGB-Oberfläche): Dunkle Schrift auf hellem Grund wird dünner und blasser, helle auf dunklem dicker. So sah die Schrift mit dem GPU-Renderer schlechter lesbar aus als mit Software. Gemessen am 4. Dezember 2026 auf Xvfb, Theme Hell, `about.toml`, Textfläche 800 × 400 px, wgpu über llvmpipe (`WGPU_BACKEND=gl`): ohne `web-colors` 11,8 % weniger Tinte als Software (Deckung 0,01307 gegen 0,01481), Pixel weichen um bis zu 21 % ab; mit `web-colors` ist die Textfläche pixelgleich (mittlere und größte Abweichung 0). Das Feature wählt nur das Oberflächenformat, den Farbmodus der Schrift und eine Konstante für die Farbumrechnung (geprüft in den Quellen von iced_wgpu und iced_graphics 0.14); Größe und Startzeit sind nicht eigens gemessen. Schatten und Abdunkelungen unter Dialogen werden mit wgpu dadurch etwas dunkler, wie mit Software.

Bewusst weggelassen:

- `linux-theme-detection`: fragt beim Start über D-Bus das Systemthema ab (Crate mundy, Apache-2.0) und wartet dafür bis zu 200 ms – Startzeit und weitere Abhängigkeiten. Hell/Dunkel nach System (M12, `theme_light`/`theme_dark`) kommt ohne sie aus: Unter Windows und macOS meldet winit das Erscheinungsbild (`iced::system::theme`, `theme_changes`), unter Linux fragt Strax erst nach dem ersten Frame das xdg-desktop-portal über das Programm `gdbus` (ein Aufruf, für Änderungen `gdbus monitor`; `crates/strax-app/src/appearance.rs`). Ohne `gdbus` oder Portal bleibt `theme` maßgeblich.

## Schriften (im Programm)

| Schrift | Lizenz | Zweck | Größe / Startzeit |
| --- | --- | --- | --- |
| JetBrains Mono 2.304: Regular, Italic, Bold, Bold Italic | OFL-1.1 (`crates/strax-app/fonts/OFL.txt`, auch in `about.hbs` und damit in `THIRD-PARTY-LICENSES.html`) | Editorschrift auf allen Systemen gleich, ohne Suche nach installierten Schriften | +1 119 488 Bytes Programmgröße (10 582 264 → 11 701 752, Linux x86_64); Laden aus dem Speicher samt Oberflächenschrift 0,9 ms (Median, `fonts_ms` in `docs/measurements/results-linux-software.md`) |

Die Oberflächenschrift wird nicht mitgeliefert: Strax liest genau eine Datei der Systemschrift über feste Pfade (Segoe UI, SF Pro, unter Linux Adwaita Sans, Cantarell, Ubuntu, Noto Sans oder DejaVu Sans; `crates/strax-app/src/fonts.rs`). Fehlt sie, gilt JetBrains Mono.

## Farbpaletten (im Programm)

Die 14 mitgelieferten Themes (docs/DESIGN.md, „Mitgelieferte Themes“) übernehmen die veröffentlichten Farbwerte, keinen Code. Alle stehen unter MIT; die Hinweise stehen in `about.hbs` und damit in `THIRD-PARTY-LICENSES.html`. Vor dem ersten Frame läuft davon nur etwas, wenn das gewählte Theme eines davon ist: Dann wird seine Palette einmal abgeleitet. Größe: siehe M16 unter „strax-app“.

| Themes | Quelle der Werte | Lizenz |
| --- | --- | --- |
| Catppuccin Latte, Frappé, Macchiato, Mocha | `palette.json` in github.com/catppuccin/palette | MIT, „Copyright (c) 2021 Catppuccin“ |
| Dracula | spec.draculatheme.com | MIT, „Copyright (c) 2016 Dracula Theme“ (Lizenz von github.com/dracula/visual-studio-code, auf das die Spezifikation verweist) |
| Nord | nordtheme.com, „Colors and Palettes“ | MIT, „Copyright (c) 2016-present Sven Greb“ (github.com/nordtheme/nord, Datei `license`) |
| Gruvbox Dark, Gruvbox Light | `README.md` und `colors/gruvbox.vim` in github.com/morhetz/gruvbox | MIT/X11 laut README; eine Lizenzdatei mit Copyright-Zeile hat das Projekt nicht, genannt wird der Autor morhetz |
| Solarized Dark, Solarized Light | ethanschoonover.com/solarized | MIT, „Copyright (c) 2011 Ethan Schoonover“ (github.com/altercation/solarized) |
| One Dark | `packages/one-dark-syntax/styles/colors.less` in github.com/atom/atom | MIT, „Copyright (c) 2016 GitHub Inc.“ |
| Tokyo Night | Variante „night“ aus github.com/folke/tokyonight.nvim (`colors/storm.lua`, `colors/night.lua`); das Original ist github.com/enkia/tokyo-night-vscode-theme | Original MIT, „Copyright (c) 2018-present Enkia“; die Neovim-Fassung Apache-2.0 ohne Copyright-Zeile. Übernommen sind nur Farbwerte |
| Rosé Pine, Rosé Pine Dawn | `palette.json` in github.com/rose-pine/palette | MIT, „Copyright (c) mvllow“ |

Die 16 Grundfarben des Terminals (M17, `crates/strax-app/src/terminal/palette.rs`) sind die Terminal-Paletten der VS-Code-Themes Dark+ und Light+ (`terminal.ansi*` in `src/vs/workbench/contrib/terminal/common/terminalColorRegistry.ts`, github.com/microsoft/vscode, MIT, „Copyright (c) 2015 - present Microsoft Corporation“); Strax nimmt die dunkle oder helle je nach Helligkeit des Editor-Hintergrunds. Die Farben 16 bis 255 sind xterms Würfel und Graustufen und werden berechnet.

Übernommen sind nur benannte Palettenfarben, keine Werte aus Editor-Fassungen der Themes. Die Auswahl ist eine Palettenfarbe; wo das Theme sie durchscheinend vorsieht (Catppuccin `overlay2`, Solarized, Tokyo Night, Rosé Pine), wird sie zu 18–25 % in den Hintergrund gemischt, weil Theme-Farben in Strax deckend sind. Geprüft am 4. Dezember 2026 gegen die genannten Dateien; der Kern-Test `popular_free_themes_come_with_their_published_palettes` hält Stichproben fest.

## strax-testdata und xtask (nicht im Programm)

| Crate | Lizenz | Zweck |
| --- | --- | --- |
| encoding_rs | s. o. | Windows-1252-Fixture erzeugen |
| strax-testdata | MIT (eigene Crate) | `cargo xtask gen-testdata` schreibt dieselben Fixtures wie die Kern-Tests |
| serde_json 1.0 | MIT oder Apache-2.0; mit serde_core, itoa, memchr und zmij (MIT oder Apache-2.0 bzw. MIT) | `cargo xtask build-grammars` liest die Ausgabe von `cargo metadata`, um die Quellen der Grammatik-Crates zu finden. Steckte als Build-Abhängigkeit von tree-sitter ohnehin im Lockfile |

## Werkzeuge (nicht im Programm)

| Werkzeug | Lizenz | Zweck |
| --- | --- | --- |
| cargo-deny | MIT oder Apache-2.0 | Lizenzen, verbotene Crates und Quellen in der CI prüfen |
| cargo-about | MIT oder Apache-2.0 | `THIRD-PARTY-LICENSES.html` für Releases erzeugen (`cargo about generate about.hbs`) |
| Python 3 mit Pillow (MIT-CMU), potrace (GPL-2.0), rsvg-convert aus librsvg (LGPL-2.1+), rustfmt | – | `assets/logo/generate.py` schreibt Logo, Bildmarke, `logo.rs` und die Programm-Icons in `assets/icon/`. Nur Werkzeuge: Was sie schreiben, sind eigene Dateien unter der Lizenz von Strax, keines der Werkzeuge kommt ins Programm |
| clang und wasm-ld (LLVM, Apache-2.0 WITH LLVM-exception) | – | `cargo xtask build-grammars` übersetzt die Grammatiken nach WebAssembly (`wasm32-unknown-unknown`, ohne C-Bibliothek). Die wenigen C-Header, die die Scanner brauchen, liegen in `xtask/wasm-include/` (eigene, MIT); was sie nur deklarieren, stellt tree-sitters Wasm-Laufzeit bereit. Nicht im Programm |
| WiX Toolset 5.0.2 mit WixToolset.UI.wixext (MS-RL) | – | baut das MSI (`packaging/windows/strax.wxs`, `docs/RELEASE.md`). Die Installationsdialoge (WixUI_Minimal) liegen im MSI, nicht im Programm. Version 5, weil WiX ab Version 6 die Zustimmung zur EULA der „Open Source Maintenance Fee“ verlangt |
| appimagetool 1.9.1 und AppImage-Laufzeit type2-runtime 20251108 (beide MIT) | – | bauen die AppImage (`packaging/linux/package.sh`, Download mit fester SHA-256). Die Laufzeit ist der ausführbare Kopf jeder AppImage-Datei und statisch gegen libfuse3 (LGPL-2.1), squashfuse (BSD-2-Clause), zstd, zlib und mimalloc gelinkt. Sie läuft als eigenes Programm vor Strax, Strax ist nicht mit ihr gelinkt; mit jeder AppImage wird aber LGPL-Code mitverteilt |
| 7-Zip (LGPL-2.1 u. a.), makepkg, updpkgsums und namcap (GPL) | – | packen das portable ZIP für Windows bzw. bauen und prüfen die AUR-Pakete (`packaging/aur/publish.sh`). Nur in der CI |
| winget-releaser (AGPL-3.0) mit Komac (GPL-3.0) | – | öffnet nach einem Release den Pull Request an winget-pkgs (`.github/workflows/publish.yml`). Nur in der CI, sobald eingerichtet |

## Website (`site/`, nicht im Programm)

Die Website (`docs/WEBSITE.md`) ist eine eigene npm-Anwendung. Nichts davon kommt ins Programm; ausgeliefert wird nur, was `npm run build` nach `site/dist` schreibt: HTML, eingebettetes CSS, ein Skript von wenigen Zeilen auf der Startseite, das Skript des Kontaktformulars samt ALTCHA, die zwei Schriften, Logo und Bildschirmfoto. Versionen stehen fest in `site/package.json` und `site/package-lock.json`. Node.js mindestens 22.23.4 (Vorgabe von Astro).

| Paket | Lizenz | Zweck | Größe |
| --- | --- | --- | --- |
| astro 7.4.14 | MIT | erzeugt die statische Seite: eine Vorlage, Daten zur Build-Zeit (neuestes Release über die GitHub-API, Repository aus `Cargo.toml`), kein JavaScript-Framework im Browser | nur beim Bauen. Die Startseite selbst: `index.html` 23 503 Bytes (6 118 mit gzip -9), gemessen am 5. Dezember 2026 |
| @fontsource-variable/inter 5.3.0 | OFL-1.1 | Inter als variable Schrift für die Oberfläche der Seite, selbst ausgeliefert statt von Google Fonts (keine Anfrage an Dritte) | geladen wird nur der Teil für lateinische Schrift: 48 256 Bytes |
| @fontsource-variable/jetbrains-mono 5.3.0 | OFL-1.1 | JetBrains Mono für Zahlen und Messwerte, dieselbe Schrift wie im Programm | lateinisch 40 404 Bytes |
| altcha 3.8.0 | MIT | Spamschutz des Kontaktformulars (`docs/KONTAKT.md`): löst im Browser die Rechenaufgabe des Relays, ohne Dienst eines Dritten, ohne Cookies und ohne Bilderrätsel. Genutzt wird nur der Löser (`altcha/lib`, `solveChallengeWorkers`) mit dem Worker für PBKDF2, nicht das Widget: Das Skript holt die Aufgabe selbst und kann so jede Abweisung durch eine Grenze mit Grund und Uhrzeit anzeigen; Svelte, das im Widget steckt, kommt damit nicht in die Seite | nur auf `/contact/`: Skript 6 561 Bytes (2 934 mit gzip -9) und Worker 3 217 Bytes (1 539), gemessen am 6. Dezember 2026; vorher mit dem Widget 37 600 Bytes mit gzip. Die Startseite lädt beides nicht |

Die Lizenztexte beider Schriften und von ALTCHA liefert die Seite unter `/licenses.txt` mit (`site/src/pages/licenses.txt.ts`); die Schriftdateien selbst tragen nur Copyright und Verweis auf die Lizenz. ALTCHA bringt hash-wasm 4.13.0 (MIT) als Abhängigkeit mit; es dient nur den Verfahren Argon2 und scrypt, die das Relay nicht nutzt, und landet nicht in der Seite.

**Transitive Pakete, nur beim Bauen** (266 im Lockfile, geprüft am 5. Dezember 2026 über die `license`-Felder): fast alle MIT, ISC, Apache-2.0, BSD-2/3-Clause, 0BSD oder CC0-1.0. Abweichend:

| Paket | Lizenz | Woher | Bewertung |
| --- | --- | --- | --- |
| lightningcss (mit plattformeigener Binärdatei) | MPL-2.0 | feste Abhängigkeit von Vite 8, das Astro nutzt | Werkzeug wie potrace oder librsvg oben: läuft beim Bauen, landet nicht in der Seite. Ohne Vite kein Astro |
| sharp mit `@img/sharp-libvips-*` | Apache-2.0, libvips LGPL-3.0-or-later | optionale Abhängigkeit von Astro, wird mit installiert | ungenutzt: `astro.config.mjs` stellt den Bilddienst auf `passthroughImageService`, Bilder gehen unverändert in die Seite |
| lru-cache, sax, common-ancestor-path | BlueOak-1.0.0 | über unstorage, svgo, @astrojs/vite-plugin-astro | freizügig (wie MIT mit Patentklausel), steht aber nicht in der Liste aus `CLAUDE.md`. Nur beim Bauen |

**Ausnahme von der Lizenzregel (Tim, 5. Dezember 2026):** Diese Pakete laufen nur beim Bauen der Website und kommen weder in den Editor noch in die ausgelieferte Seite; deshalb dürfen sie außerhalb der Liste aus `CLAUDE.md` liegen. Für alles, was die Seite ausliefert (Schriften, Bilder, eigener Code), gilt die Regel weiter.

`cargo-deny` sieht die npm-Pakete nicht; eine eigene Prüfung in der CI gibt es dafür nicht. Wer `site/package-lock.json` aktualisiert, prüft die Lizenzen erneut.

## Kontakt-Relay (`site/contact-relay`, nicht im Programm)

Der Dienst hinter den Kontaktformularen (`docs/KONTAKT.md`) läuft auf dem Server von timhaller.de und rellit.de, nicht beim Nutzer, und ist ein eigenes Cargo-Projekt außerhalb des Workspace. Versionen am 5. und 6. Dezember 2026 mit `cargo search` geprüft, alle aktuell. Programm: 4 473 864 Bytes (statisch mit musl, `strip`), gemessen am 6. Dezember 2026; auf dem Server nach einigen Anfragen 3,1 MB Arbeitsspeicher (RSS laut `ps`).

| Crate | Lizenz | Zweck |
| --- | --- | --- |
| axum 0.8 (nur `http1`, `json`, `tokio`) | MIT | HTTP-Server mit Routen, JSON und Größenbegrenzung der Anfragen |
| tokio 1.54 | MIT | asynchrone Laufzeit für Server, SMTP und Signale |
| lettre 0.11 (rustls mit ring, Zertifikate des Systems) | MIT | baut die Mail und schickt sie über SMTP mit TLS, über `sendmail` oder in Dateien. Mit den Zertifikaten des Systems statt `webpki-roots`, dessen Daten unter CDLA-Permissive-2.0 stehen |
| altcha 1.1 | MIT | die offizielle Rust-Bibliothek von ALTCHA (altcha-org) für das Protokoll v2: Aufgaben mit PBKDF2/SHA-256 erzeugen, signieren und Lösungen prüfen. Ersetzt seit dem 6. Dezember 2026 eine eigene Umsetzung von rund 460 Zeilen. Bringt pbkdf2 0.12, hmac 0.12, sha2 0.10, rand 0.10, hex und subtle (BSD-3-Clause) mit |
| hmac 0.12, sha2 0.10 | MIT OR Apache-2.0 | Pseudonyme der Absender für die Grenzen; dieselben Versionen wie in altcha, damit nur eine Fassung im Programm steckt |
| getrandom 0.4 | MIT OR Apache-2.0 | Zufall für Zähler, Schlüssel der Signaturen und der Pseudonyme, direkt vom Betriebssystem |
| base64 0.23, serde 1, serde_json 1, toml 1.2 | MIT OR Apache-2.0 | Lösung aus dem Browser lesen, JSON, Konfigurationsdatei |
| http-body-util 0.1, tower 0.5 (nur für Tests) | MIT | Anfragen in den HTTP-Tests ohne Netzwerk |

**Insgesamt** 123 Crates samt Test- und Build-Abhängigkeiten, laut `cargo deny list` (cargo-deny 0.22.3, 6. Dezember 2026) unter MIT, Apache-2.0, ISC, BSD-3-Clause, Unicode-3.0 und Unlicense, dazu eine Ausnahme: quoted_printable 0.5 (über lettre, für Mail-Texte) steht nur unter 0BSD. 0BSD ist freizügiger als MIT, es verlangt nicht einmal einen Lizenzhinweis, steht aber nicht in der Liste aus `CLAUDE.md`. Das Relay hat deshalb eine eigene Richtlinie `site/contact-relay/deny.toml`, die 0BSD zusätzlich erlaubt; für den Editor bleibt die Liste unverändert. ring steht unter Apache-2.0 und ISC.

Die CI (`.github/workflows/contact-relay.yml`) prüft Lizenzen, Quellen und, anders als beim Editor, auch Sicherheitsmeldungen, weil der Dienst Anfragen aus dem Internet beantwortet.

## Release-Profil

Einstellungen im Workspace-`Cargo.toml`: `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`.

Gemessen am 3. Dezember 2026 unter Linux (x86_64) mit dem Platzhalter-Fenster aus Z1 (iced-Fenster mit einem Text), Größe der Binary in Bytes:

| Profil | Größe |
| --- | --- |
| Cargo-Standard (`lto = false`, 16 Codegen-Units, `panic = "unwind"`, kein Strip) | 21 270 424 |
| getrimmt (wie oben) | 9 793 896 (−54 %) |

Die Wirkung auf die Startzeit misst Z6 mit dem echten Editor.

**regex-syntax und notify auf Größe optimiert (5. Dezember 2026):** Mit der Update-Prüfung (Commits 09c4c44 bis 9d40a2b) wuchs das Programm in der CI unter Linux um 99 680 Bytes auf 23 044 952 Bytes und damit über die damalige Grenze von 23 MB, die der CI-Job „Binary size“ prüfte (seit dem 5. Dezember 2026 30 MB). Seitdem übersetzt das Release-Profil auch regex-syntax und notify mit `opt-level = "s"` (wie wasmtime, siehe „Auf Größe optimiert“ unter strax-core). Beide liegen weder auf dem Weg zum ersten Bild noch beim Tippen: regex-syntax liest nur Muster (Suche, `.gitignore`, Abfragen der Grammatiken), das eigentliche Suchen machen regex-automata und aho-corasick, die bei `opt-level = 3` bleiben; notify reicht nur Dateiänderungen weiter, auf die Strax ohnehin 150 ms Ruhe wartet. Gemessen unter Linux x86_64, Rust 1.100.1, Release, je Variante eigener Build aus demselben Arbeitsordner (Stand 1895236 plus diese Änderung):

| | vorher | regex-syntax und notify mit `"s"` |
| --- | ---: | ---: |
| `strax` (Bytes) | 23 028 256 | 22 864 864 (−163 392) |
| Start bis editierbar, warm, 100 KB, Software auf Xvfb, Median aus 3 × 20 Läufen abwechselnd (ms) | 25,6 / 24,6 / 25,4 | 25,9 / 25,5 / 25,1 |
| Muster übersetzen (`RegexBuilder::build`), Text / `\b(fn\|let\|const)\s+(\w+)\s*=` / Unicode-Klassen, bester Median aus 3 × 201 Läufen (µs) | 87 / 279 / 796 | 89 / 287 / 818 |

Die Startzeit (`cargo xtask bench-startup --renderer software --runs 20 --no-build --binary …`) unterscheidet sich nur im Rauschen; ein Suchmuster übersetzt 2–3 % langsamer, um höchstens 22 µs. Das Muster-Übersetzen ist mit einem eigenen Testprogramm gemessen (regex 1.13.2 mit denselben Features und demselben Release-Profil, regex-syntax mit `opt-level = 3` bzw. `"s"`). Die CI baute dasselbe Programm bisher 16 696 Bytes größer als dieser Arbeitsordner, dort sind also rund 22,88 MB zu erwarten. Nicht eigens gemessen: die Verarbeitung von Dateiereignissen in notify.

## Debug- und Test-Profil

Abhängigkeiten werden auch im Debug-Build mit `opt-level = 2` übersetzt, damit der Editor beim Entwickeln flüssig bleibt, und ohne Debug-Information (`debug = false` für `[profile.dev.package."*"]`). Die eigenen Crates haben nur Zeilentabellen (`debug = "line-tables-only"` für `[profile.dev]`). Das Test-Profil erbt beides. Backtraces nennen in den eigenen Crates weiter Datei und Zeile, in Abhängigkeiten nur noch die Funktion; Variablen zeigt ein Debugger nicht mehr.

So eingestellt seit dem 18. Dezember 2026. Vom 3. bis 18. Dezember hatten die Abhängigkeiten Zeilentabellen und die eigenen Crates die volle Debug-Information, davor alles die volle. Anlass für den zweiten Schritt: Cargo vereinigt die Features der Abhängigkeiten nur über die Pakete, die ein Befehl auswählt. Jede andere Auswahl (`cargo test -p strax-core`, `cargo test -p strax-app`, `cargo test --workspace`, Clippy) ergibt bei manchen Abhängigkeiten andere Features, und Cargo baut alles darüber in neue Ordner, bis hinauf zu den Testprogrammen; alte Kopien löscht es nie. In einem Projekt mit demselben Grafikstapel wuchs `target/debug` so in vier Tagen auf 268 GB, ein einzelnes Testprogramm war dort 1,2 GB groß, davon etwa 950 MB Debug-Information. Darum außerdem immer mit `--workspace` bauen und testen, ein einzelnes Testprogramm mit `cargo test --workspace --test …`. Wird `target/` trotzdem groß, leert `cargo clean --profile dev` nur den Debug-Teil.

Gemessen am 3. Dezember 2026 unter Linux (x86_64), Rust 1.100.1, am Test-Binary der Unit-Tests von strax-core (`cargo test -p strax-core --lib --no-run`, Branch `wasm-grammars`; es enthält wasmtime samt Cranelift und als Dev-Abhängigkeiten die 20 Grammatik-Crates), die eigenen Crates mit voller Debug-Information:

| Debug-Information der Abhängigkeiten | Größe (Bytes) |
| --- | ---: |
| voll (Cargo-Standard) | 329 866 088 |
| nur Zeilentabellen (bis 18. Dezember eingestellt) | 138 142 824 (−58 %) |
| keine (`debug = false`, seit 18. Dezember eingestellt) | 74 816 152 (−77 %) |

Von den 138 MB sind 77 MB Debug-Information (vor allem aus strax-core selbst und dem Code, den es aus Abhängigkeiten erzeugt), 36 MB Konstanten (vor allem die Parse-Tabellen der gelinkten Grammatik-Crates) und 13 MB Code. Die 16 Integrationstests von strax-core waren mit der Einstellung je 83–104 MB groß; zusammen mit allen Abhängigkeiten belegte `cargo test -p strax-core --no-run` 3,4 GB in `target/debug`.

Beide Schritte zusammen gemessen am 18. Dezember 2026 unter Linux (x86_64), Rust 1.100.1, Stand 0.3.0: `cargo test --workspace --no-run` je in einen leeren Zielordner, die alte Einstellung über `--config 'profile.dev.debug=2' --config 'profile.dev.package."*".debug="line-tables-only"'`:

| | bis 18. Dezember | seit 18. Dezember |
| --- | ---: | ---: |
| 68 Testprogramme zusammen (Bytes) | 7 175 489 056 | 1 355 867 056 (−81 %) |
| größtes davon, Unit-Tests von strax-core (Bytes) | 171 130 632 | 89 970 296 (−47 %) |
| Debug-Build des Programms `strax` (Bytes) | 340 947 264 | 95 204 248 (−72 %) |
| `target/debug` insgesamt (Bytes) | 12 241 513 803 | 4 080 407 936 (−67 %) |
| Bauzeit, kalt, 16 Threads, `nice -n 19` (s) | 132 | 106 |

Die Unit-Tests von strax-core schrumpfen am wenigsten: Von den 90 MB sind jetzt 49 MB Konstanten (vor allem die Parse-Tabellen der Grammatik-Crates) und 16 MB Code, nur noch rund 10 MB Debug-Information. Die Bauzeit ist je ein Lauf auf einem nebenbei genutzten Rechner, also nur ein Anhaltspunkt.
