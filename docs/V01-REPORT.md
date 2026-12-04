# Bericht: Version 0.1 (Phase 1)

Stand: 4. Dezember 2026. Ziel aus `GOAL.md`: **Das Konzept für Version 0.1 ist testbar umgesetzt.** Dieser Bericht sagt je Meilenstein, was gebaut ist, womit jedes Kriterium geprüft ist (Test, Messung) und was offen bleibt. Am Ende steht, was nur Tim prüfen kann, als konkrete Schritte.

## Kurzfassung

- **Alle 15 Meilensteine sind umgesetzt.** `cargo test --all`: 775 Tests grün, 16 ignoriert (Messungen und die Prüfung der gebauten Grammatiken, beide laufen in der CI eigens). `cargo clippy --all-targets -- -D warnings` und `cargo fmt --all -- --check` sauber.
- **Leistungsziele unter Linux** (Xvfb, Software-Renderer, `docs/measurements/results-linux-v01.md`): Kaltstart 39,5 ms, mit 50 Tabs 41,2 ms, Datei an laufende Instanz 16,0 ms, Tastendruck bis Bild 6,5 ms, 100-MB-Datei 223 ms, Leerlauf mit einer Rust-Datei 37,4 MiB: **erreicht.**
- **Verfehlt:** Programmgröße 22 658 512 Bytes statt unter 20 MB (WebAssembly-Laufzeit für die Grammatiken; Tim hat etwa 23 MB hingenommen, die CI hält 23 000 000 Bytes als Grenze). Leerlauf-Speicher bei einem Text mit vielen Schriftsystemen 111 MiB RSS, davon 78 MiB gelesene Systemschriften im Dateicache; eigener Speicher 13 MiB.
- **Nicht geprüft:** Windows und macOS wurden nie gebaut. Es gibt noch kein GitHub-Repository (Tim: „später“), die Workflows in `.github/workflows/` sind vorbereitet, aber nie gelaufen. Ebenso offen: echte GPU seit M1, VM, Remote Desktop, Gefühl und Optik.
- **Kein Nicht-Ziel verletzt.** Keine Aufgabe ließ sich nur über eine IDE-, KI-, LSP- oder Marktplatz-Funktion lösen.

## Leistungsziele

Messung, Methode und Rohdaten: `docs/measurements/results-linux-v01.md`. Rechner: AMD Ryzen 7 5800X, Arch Linux, Xvfb ohne Compositor; Release-Build, Commit 5036dc6. „GPU“ ist dort wgpu über OpenGL auf llvmpipe, also eine nachgebildete GPU.

| Ziel | Vorgabe | Software | GPU (llvmpipe) | Stand |
| --- | --- | ---: | ---: | --- |
| Kaltstart bis editierbar, 100 KB | < 150 ms | 39,5 ms (warm 28,1) | 181,0 ms (warm 119,5) | erreicht mit Software, der Voreinstellung unter Linux |
| Sitzung mit 50 Tabs, kalt | < 150 ms | 41,2 ms (warm 29,4) | warm 113,8 ms | erreicht |
| Datei öffnen bei laufender Instanz | < 50 ms | 16,0 ms | 16,1 ms | erreicht |
| Tastendruck bis Zeichen sichtbar | < 16 ms Software, < 8 ms GPU | 6,5 ms (p95 ≤ 7,3) | 6,1–6,3 ms (p95 ≤ 7,7) | erreicht; Bildschirm und Eingabe nicht enthalten |
| Tippen an 10 000 Cursorn | < 16 ms | 12,5–13,0 ms (M11) | – | erreicht |
| RAM im Leerlauf, eine Datei offen | < 60 MB | 37,4 MiB (Rust), 25,8 MiB (ASCII), 111,3 MiB (viele Schriftsysteme) | 164,9 MiB | teilweise, siehe oben |
| 100-MB-Datei bis erste Ansicht | < 1 s | 223 ms (kalt 249) | 231 ms | erreicht |
| Programmgröße | < 20 MB | 22 658 512 Bytes | | verfehlt, hingenommen bis 23 MB |
| Vergleich zweier 10-MB-Dateien | < 1 s | 68 ms bis zum Bild mit allen Unterschieden (M13) | – | erreicht |

## Meilensteine

Die Fortschrittsnotizen in `GOAL.md` nennen zu jedem Meilenstein Belege und Messwerte im Einzelnen; hier die Übersicht.

### M1 – Schrift und Start

Umgesetzt: JetBrains Mono eingebettet, iced_graphics gepatcht (`patches/iced_graphics/STRAX-PATCH.md`), Systemschriften erst nach dem ersten Bild, Oberflächenschrift aus einer festen Datei, `--renderer auto` wählt unter Linux Software.

| Kriterium | Stand | Beleg |
| --- | --- | --- |
| Schrift eingebettet, Lizenz in der Lizenzdatei | Test | `release_licenses_carry_the_font_license` |
| Keine Systemschrift vor dem ersten Bild | Test | `system_fonts_are_read_only_when_asked_for` |
| Fehlende Zeichen erst Kästchen, dann neu geformt | Xvfb-Bildschirmfoto | Fortschrittsnotiz M1 |
| Messung warm/kalt, beide Renderer | Messung | `results-linux-software*.md`, `results-linux-gpu*.md` |

### M2 – Einstellungen, Konfigordner, Sitzung

| Kriterium | Stand | Beleg |
| --- | --- | --- |
| `settings.toml` mit allen Schlüsseln, Fehler mit Zeile, Warnung bei Unbekanntem | Test | Kern `settings.rs`, `tests/settings_edit.rs`; App `tests/settings_file.rs` (7) |
| Einstellungen als Tab, Änderungen ohne Neustart, notify nach dem ersten Bild | Test und Xvfb | `opening_the_settings_the_first_time_writes_the_template` |
| Sitzungszustand getrennt im Datenordner | Test | `tests/session.rs` (18), `tests/persistence.rs` (7) |

### M3 – Mehrfachcursor und Zwischenablage (Kern)

| Kriterium | Stand | Beleg |
| --- | --- | --- |
| Jede Zeile der Tastentabelle als Kern-Befehl | Test | `crates/strax-core/tests/multi_cursor.rs` (46) |
| Wortsprünge, Auswahl, Ein-/Ausrücken, Enter an jedem Cursor; Verschmelzen; ein Undo-Schritt | Test | dieselbe Datei, `tests/editing.rs` |
| 10 000 Cursor, ein Zeichen | Messung | Kern 4,2 ms (`results-linux-multicursor.md`), mit Bild 12,5–13,0 ms (`results-linux-m11.md`) |

### M4 – Automatisches Schließen (Kern)

| Kriterium | Stand | Beleg |
| --- | --- | --- |
| Alle Kriterien des Konzepts, Regeln als Daten, auch mit drei Cursorn | Test | `tests/auto_close.rs` (47) |
| Kontext aus tree-sitter (String, Kommentar, eingebettete Sprache) | Test | `a_fresh_tree_gives_the_document_its_context`, `a_tree_of_an_older_text_is_not_used_for_the_context` |

### M5 – Zeilenenden, Zeichensatz, Einrückung (Kern)

| Kriterium | Stand | Beleg |
| --- | --- | --- |
| Zeilenenden anzeigen, gemischt erkennen, umwandeln als ein Undo-Schritt | Test | `tests/line_endings.rs` (11) |
| Zeichensatz: BOM, UTF-16 ohne BOM, chardetng, Windows-1251, Shift_JIS, „Neu öffnen mit“, „Speichern mit“, Ablehnung mit Zeile und Spalte | Test | `tests/encodings.rs` (8), `tests/files.rs` (15) |
| Ungültige Bytes als `�`, Warnung, Speichern nur mit Bestätigung | Test | `tests/files.rs` |
| Einrückung erkennen und umstellen | Test | `tests/indentation.rs` (9) |

### M6 – Suchen, Ersetzen, Werkzeuge, Makros (Kern)

| Kriterium | Stand | Beleg |
| --- | --- | --- |
| Suche Text/Regex, Optionen, Zähler, Ersetzen mit `$1` als ein Undo-Schritt | Test | `tests/search.rs` (13) |
| In Dateien suchen: Hintergrund, Abbruch, `.gitignore`, Binärdateien | Test und Messung | `tests/folder_search.rs` (24), `results-linux-folder-search.md` |
| Zeilen-Werkzeuge, Kommentare je Sprache | Test | `tests/lines.rs` (20) |
| Text-Werkzeuge, Base64, URL, JSON mit exakten Zahlen | Test | `tests/transform.rs` (39), `tests/transform_command.rs` (6) |
| Makros, auch mit mehreren Cursorn | Test | `tests/macros.rs` (5) |

### M7 – Syntax mit tree-sitter

Umgesetzt mit Grammatiken als WebAssembly-Ordnern, zur Laufzeit geladen und ohne `unsafe` erweiterbar (Tims Entscheidung); übersetzt mit Winch statt Cranelift (Speicher, `results-linux-syntax.md`).

| Kriterium | Stand | Beleg |
| --- | --- | --- |
| 20 Sprachen, Erkennung über Endung, Name, Shebang, manuell wählbar | Test | `src/syntax/tests.rs`, `src/language.rs`, `tests/built_grammars.rs` (CI mit gebauten Grammatiken) |
| Inkrementell im Hintergrund, nur sichtbarer Ausschnitt, Größengrenze 1 MiB | Test und Messung | `crates/strax-app/tests/syntax_thread.rs` (5), `results-linux-syntax.md` |
| Kontext für Tipp-Regeln | Test | siehe M4 |
| Programmgröße < 20 MB, Parse-Zeit 100 KB | Messung | 100 KB 13–104 ms je Sprache; Größe **verfehlt** (siehe oben) |

### M8 – Vergleich (Kern)

| Kriterium | Stand | Beleg |
| --- | --- | --- |
| Myers auf Zeilen, Wörter und Zeichen, Leerraum und Groß-/Kleinschreibung, Block übernehmen, Abbruch mit Zeitlimit | Test | `tests/diff.rs` (52) mit erschöpfenden und zufälligen Minimalitätsprüfungen |
| Zwei 10-MB-Dateien mit 1000 Änderungen unter 1 s | Messung | 14,3–40,5 ms (`results-linux-diff.md`) |

### M9 – Tabs, Fenster, Single-Instance, Wiederherstellung

| Kriterium | Stand | Beleg |
| --- | --- | --- |
| Nur der aktive Tab lädt; Strg+Tab MRU, Strg+Bild, Strg+W, Strg+Umschalt+T, keine Duplikate | Test | `tests/tabs.rs` (20), `tests/keys.rs` (26) |
| Mehrere Fenster | Xvfb | Fortschrittsnotiz M9 |
| Single-Instance unter 50 ms | Test und Messung | `tests/single_instance.rs` (15); 16,0 ms |
| Wiederherstellung nach Absturz | Test und Xvfb (`kill -9`) | `tests/recovery.rs` (7) |
| Datei-Dialoge, Abfrage bei Ungespeichertem | Xvfb (Abfrage); Dialoge **nur von Tim prüfbar** | rfd über xdg-portal ist unter Xvfb nicht sichtbar |

### M10 – Oberfläche nach DESIGN.md

| Kriterium | Stand | Beleg |
| --- | --- | --- |
| Kopfzeile, Datei-Menü, Menüband mit allen freigegebenen Gruppen, einklappbar, Tooltips, KeyTips, Tastaturfokus, Vektor-Icons | Test und Xvfb | `ribbon.rs` (Tests dort), `tests/keys.rs` |
| Tabs oben/links/rechts mit allen Zuständen und Gesten | Test und Xvfb | `tests/tabs.rs` |
| Statusleiste, jedes Feld öffnet seine Auswahl | Xvfb | Fortschrittsnotiz M10 |
| Dialoge für Ungespeichertes und Fehler | Xvfb | Fortschrittsnotiz M10 |
| Eigene Titelleiste geprüft, Entscheidung begründet | Dokument | `docs/DESIGN.md`, „Offene Punkte“: vorerst nativ |
| Kaltstart mit und ohne Menüband, Grenze 5 ms | Messung | 2,4 ms (`results-linux-m10.md`) |

### M11 – Editor-Widget

| Kriterium | Stand | Beleg |
| --- | --- | --- |
| Syntaxfarben, unsichtbare Zeichen in allen Modi, Kästchen mit Tooltip | Test und Xvfb | `highlights.rs`, `tests/invisibles.rs` (10) |
| Mehrere Cursor, Alt+Klick, Spaltenauswahl, passende Klammer | Test | `tests/brackets.rs` (9), Editor-Tests in `src/editor/` |
| Suchleiste mit Zähler, Optionen, Ersetzen, Gehe zu Zeile | Test und Xvfb | `search_bar.rs`, `app/search.rs` |
| Schrift-Zoom | Test und Messung | Zoomschritt 6,9 ms |
| Cursorform, Blinken, Remote-Modus | Test | `remote.rs` |
| Zoom, Scrollen in 100 MB, 10 000 Cursor unter 16 ms | Messung | 6,9 / 6,1–6,6 / 12,5–13,0 ms (`results-linux-m11.md`) |

### M12 – Themes

| Kriterium | Stand | Beleg |
| --- | --- | --- |
| Hell, dunkel, hoher Kontrast mit Kontrastregeln | Test | `tests/themes.rs` (20), `built_in_themes_keep_the_contrast_rules` |
| `extends`, live neu geladen, Fehler mit Zeile, Hell/Dunkel nach System | Test und Xvfb | Fortschrittsnotiz M12 |
| Mehrkosten eigenes Theme und eigene Schrift | Messung | 0,2 ms bzw. 0 ms vor dem ersten Bild (`results-linux-m10.md`) |

### M13 – Vergleichsansicht

| Kriterium | Stand | Beleg |
| --- | --- | --- |
| `strax --diff a b`, auch an eine laufende Instanz | Test und Xvfb | `tests/session.rs`, `tests/single_instance.rs` |
| Mit Datei, aktivem Tab, gespeicherter Fassung, Zwischenablage | Xvfb; Datei-Dialog **nur von Tim prüfbar** | Fortschrittsnotiz M13 |
| Nebeneinander, synchron, Platzhalter, Wort-/Zeichenmarken, Übersicht, F7 | Test | `tests/compare.rs` (27) |
| Live editierbar, Block übernehmen, Optionen, Hinweis bei Zeilenenden/Zeichensatz | Test | `tests/compare.rs`, Kern `tests/diff.rs` |
| Erstes Bild wie normal, Unterschiede ≤ 50 ms danach | Messung | 0 bzw. 23,5 ms danach; erstes Bild 4–6 ms später als ein normaler Start (`results-linux-m13.md`) |

### M14 – Ordner, Dateibaum, Schnellöffnen, In Dateien suchen

| Kriterium | Stand | Beleg |
| --- | --- | --- |
| Dateibaum in eigener Spalte, geschlossen, lädt beim Aufklappen, `.gitignore` | Test und Messung | `tests/file_tree.rs` (19), `tests/folder.rs` (10); Start mit Baum 28,3 ms |
| Schnellöffnen (Strg+P) mit unscharfer Suche | Test und Messung | `tests/quick_open.rs` (11), `tests/fuzzy.rs` (13); 86–99 ms bei 50 000 Dateien |
| In Dateien suchen mit Ergebnisliste, Klick öffnet die Fundstelle | Test und Messung | `tests/find_in_files.rs` (11); 107 MB in 63–85 ms (`results-linux-m14.md`) |

### M15 – Messen, README, Bericht

| Kriterium | Stand | Beleg |
| --- | --- | --- |
| Alle Leistungsziele neu gemessen (Linux, beide Renderer), Sitzung mit 50 Tabs | Messung | `docs/measurements/results-linux-v01.md` |
| README in erster Fassung | Dokument | `README.md` mit Bildschirmfotos hell und dunkel (`docs/images/`) |
| Dieser Bericht | Dokument | `docs/V01-REPORT.md` |
| CI deckt neue Tests und Messungen ab | vorbereitet, **nie gelaufen** | `ci.yml`: Tests, Grammatiken und „Build from source“ auf drei Systemen, Linkprüfung, Lizenzen, Größengrenze; `bench.yml`: Start, 100 MB, 50 Tabs, Vergleich, zweite Instanz, Bildzeiten |

## Bekannte Fehler und offene Punkte

Fehler:

- **GPU-Renderer stürzt ab statt zurückzufallen**, wenn wgpu beim Einrichten der Fläche einen Fehler meldet. Gefunden mit `WGPU_BACKEND=gl` auf X11 neben einer Wayland-Sitzung: wgpu wählt die Wayland-Plattform von EGL und scheitert am X11-Fenster (Panic „Invalid surface“). Ohne diese Variable betrifft es Linux-Nutzer nicht; unter Windows ist es ungeprüft.
- **Oberste Zeile halb verdeckt**, wenn eine Sitzung mit gescrollter Ansicht wiederhergestellt wird.
- **Leerlauf-Speicher bei vielen Schriftsystemen:** Die Schriftersetzung liest in 747 Systemschriften hinein (78 MiB im Dateicache).
- **Kursive Kommentare direkt nach Code ohne Leerzeichen** (`x;//c`) erscheinen in falschem Stil: cosmic-text 0.15 formt ein ASCII-Wort in einem Stück.
- **Ligaturen** gelten nur in reinen ASCII-Zeilen (Folge des iced_graphics-Patches).
- **Remote-Modus:** Das Textfeld der Suchleiste blinkt weiter (iceds eigenes `text_input`).
- Spaltenauswahl misst Kästchen für Steuerzeichen nicht mit; die Klammersuche zählt Klammern in Strings und Kommentaren mit.

Offene Entscheidungen für Tim (`docs/DESIGN.md`, „Offene Punkte“):

- Die Karte von „In Dateien suchen“ schiebt den Text nach unten, damit kein Treffer verdeckt ist.
- Strg+Umschalt+F ohne Ordner tut nichts (Knopf grau); Strg+B fragt dann nach einem Ordner. Soll „In Dateien suchen“ das auch tun?
- Vergleich: Optionen im Kopf nur mit der Maus erreichbar; Pfeile der Mittelleiste und Chevrons unter 40 px; die Seite ohne Fokus hebt ihre Zeile weiter hervor; `↔` im Tab-Namen unruhig; Vergleiche kommen nach einem Neustart nicht wieder; eigene Seiten (gespeicherte Fassung, Zwischenablage) ohne Wiederherstellungskopie.
- Software-Renderer ohne Schatten (tiny-skia beachtet den Ausschnitt beim Schatten nicht); ein eigener Patch an iced_tiny_skia würde das beheben.
- Remote-Erkennung erkennt kein lokales VNC und keine VMs unter Windows und macOS; dort hilft `remote_mode = "on"`.
- In Dateien suchen überspringt versteckte Dateien, Baum und Schnellöffnen zeigen sie.
- „Weiter suchen“ (F3) durchsucht das Dokument im Oberflächen-Thread; bei 100 MB mit seltenen Treffern ungemessen.

## Prüfanleitung für Tim

Was ein Test auf Xvfb nicht zeigen kann. Bauen wie in der README beschrieben (`cargo build --release`, `cargo xtask build-grammars`).

### Gefühl

1. `testdata/generated/log-100k.log` öffnen (`cargo xtask gen-testdata`) und schnell tippen, einmal mit `--renderer software`, einmal mit der GPU. Dann in einer Datei mit 10 000 Zeilen Strg+Umschalt+L auf ein häufiges Wort und tippen: Ist eine Verzögerung spürbar?
2. In `log-100mb.log` mit `show_invisibles = "all"` mit dem Rad scrollen und die Bildlaufleiste ziehen. Strg+Rad: Bleibt die Zeile unter der Maus stehen?
3. Mehrere Cursor: Alt+Klick, Umschalt+Alt+Ziehen, Ziehen mit der mittleren Taste. Nimmt GNOME oder KDE Alt+Ziehen für das Fensterverschieben weg?
4. Vergleich (`strax --diff` mit zwei Fassungen einer echten Datei): gemeinsames Scrollen mit Rad und waagerecht ruhig? Pfeile der Mittelleiste ohne Zielen zu treffen? F7/Umschalt+F7 von verschiedenen Stellen, auch direkt nach dem Tippen; auf beiden Seiten tippen, mit Strg+S von beiden Seiten speichern, nach dem Übernehmen eines Blocks rückgängig machen.
5. Dateibaum und Karte: Ist jederzeit klar, wohin getippt wird? Tippen darf im Baum nicht im Text landen, Strg+S muss trotzdem speichern. Strg+P in einem großen Repository: Kommt die Liste schnell genug, finden drei, vier Buchstaben die Datei?

### Optik

1. Hell, dunkel, hoher Kontrast je 10 Minuten mit einer echten Datei: Stört eine Farbe, ist etwas zu blass? Im Vergleich: Sind Platzhalter, Zeilenfarben und Zeichenmarken auf einen Blick zu unterscheiden?
2. Cursor: Blinkrhythmus; Blockcursor (`cursor_shape`) mit umgekehrtem Buchstaben; das Zeilenende-Zeichen überdeckt den Blockcursor am Zeilenende.
3. Klammer-Kästchen, Farben der Suchtreffer, Tooltip der Kästchen; Suchleiste und ihr Schatten in hell und dunkel; rückt der Text, wenn der Cursor oben steht und die Leiste aufgeht?
4. Tabs oben, links, rechts mit 15 Dateien: Ziehen, Mittelklick, Kontextmenü, Doppelklick auf die freie Leiste, `●` wird beim Überfahren zu `×`. Findet man links oder rechts schneller als oben?
5. `font_family = "Consolas"` (oder eine andere installierte Schrift): Stört der Wechsel von JetBrains Mono nach etwa 20 ms? Eine fehlende Schrift muss den Dialog zeigen.
6. Menüband nach einer Woche: noch benutzt oder nur noch die Kürzel?

### Windows

1. Bei 100 % und 150 % Skalierung: Icons scharf, Größen stimmig, verglichen mit Notepad++ und VS Code? Mit der Maus länger über Menüband-Knöpfen bleiben: Die Karte darf nicht dunkler werden (die GPU zeichnet Schatten). Snap-Layouts am Maximieren-Knopf gehen noch.
2. Alt antippen zeigt KeyTips; V, T, L schiebt die Tabs nach links. `@` und `€` mit AltGr im Editor dürfen keine KeyTips zeigen; Alt+F4 schließt weiter. Strg+/ auf deutscher Tastatur: kommentiert es?
3. Statusleiste: jedes Feld öffnet seine Auswahl; Zeichensatz bietet „Neu öffnen mit“ und „Speichern mit“; eine Datei mit gemischten Zeilenenden zeigt orange „Gemischt“.
4. Themes: „Wie das System“, dann Windows zwischen hell und dunkel umschalten: Strax folgt sofort. Eine Theme-Datei mit `extends` speichern: Farben ändern sich ohne Neustart; ein kaputter Wert zeigt Datei und Zeile.
5. Datei-Dialoge Öffnen, Speichern unter, Ordner öffnen und Werkzeuge › Vergleichen › Mit Datei: erscheinen sie, sind sie übersetzt?
6. Im Explorer in einem aufgeklappten Ordner Dateien anlegen, umbenennen, löschen: Der Baum folgt nach etwa 0,2 s.
7. Mit laufendem Strax `strax --diff a b` und `strax datei` aus einem Terminal: öffnet es im laufenden Fenster?
8. Messen: `cargo xtask gen-testdata`, dann `cargo xtask bench-startup --runs 20` (DirectX 12) und `cargo xtask bench-startup --runs 20 --renderer software`, `cargo xtask bench-single-instance --runs 20`. Ergebnisse landen in `docs/measurements/`.

### macOS

1. Strg+F2 zeigt KeyTips, Cmd+F1 klappt das Menüband ein; die Tastenbelegung folgt Cmd statt Strg.
2. Wie unter Windows Punkt 4 und 8 (Metal statt DirectX 12).
3. Eigene Titelleiste mit Ampel über der Kopfzeile wäre hier der erste Schritt (`docs/DESIGN.md`); vorher ansehen, wie die native Leiste wirkt.

### VM und Remote Desktop

1. Strax über RDP und in einer VM starten. Unter Linux wird die VM erkannt: kein Blinken, keine Schatten, keine Animationen. Unter Windows wird nur RDP erkannt; in einer Windows-VM `remote_mode = "on"` setzen und prüfen, dass es wirkt.
2. Software-Renderer über RDP: Wirkt Strax ohne Schatten (nur Ränder) ruhig und fertig? Reagieren Überfahren und Tooltips flüssig? Mausrad scrollt drei Zeilen je Raste?
3. Erstes Bild von `strax --diff` über RDP, und ob `↔` im Tab-Namen sauber aussieht.
4. Spaltengrößen von Baum und Karten bei 150 % über RDP.
