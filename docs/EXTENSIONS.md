# Extensions, API Version 1

Stand: 5. Dezember 2026 (M18). Eine Extension liefert eine andere Ansicht einer Datei, etwa die Bytes in hexadezimaler Schreibweise. Sie ist ein WebAssembly-Modul und läuft abgeschottet in Strax; was sie darf, steht in dieser Schnittstelle und sonst nichts (`docs/KONZEPT-LANG.md`, „Harte Grenzen für Extensions“ und „Warum WebAssembly für Extensions“). Code: `crates/strax-core/src/extension/` (Host), `extensions/hex/` (die Hex-Ansicht als Beispiel).

## Ordner

Eine Extension ist ein Ordner mit zwei Dateien:

```text
hex/
├── extension.toml   was die Extension ist und welche Ansichten sie anbietet
└── extension.wasm   das Modul
```

Strax sucht Extensions erst, wenn jemand eine Ansicht öffnet, in dieser Reihenfolge:

1. `extensions` im Konfigurationsordner (eigene Extensions, oder eine mitgelieferte ersetzen)
2. neben dem Programm `extensions` (Windows, portabel), `../share/strax/extensions` (Linux-Pakete), `../Resources/extensions` (macOS-App), `../extensions` (Entwicklungs-Build in `target/<Profil>/`; `cargo xtask build-extensions` schreibt `target/extensions`)

Gibt es eine Kennung zweimal, gilt der erste Fund. Ordner ohne `extension.toml` werden übergangen, kaputte Manifeste gemeldet.

## `extension.toml`

```toml
id = "hex"            # Kleinbuchstaben, Ziffern, Bindestriche; höchstens 64 Zeichen
name = "Hex"          # was Menschen sehen
version = "1.0.0"
api = 1               # die Version dieser Schnittstelle

[[view]]              # 1 bis 16 Ansichten
id = "hex"
name = "Hex"
bytes_per_line = 16   # nur für bearbeitbare Ansichten, 1 bis 1 024
```

Jeder Fehler kommt mit Zeile. Eine andere `api` als 1 lehnt Strax ab („needs extension API 2; this Strax offers 1“). Unbekannte Schlüssel werden ignoriert.

## Schnittstelle

Das Modul ist ein Kern-WebAssembly-Modul (kein Component Model) für `wasm32`. Es bekommt eine einzige Funktion; alles andere, auch WASI, fehlt, und ein Modul, das mehr verlangt, wird nicht geladen.

**Import:**

| Funktion | Bedeutung |
| --- | --- |
| `strax.read(offset: i64, pointer: i32, length: i32) -> i32` | kopiert bis zu `length` Bytes der Datei ab `offset` in den eigenen Speicher bei `pointer` und gibt zurück, wie viele; ab dem Dateiende 0. Gelesen wird nur die eine Datei, für die die Ansicht geöffnet wurde. Ein negativer Wert oder ein Ziel außerhalb des Speichers beendet die Extension |

**Exporte:**

| Name | Bedeutung |
| --- | --- |
| `memory` | der Speicher des Moduls |
| `strax_view_lines(view: i32, size: i64) -> i64` | Zahl der Zeilen der Ansicht `view` (Stelle im Manifest, ab 0) für eine Datei von `size` Bytes; nicht negativ |
| `strax_view_render(view: i32, size: i64, first: i64, count: i32) -> i64` | die Zeilen ab `first`, höchstens `count` (Strax fragt höchstens 1 024 auf einmal); am Ende der Ansicht weniger. Rückgabe: Adresse der Antwort im Speicher in den oberen 32 Bit, ihre Länge in Bytes in den unteren |

Strax fragt nur die Zeilen ab, die zu sehen sind, und bis zu einen Bildschirm Rand darüber und darunter, höchstens 1 024 Zeilen; beim schnellen Scrollen gilt nur die jeweils neueste Anfrage. Eine Ansicht soll deshalb nur die Bytes lesen, die sie für diese Zeilen braucht.

**Antwort:** je Zeile, Little-Endian: die Länge des Textes in Bytes als `u32`, der Text in UTF-8, dann ein Rollen-Byte je Zeichen, bei einer bearbeitbaren Ansicht danach eine Stelle je Zeichen (siehe unten). Eine Zeile hat höchstens 4 096 Zeichen und keine Steuerzeichen (auch kein Tabulator); mehr Zeilen als verlangt sind ein Fehler. Die Antwort muss bis zum nächsten Aufruf im Speicher stehen bleiben.

**Rollen:** Eine Extension sagt, was ein Zeichen ist, nicht welche Farbe es hat. Die Farben wählt Strax aus dem Theme.

| Byte | Rolle | Gedacht für | Farbe in Strax |
| --- | --- | --- | --- |
| 0 | Text | gewöhnlichen Text | `editor.foreground` |
| 1 | gedämpft | Adressen, Füllung, Nullen | `editor.line_number` |
| 2 | Zahl | Zahlen, Bytes ab 0x80 in der Hex-Ansicht | `syntax.number` |
| 3 | Zeichenkette | Werte aus Text | `syntax.string` |
| 4 | Schlüsselwort | Namen, Überschriften; in der Hex-Ansicht Tab, Zeilenvorschub, Wagenrücklauf | `syntax.keyword` |
| 5 | Sonderzeichen | was auffallen soll: Steuerzeichen, ungewöhnliche Werte | `syntax.tag` |

Die Farbe kann sich mit dem Theme ändern; eine Extension verlässt sich nur auf die Rolle. Warum Sonderzeichen nicht `editor.control_char` nehmen: `docs/DESIGN.md`, „Hex-Ansicht“.

Andere Bytes sind in Version 1 ein Fehler.

### Bearbeitbare Ansichten

Eine Ansicht mit `bytes_per_line` im Manifest ist bearbeitbar: Zeile `n` zeigt die Bytes ab `n × bytes_per_line`. Die Bearbeitung macht Strax selbst; die Extension zeichnet nur. Strax hält Cursor, Änderungen und Rückgängig, schreibt beim Speichern und gibt der Ansicht die geänderten Bytes über `strax.read`; `size` ist dann die Größe mit den Änderungen. Damit der Cursor weiß, wohin er gehört, sagt jedes Zeichen der Antwort, welches Byte es zeigt: eine **Stelle** als `u16` (Little-Endian) je Zeichen, nach den Rollen-Bytes.

| Wert | Bedeutung |
| --- | --- |
| 0 | zeigt kein Byte (Adresse, Abstand) |
| `1 << 14 \| i` | die erste Hex-Ziffer von Byte `i` der Zeile |
| `2 << 14 \| i` | die zweite Hex-Ziffer von Byte `i` |
| `3 << 14 \| i` | Byte `i` als Zeichen |

`i` ist kleiner als `bytes_per_line`; andere Werte sind ein Fehler. Damit man am Ende etwas anhängen kann, hat die Ansicht nach dem letzten Byte eine weitere Zeile (bei einer leeren Datei die einzige), und auch die Plätze fehlender Bytes einer kurzen letzten Zeile tragen ihre Stelle: Dorthin kommt das nächste Byte.

## Grenzen

| Grenze | Wert | Bei Überschreiten |
| --- | --- | --- |
| Rechenbudget je Aufruf (wasmtime-Fuel) | 100 000 000 Einheiten, etwa eine je Befehl und eine je Byte, das `strax.read` liest | Der Aufruf bricht ab. Eine Endlosschleife hält so 239 ms an (Messung: `docs/measurements/results-linux-hex.md`) |
| Speicher | 64 MiB | `memory.grow` gibt −1 zurück; stürzt das Modul danach ab, nennt die Meldung den Speicher |
| Zeilen je Aufruf | 1 024 | Strax fragt nie mehr |
| Antwort | höchstens 4 MiB, Format wie oben | Fehler „answered with …“ |

Jeder Fehler, Absturz (Trap, Panic) oder jede kaputte Antwort beendet nur diese Ansicht. Strax zeigt die Meldung im Tab; Editor und Text bleiben unberührt. Alle Aufrufe laufen in einem eigenen Thread (`crates/strax-app/src/extension_thread.rs`), die Oberfläche wartet nie darauf. Dort entstehen auch die Bytes eines Tabs mit ungespeicherten Änderungen: Die Oberfläche gibt nur einen Schnappschuss des Textes weiter (`SaveSnapshot`, ohne Kopie), der Thread kodiert ihn.

Das Modul wird erst übersetzt, wenn jemand die Ansicht zum ersten Mal öffnet (mit Winch, wie die Grammatiken: die Hex-Ansicht in 7 ms); vor dem ersten Bild geschieht nichts. Die Laufzeit der Extensions hat eine eigene wasmtime-Engine mit Fuel; die der Grammatiken zählt keinen.

## Eine Extension in Rust bauen

Eine Extension ist eine Crate mit `crate-type = ["cdylib"]`, übersetzt für `wasm32-unknown-unknown`. Die Hex-Ansicht in `extensions/hex/` zeigt das Muster: Die Formatierung ist gewöhnlicher Rust-Code mit Unit-Tests, die nativ laufen; nur `src/abi.rs` (die Exporte und `strax.read`) wird allein für `wasm32` übersetzt.

```sh
rustup target add wasm32-unknown-unknown
cargo xtask build-extensions          # schreibt target/extensions/<id>/
```

`build-extensions` übersetzt jede Crate in `extensions/<ordner>` (Paketname `strax-extension-<ordner>`) mit dem Profil `wasm-extension` (Release, auf Größe optimiert), prüft, dass das Modul nur `strax.read` importiert, und legt Manifest und Modul in den Ausgabeordner. Die Hex-Ansicht ist 16 868 Bytes groß.

## Was Version 1 nicht kann

- Nur Ansichten; Seitenpanels, Markierungen am Zeilenrand und Dateiquellen (`ssh://`) aus dem Konzept fehlen noch. Die Markierungen für Git und die Dateien über `ssh://` hat Strax seit dem 9. Dezember 2026 selbst, ohne Extension (`docs/KONZEPT-LANG.md`, „Git und SSH ohne Extension“).
- Bearbeiten heißt Bytes ändern, einfügen und löschen, Byte für Byte; die Extension kann keine eigenen Befehle anbieten (etwa „als Zahl eingeben“).
- Strax bietet in der Oberfläche nur die Ansicht mit der Kennung `hex` an (Werkzeuge › Bytes › Hex editor). Andere Ansichten anderer Extensions werden gefunden und geladen, haben aber noch keinen Platz im Menüband.
- Keine Erlaubnis-Abfrage für Netzwerk oder weitere Dateien: Eine Extension bekommt beides nie.
