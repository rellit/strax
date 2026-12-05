# GOAL – Version 0.1

Ziel: **Das Konzept für Version 0.1 ist testbar umgesetzt.** Jede Funktion aus `docs/KONZEPT-LANG.md` (Abschnitte „Must-have-Funktionen für Version 0.1“ und „Phase 1: Version 0.1“) und die Oberfläche aus `docs/DESIGN.md` sind gebaut. Ihre Kriterien sind durch einen Test oder eine Messung geprüft. Was nur Tim beurteilen kann, steht als konkreter Prüfschritt im Bericht.

Vorgänger: der Spike (`docs/spike/GOAL-SPIKE.md`, Bericht `docs/SPIKE-REPORT.md`). Nicht Teil dieses Ziels: Phase 2 (Extensions, Git, Hex, SSH) und Phase 3 (Dateien über 1 GB, Screenreader, Installer, Updates). Ausnahme: Am 5. Dezember 2026 hat Tim das Terminal (M17) sowie Extension-API und Hex-Ansicht (M18) vorgezogen.

## Entscheidungen von Tim (3. Dezember 2026)

- Umfang: Phase 1 komplett.
- Dateibaum: eigene Spalte, standardmäßig geschlossen, getrennt von der Tab-Spalte.
- Menüband-Kandidaten: alle freigegeben, also Zeilen (Duplizieren, Löschen, Sortieren, Groß/klein), Kommentare, Text-Werkzeuge, Umwandeln (Base64, URL-Kodierung, JSON formatieren), In Dateien suchen und Makros.
- JetBrains Mono wird mitgeliefert. Vor dem ersten Bild durchsucht Strax keine Systemschriften; dafür wird iced_graphics gepatcht.
- Nicht freigegeben und deshalb nicht gebaut: Zeilenumbruch und abschaltbare Zeilennummern (`docs/DESIGN.md`: „Kandidat zu bestätigen“).

## Arbeitsweise

- Reihenfolge M1 bis M15. Kern-Logik entsteht testgetrieben in `strax-core`, die Oberfläche danach in `strax-app`.
- Kriterien aus dem Konzept gelten wörtlich. Wo ein Meilenstein „Kriterien aus …“ sagt, wird jedes dort genannte Kriterium als Test oder Messung umgesetzt und in der Fortschrittsnotiz mit Testname oder Ergebnisdatei belegt.
- Oberflächen-Verhalten wird headless mit `iced_test` geprüft, soweit es ohne Fenster geht; der Rest Ende-zu-Ende auf Xvfb (`docs/spike/e2e-xvfb.py` als Vorlage).
- Startzeit nach jedem Oberflächen-Meilenstein mit `cargo xtask bench-startup` gegenprüfen. Wird sie schlechter, steht der Grund mit Messwert in der Fortschrittsnotiz.
- Nach jedem Meilenstein: Checkboxen abhaken, Fortschrittsnotiz (2–5 Zeilen: was, Belege, Auffälligkeiten), Commit im Format aus `CLAUDE.md`.

## Meilensteine

### M1 – Schrift und Start

- [x] JetBrains Mono (Regular, Italic, Bold, Bold Italic; OFL-1.1) ist ins Programm eingebettet. Lizenztext liegt im Repository und kommt in die Lizenzdatei für Releases.
- [x] iced_graphics ist gepatcht (`patches/iced_graphics`, eingebunden per `[patch.crates-io]`): Die Schriftdatenbank beginnt ohne Systemschriften. Ein Hintergrund-Thread lädt sie nach dem ersten Frame und zählt die Version hoch. Der Unterschied zum Original ist dokumentiert.
- [x] Oberflächenschrift: die Systemschrift (Segoe UI, SF Pro, Linux-Standard), geladen als eine Datei über feste Pfade je Plattform. Fehlt sie, gilt die eingebaute Schrift.
- [x] Zeichen, die der Editorschrift fehlen, erscheinen zuerst als Kästchen. Sobald die Systemschriften geladen sind, werden die betroffenen Zeilen neu geformt.
- [x] `--renderer auto` wählt unter Linux Software (Empfehlung aus dem Spike). Windows und macOS bleiben bei wgpu, bis dort gemessen ist.
- [x] Messung warm und kalt, ASCII und `utf8-100k.txt`, beide Renderer. Ziel: kalt mit Software unter 150 ms.

**Prüfen:** Ergebnisdateien unter `docs/measurements/`; Test, dass vor dem ersten Frame keine Systemschrift geladen ist.

### M2 – Einstellungen, Konfigordner, Sitzungszustand

- [x] `settings.toml` im Konfigordner (über etcetera) mit allen Einstellungen aus dem Konzept und Standardwerten: `renderer`, `theme`, `theme_light`, `theme_dark`, `tab_position`, `show_invisibles`, `auto_close`, `auto_close_tags`, `default_eol`, Einrückung, Schrift, Zoom-Schritte usw. Ein Fehler in der Datei führt zu Standardwerten und einer Meldung mit Zeile; unbekannte Schlüssel ergeben eine Warnung.
- [x] Datei › Einstellungen öffnet die Datei als Tab. Änderungen wirken ohne Neustart; die Dateibeobachtung (notify) startet erst nach dem ersten Frame.
- [x] Getrennt davon ein Sitzungszustand im Datenordner: offene Tabs, aktiver Tab, Cursor und Scrollposition je Tab, Zoom, Menüband eingeklappt, zuletzt geöffnete Dateien, zuletzt benutzte Zeichensätze.

**Prüfen:** Kern-Tests für Lesen, Standardwerte, Fehlermeldung mit Zeile, Sitzung schreiben und lesen.

### M3 – Kern: Mehrfachcursor und Zwischenablage

- [x] Kriterien aus `docs/KONZEPT-LANG.md`, Abschnitt „Mehrfachcursor, Kopieren und Einfügen wie in VS Code“: jede Zeile der Tastentabelle als Kern-Befehl mit Test.
- [x] Wortsprünge, Auswahl erweitern, Einrücken und Ausrücken, Enter mit Einrückung, jeweils an jedem Cursor.
- [x] Überlappende Auswahlen verschmelzen. Ein Tastendruck ist ein Undo-Schritt, Undo stellt die Cursor wieder her.
- [x] Messung im Kern: 10 000 Cursor, ein Zeichen tippen.

### M4 – Kern: Automatisches Schließen

- [x] Kriterien aus `docs/KONZEPT-LANG.md`, Abschnitt „Automatisches Schließen …“: Regeln je Format als Daten, alle genannten Formate, alle Kriterien als Tests (Tastenfolge → Text und Cursor), auch mit drei Cursorn.

### M5 – Kern: Zeilenenden, Zeichensatz, Einrückung

- [x] Kriterien aus den Abschnitten „Zeilenenden anzeigen und umwandeln“ und „Zeichensatz erkennen, anzeigen, umwandeln“, darunter chardetng, Windows-1251, Shift_JIS, UTF-16 ohne BOM, „Neu öffnen mit“, „Speichern mit“ und Ablehnung mit Zeile und Spalte.
- [x] Ungültige Bytes erscheinen als `�`, das Dokument trägt eine Warnung, und Speichern verlangt eine Bestätigung.
- [x] Einrückung erkennen (Leerzeichen mit Breite oder Tabs) und umstellen.

### M6 – Kern: Suchen, Ersetzen, Zeilen- und Text-Werkzeuge, Makros

- [x] Suche als Text oder regulärer Ausdruck, mit Groß-/Kleinschreibung und ganzem Wort; Treffer zählen; nächster und vorheriger Treffer. Ersetzen einzeln oder alle, mit Gruppen (`$1`); „Alle ersetzen“ ist ein Undo-Schritt.
- [x] In Dateien suchen über einen Ordner: im Hintergrund und abbrechbar, `.gitignore` wird beachtet, Binärdateien übersprungen.
- [x] Gehe zu Zeile; Zeilen duplizieren, löschen, sortieren, Groß/klein; Zeile und Block kommentieren je Sprache.
- [x] Text-Werkzeuge: Duplikate entfernen, Leerzeichen am Zeilenende entfernen, Leerzeilen entfernen. Umwandeln: Base64 und URL-Kodierung in beide Richtungen, JSON formatieren (behält Reihenfolge und Zahlen exakt).
- [x] Makros: Befehlsfolge aufnehmen und abspielen, auch mit mehreren Cursorn.

### M7 – Kern: Syntax mit tree-sitter

- [x] 20 Sprachen und Formate (Liste in der Fortschrittsnotiz). Erkennung über Dateiendung, Dateinamen und Shebang; manuell wählbar.
- [x] Inkrementelles Parsen nach jeder Änderung, im Hintergrund. Hervorgehoben wird nur der sichtbare Ausschnitt. Über einer Größengrenze gibt es keine Syntaxhervorhebung (Grenze gemessen und begründet).
- [x] Kontext für das automatische Schließen: Text, String, Kommentar, Tag, eingebettete Sprache (`<script>`, `<style>`).
- [x] Gemessen: Programmgröße mit allen Grammatiken (< 20 MB) und Parse-Zeit für 100 KB.

### M8 – Kern: Vergleich

- [x] Kriterien aus `docs/KONZEPT-LANG.md`, Abschnitt „Zwei Dateien vergleichen“, für den Kern: Myers auf Zeilen; zweiter Durchgang auf Wort- und Zeichenebene; Leerraum und Groß-/Kleinschreibung ignorierbar; Block übernehmen; abbrechbar mit Zeitlimit.
- [x] Eigenschaftstests (minimal, rekonstruiert B aus A); Messung mit zwei 10-MB-Dateien und 1000 Änderungen unter 1 s.

### M9 – App: Tabs, Fenster, Single-Instance, Wiederherstellung

- [x] Kriterien aus `docs/KONZEPT-LANG.md`, Abschnitt „Tabs“, außer der Darstellung (M10): Beim Start wird nur der aktive Tab geladen; Strg+Tab in MRU-Reihenfolge, Strg+Bild auf/ab, Strg+W, Strg+Umschalt+T mit Cursorposition; Duplikate werden vermieden.
- [x] Mehrere Fenster; Datei › Neues Fenster.
- [x] Single-Instance: Ein zweiter Aufruf schickt die Pfade an die laufende Instanz. Messung: unter 50 ms.
- [x] Wiederherstellung: Ungespeicherte Tabs werden im Hintergrund gesichert und nach Absturz oder Beenden wiederhergestellt.
- [x] Datei-Dialoge Öffnen, Speichern unter, Ordner öffnen; Abfrage bei ungespeicherten Änderungen.

### M10 – App: Oberfläche nach `docs/DESIGN.md`

- [x] Kopfzeile mit Datei-Menü und Menüband mit allen beschlossenen und freigegebenen Gruppen. Das Menüband ist einklappbar (Strg+F1) und zeigt Tooltips mit Tastenkürzel. KeyTips über Alt; Pfeil- und Tab-Taste bewegen den Fokus. Icons sind Vektorpfade.
- [x] Tabs oben, links oder rechts mit Form, Hover, `●`/`×`, Ordner bei gleichen Namen, Mittelklick, Ziehen, Kontextmenü, Liste aller Tabs und Doppelklick für einen neuen Tab.
- [x] Statusleiste mit allen Feldern; jedes öffnet seine Auswahl.
- [x] Dialoge für ungespeicherte Änderungen und Fehlermeldungen.
- [x] Eigene Titelleiste geprüft; die Entscheidung ist mit Begründung dokumentiert.
- [x] Messung: Kaltstart mit und ohne Menüband. Mehr als 5 ms Mehrkosten bedeuten: nach dem ersten Frame nachzeichnen.

### M11 – App: Editor-Widget vollständig

- [x] Syntaxfarben; unsichtbare Zeichen in allen Modi; Steuer- und Unicode-Kästchen mit Tooltip. Kriterien aus „Unsichtbare Zeichen anzeigen“.
- [x] Mehrere Cursor und Auswahlen; Alt+Klick; Spaltenauswahl mit Umschalt+Alt+Ziehen und mittlerer Maustaste; passende Klammer.
- [x] Suchleiste nach DESIGN.md mit Trefferzähler, Optionen und Ersetzen; Treffer werden hervorgehoben; Gehe zu Zeile.
- [x] Schrift-Zoom: Kriterien aus „Schrift-Zoom“.
- [x] Cursorform und Blinken aus dem Theme; Remote-Modus (keine Animationen, Schatten, Blinken), erkannt oder per Einstellung.
- [x] Messungen: Zoomschritt, Scrollen in der 100-MB-Datei mit `show_invisibles = "all"`, 10 000 Cursor tippen (Ziel jeweils unter 16 ms mit Software).

### M12 – App: Themes

- [x] Hell, dunkel und hoher Kontrast eingebaut mit den Werten aus DESIGN.md. Ein Test rechnet die Kontrastregeln nach.
- [x] Kriterien aus „Themes: Farben, Schriften, Darstellung“: Theme-Dateien mit `extends`, live neu geladen, Fehlermeldung mit Zeile, `theme_light`/`theme_dark` nach System. Mehrkosten eines eigenen Themes und einer eigenen Schrift gemessen.

### M13 – App: Vergleichsansicht

- [x] Kriterien aus „Zwei Dateien vergleichen“ für die Oberfläche: `strax --diff a b`; Vergleich mit Datei, aktivem Tab, gespeicherter Fassung und Zwischenablage; nebeneinander und synchron mit Platzhaltern; Wort- und Zeichenmarkierung; Übersichtsleiste; F7/Umschalt+F7; beide Seiten live editierbar; Block übernehmen; Optionen; Hinweis bei Zeilenenden und Zeichensatz.
- [x] Messung: erstes Bild wie bei einem normalen Start, Unterschiede spätestens 50 ms danach.

### M14 – App: Ordner, Dateibaum, Schnellöffnen, In Dateien suchen

- [x] Datei › Ordner öffnen zeigt den Dateibaum in einer eigenen Spalte (standardmäßig geschlossen, umschaltbar). Er lädt Ordner erst beim Aufklappen und beachtet `.gitignore`.
- [x] Schnellöffnen (Strg+P) mit unscharfer Suche über den Ordner.
- [x] In Dateien suchen mit Ergebnisliste; Klick öffnet die Fundstelle.

### M15 – Messen, README, Bericht

- [x] Alle Leistungsziele erneut gemessen (Linux, beide Renderer), dazu eine Sitzung mit 50 Tabs (Ziel: Kaltstart unter 150 ms). Ergebnisse unter `docs/measurements/`.
- [x] README in erster Fassung nach `docs/KONZEPT-LANG.md`, Abschnitt „README und Auftritt auf GitHub“.
- [x] Bericht `docs/V01-REPORT.md`: Umsetzung je Meilenstein, Status jedes Kriteriums (Test, Messung oder offen), Messwerte und Prüfanleitung für Tim (Gefühl, Optik, Windows, macOS, VM, RDP).
- [x] CI-Workflows decken die neuen Tests und Messungen ab.

### M16 – Logo, Einstellungsdialog, Themes, eigene Titelleiste

Nach Tims Rückmeldung zur fertigen Oberfläche (4. Dezember 2026): Das Logo steht fest und gibt das Blau vor; das Logo ist der Menüknopf; Einstellungen bekommen neben der Datei einen Dialog; Theme und Tab-Position gehören in die Einstellungen, nicht ins Menüband; verbreitete freie Themes, auf jeden Fall Catppuccin; nach Möglichkeit eine eigene Titelleiste.

- [x] Logo als Vektordateien (`assets/logo`), in der Kopfzeile in den Farben des Themes, im README hell und dunkel. Hell und Dunkel nehmen ihren Akzent aus dem Blau des Logos.
- [x] Das Logo ist der Menüknopf; der Knopf „Datei“ entfällt.
- [x] Einstellungsdialog (Strg+, und Menü › Einstellungen), jede Änderung steht sofort in `settings.toml`.
- [x] Reiter Ansicht geht in Start auf; Theme und Tab-Position nur noch im Dialog; kein Knopf Hell/Dunkel mehr.
- [x] Menüband neu verteilt, nachdem Start 1700 px breit geworden war: Ansicht wieder als Reiter (Anzeigen, Schriftgröße, Vergleichen), Sortieren und Groß/klein in Werkzeuge › Text, Knöpfe ohne eigene Wirkung gestrichen; jeder Reiter höchstens 986 px (`docs/DESIGN.md`, „Reiter und Inhalte“).
- [x] Vergleichen-Knöpfe mit Beschriftung „Compare with …“.
- [x] Dateibaum vom Menüband bis zur Statusleiste, die Tableiste nur über dem Text.
- [x] In Dateien suchen ohne geöffneten Ordner, mit Ordnerwahl.
- [x] 14 verbreitete freie Themes, darunter alle vier von Catppuccin; Quellen und Lizenzen dokumentiert.
- [x] Eigene Titelleiste mit Minimieren, Maximieren und Schließen; Grenzen dokumentiert.
- [x] Startzeit und Programmgröße gegen den Stand vor M16 gemessen.

### M17 – Terminal je Tab

Auftrag von Tim (5. Dezember 2026): „Baue eine Terminalsicht ein. Die soll es pro Tab geben. Sie startet im Verzeichnis der Datei, bei ungespeicherten im Home. Das Terminal darf nativ hinein, wenn es in die Anforderungen passt, sonst als Wasm.“

Entscheidung: **nativ.** Ein Terminal braucht eine Pseudokonsole (PTY unter Unix, ConPTY unter Windows) und startet Prozesse; beides kann ein Wasm-Modul in der Sandbox nicht, der Host müsste es ohnehin bauen. Die Emulation in Wasm schöbe jedes Ausgabe-Byte über die Sandbox-Grenze, und zeichnen darf eine Extension nicht (`docs/KONZEPT-LANG.md`, „Harte Grenzen für Extensions“). Die Anforderungen hält die native Lösung: Vor dem ersten Bild geschieht nichts, die Pseudokonsole entsteht erst beim Öffnen; die Emulation (vt100, MIT) ist klein, die Pseudokonsole ist eigener Code über `libc` und `windows-sys`, die schon Abhängigkeiten sind.

- [x] Ansicht › Anzeigen › Terminal und Strg+J (macOS: Cmd+J; zusätzlich Strg+`, wo die Tastatur es hat) öffnen unter dem Text des aktiven Tabs ein Terminal und geben ihm die Tastatur. Ist es offen und hat die Tastatur, schließt dieselbe Taste es; hat der Text die Tastatur, holt sie das Terminal nach vorn.
- [x] Jeder Tab hat sein eigenes Terminal. Ein Tab-Wechsel zeigt das Terminal des neuen Tabs (oder keines); das des alten läuft weiter. Schließen des Tabs beendet seine Shell; `exit` in der Shell schließt das Terminal.
- [x] Arbeitsverzeichnis: der Ordner der Datei des Tabs; ein Tab ohne Datei (ungespeichert) startet im Home-Verzeichnis. Fehlt der Ordner, gilt ebenfalls Home.
- [x] Shell: `terminal_shell` in `settings.toml`, sonst `$SHELL` bzw. `/bin/sh` (macOS als Login-Shell), unter Windows PowerShell, sonst `%COMSPEC%`. `TERM=xterm-256color`.
- [x] Startzeit unverändert: Vor dem ersten Bild entsteht keine Pseudokonsole, kein Thread, keine Shell. Gemessen gegen den Stand vor M17.
- [x] Die Ausgabe der Shell wird in einem Hintergrund-Thread geparst; Eingaben gehen über einen eigenen Schreib-Thread. Das Tippen im Editor wartet nie auf die Shell.
- [x] Darstellung: 16, 256 und Echtfarben (die 16 Grundfarben passend zu hellem oder dunklem Theme), fett, kursiv, unterstrichen, invertiert, breite Zeichen, Cursor, zweiter Bildschirm (less, vim, htop), Rückblick mit dem Mausrad.
- [x] Größe: Spalten und Zeilen folgen der Fläche (SIGWINCH bzw. `ResizePseudoConsole`); die Trennlinie zum Text lässt sich ziehen.
- [x] Tasten wie xterm (Pfeile auch im Anwendungsmodus, Pos1/Ende, Bild, F1–F12, Strg+Buchstabe, Alt als Escape-Präfix). Kopieren einer Mausauswahl mit Strg+Umschalt+C (macOS Cmd+C), Einfügen mit Strg+Umschalt+V (macOS Cmd+V), als „bracketed paste“, wenn die Shell es verlangt. Antworten auf Statusanfragen (Cursorposition, Geräteattribute).
- [x] Tests: Arbeitsverzeichnis je Fall, Shell-Wahl, Tastenkodierung, Antworten auf Statusanfragen, Farbtabelle; Ende-zu-Ende unter Unix eine echte Shell im PTY (`pwd`, Größenänderung mit `stty size`, Ende mit `exit`).

### M18 – Extension-Host und Hex-Ansicht als Wasm-Extension

Ebenfalls Auftrag von Tim (5. Dezember 2026): „Hex-Viewer als Wasm-Plugin ebenfalls entwickeln.“ Das zieht aus Phase 2 die Extension-API und die Hex-Ansicht vor (ohne Hex-Bearbeitung).

Entscheidung Laufzeit: **wasmtime mit Winch**, wie für die Grammatiken. wasmtime ist schon im Programm, wasmi wäre eine zweite Laufzeit (`docs/KONZEPT-LANG.md`, „Offene Entscheidungen“).

- [ ] Extension-API Version 1 im Kern (`strax_core::extension`): ein Ordner je Extension mit `extension.toml` (Kennung, Name, Version, API-Version, angebotene Ansichten) und `extension.wasm`. Gesucht wird wie bei den Grammatiken im Konfigordner und neben dem Programm (`extensions`).
- [ ] Grenzen technisch erzwungen: Ein Modul bekommt als einzige Funktion `strax.read` (Bytes der einen Datei, für die die Ansicht geöffnet wurde), kein WASI, kein Netz, keine anderen Dateien. Rechenbudget (Fuel) je Aufruf und Speichergrenze; Überschreiten, Trap oder kaputte Antwort beendet nur die Extension und erscheint als Meldung.
- [ ] Nichts davon vor dem ersten Bild: Ordner werden erst gelesen und Module erst übersetzt, wenn jemand eine Ansicht öffnet. Aufrufe laufen in einem eigenen Thread; die Oberfläche wartet nie.
- [ ] Eine Ansicht liefert Zeilen mit Rollen je Zeichen (gedämpft, Zahl, Text, Sonderzeichen …), keine Farben und keine Bilder; die Farben wählt Strax aus dem Theme. Die Oberfläche fragt nur die sichtbaren Zeilen ab.
- [ ] Hex-Extension `extensions/hex` (Rust, `wasm32-unknown-unknown`, MIT): Versatz, 16 Bytes in zwei Gruppen, ASCII-Spalte; Null-Bytes und nicht druckbare Zeichen hervorgehoben. Gebaut von `cargo xtask build-extensions`, ausgeliefert mit den Paketen.
- [ ] Ansicht › Anzeigen › Hex schaltet den aktiven Tab zwischen Text und Hex. Gezeigt werden die Bytes der Datei auf der Platte; bei ungespeicherten Änderungen oder ohne Datei die Bytes, die Speichern schreiben würde. Eine 100-MB-Datei wird nicht ganz gelesen, nur die sichtbaren Bytes.
- [ ] Eine Binärdatei öffnet mit Hinweis und Knopf „Show as hex“ statt nur mit einer Fehlermeldung (offenes Kriterium aus `docs/KONZEPT-LANG.md`, „Beispiel: Feature ‚Datei öffnen‘“).
- [ ] Tests: Manifest lesen und Fehler mit Zeile; Host mit kleinen Testmodulen (Endlosschleife → Fuel, Speicher → Grenze, Trap, kaputte Antwort, Lesen außerhalb der Datei); Hex-Formatierung als Unit-Tests der Extension; Ende-zu-Ende mit der gebauten `extension.wasm` (in der CI).
- [ ] Gemessen: Programmgröße vorher/nachher, erstes Öffnen der Hex-Ansicht (Übersetzen) und Scrollen in einer 100-MB-Datei.

**Fertig, wenn:** alle Checkboxen abgehakt oder als Blocker dokumentiert sind, `cargo test --all` grün ist und `docs/V01-REPORT.md` vorliegt.

---

## Fortschritt

**M1 (3. Dezember 2026):** JetBrains Mono ist eingebettet, iced_graphics gepatcht (`patches/iced_graphics/STRAX-PATCH.md`), die Oberflächenschrift kommt aus einer Datei (hier Adwaita Sans), die Systemschriften lädt ein Thread nach dem ersten Frame (hier 456 ms kalt, unsichtbar für den Start). Belege: Tests `system_fonts_are_read_only_when_asked_for` und `release_licenses_carry_the_font_license` (`crates/strax-app/src/fonts.rs`); Xvfb-Bildschirmfoto mit Thai, Devanagari und Arabisch nach dem Nachladen geprüft. Messung Linux, 20 Läufe, `utf8-100k.txt`, Median bis editierbar: Software warm 58,8 ms, kalt 80,8 ms (vorher etwa 411 ms); GPU warm 91,6 ms, kalt 120,3 ms; `auto` = Software, 61,8 ms; RSS mit Software 24,4 MiB (`docs/measurements/`). Programmgröße 11 701 752 Bytes (+1,1 MB Schrift). Ohne installierte CJK-Schrift bleiben CJK-Zeichen Kästchen; das ist richtig so.

## Blocker

- **Windows und macOS ungeprüft (4. Dezember 2026):** Strax wurde nur unter Linux benutzt und gemessen. Seit dem 4. Dezember 2026 läuft die CI im Repository `rellit/strax`: Build, Clippy und Tests sind unter Windows und macOS grün. Vorher scheiterten sie an einer Clippy-Regel im Windows-Code und an Annahmen der Tests (Zeilenende LF bei Texten ohne Zeilenumbruch, ein Familienname je Schrift, Apple Events mit Text statt Datei). Die Pakete von 0.1.0 sind gebaut und veröffentlicht, aber auf Windows und macOS noch nicht gestartet; `bench.yml` ist noch nicht gelaufen. Bis dahin gelten die Prüfschritte in `docs/V01-REPORT.md` und die offenen Punkte in `docs/RELEASE.md`.

**M3 (3. Dezember 2026):** Mehrfachcursor und Zwischenablage im Kern: neue Befehle `ToggleCursor`, `AddCursorAbove/Below`, `AddNextOccurrence`, `SkipOccurrence`, `SelectAllOccurrences`, `CursorsAtLineEnds`, `ColumnSelect`, `UndoCursor`, `SingleCursor`, `Paste`, `Cut`, `Indent`/`Outdent`, Wortsprünge und Wort löschen; `Document::copy` liefert Text, Teile und „ganze Zeilen“. Transaktionen liegen jetzt in `transaction.rs` mit Positionsabbildung für beliebige Änderungslisten. Belege: 45 Tests in `crates/strax-core/tests/multi_cursor.rs` mit eigener Notation (`|` Cursor, `[…|` Auswahl), je Zeile der Tastentabelle einer. Messung: 10 000 Cursor, ein Zeichen tippen, Kern 4,2 ms Median (`docs/measurements/results-linux-multicursor.md`); das Bildzeit-Ziel prüft M11. Tab rückt jetzt mit der Einrückung des Dokuments ein (Standard vier Leerzeichen), der Spike-Test wurde angepasst.

**M4 (3. Dezember 2026):** Automatisches Schließen im Kern (`autoclose.rs` mit Regeldaten je Sprache, `enter.rs`, `markup.rs`, `context.rs`). Jede Taste ergibt je Cursor einen Plan; alle Pläne eines Tastendrucks sind eine Transaktion und damit ein Undo-Schritt. Belege: 46 Tests in `crates/strax-core/tests/auto_close.rs`, alle Kriterien des Konzepts plus Regeln für JSON, Markdown (Codeblock, Listen, Aufgaben), C-artige Sprachen (`/**`), Python (`"""`, Einrücken nach `:`), YAML, TSX und reinen Text; verknüpftes Umbenennen von Tags auch mit drei Cursorn. Der Kontext kommt bis zur Anbindung von tree-sitter (M7) aus einer Abtastung der Zeile bzw. bei HTML/XML von höchstens 64 KB davor. Latenz je Tastendruck in 100 KB HTML: Kern 0,6–5,1 ms im Median (`docs/measurements/results-linux-autoclose.md`, unter Last durch parallele Builds). Nebenbei behoben: Spracherkennung schnitt erste Zeilen mitten im Zeichen.

**M8 (3. Dezember 2026):** Vergleichs-Kern in `crates/strax-core/src/diff.rs`: Myers in linearem Speicher auf Zeilen (gemeinsamer Anfang und Schluss abgeschnitten, nur einseitig vorkommende Zeilen aus der Suche genommen), zweiter Durchgang auf Wörtern und Graphem-Clustern, Leerraum (Zeilenende / überall) und Groß-/Kleinschreibung ignorierbar, Block übernehmen als Zeilengrenzen-Bearbeitung, Abbruch per Flag und Zeitlimit (dann `exact = false`, das Ergebnis rekonstruiert B trotzdem). Belege: 41 Tests in `crates/strax-core/tests/diff.rs`, darunter erschöpfende und zufällige Minimalitätsprüfungen gegen eine LCS-Tabelle. Messung: zwei 10-MB-Dateien mit 1000 Änderungen 14,3 ms (Log) bzw. 40,5 ms (repetitiver Code) im Median, 100 KB unter 0,3 ms (`docs/measurements/results-linux-diff.md`). Zeilen aus der Rope holen, Hintergrund-Thread und Ansicht folgen in M13.

**M5 (3. Dezember 2026):** Zeilenenden, Zeichensatz und Einrückung im Kern. Die Zählung der Zeilenenden bleibt bei jeder Änderung aktuell (Nachzählen nur um Änderungen, die CR oder LF berühren können); `Command::ConvertLineEndings` baut den Text in einem Durchgang neu und legt die alte Rope in den Undo-Schritt; `first_deviating_line` springt zur ersten abweichenden Zeile. Erkennung in der Reihenfolge BOM, UTF-16-Muster, gültiges UTF-8, chardetng über höchstens das erste MiB; „geraten“ (`EncodingOrigin::is_guess`) nur für UTF-16 ohne BOM und Altzeichensätze. `Document::open_with_encoding` („Neu öffnen mit“), `set_encoding` („Speichern mit“, Undo-Schritt, Ablehnung mit Zeile und Spalte), `SaveError::LossyDecode` plus `allow_lossy_save`, `TextEncoding::all` und `from_name` für die Auswahlliste. Undo stellt Zeichensatz, Zeilenende und Einrückung nur bei Schritten wieder her, die sie geändert haben. `Indentation::Tab` heißt jetzt `Tabs(Breite)`; `detect_indentation` und `Command::ConvertIndentation` (Ebenen bleiben erhalten). Belege: `tests/line_endings.rs` (10), `tests/encodings.rs` (7), `tests/indentation.rs` (9), `tests/files.rs` mit Windows-1251 und Shift_JIS als neuen Testdateien. Messung: 100-MB-Datei umwandeln 174–188 ms, Undo 1 µs; Raten 3,5 ms bei 100 KB, 35 ms ab 1 MiB (`docs/measurements/results-linux-encodings.md`). chardetng plus M5-Code: +100 840 Bytes.

**M7 (3. Dezember 2026):** Syntax mit tree-sitter 0.27 für 20 Sprachen: Bash, C, C++, C#, CSS, Go, HTML, Java, JavaScript, JSON, Markdown, PHP, Python, Ruby, Rust, SQL, TOML, TypeScript (mit TSX), XML, YAML; Erkennung über Endung, Dateiname und Shebang (`language.rs`), manuell über `Document::set_language` (Auswahl in der Statusleiste mit M10). Die Grammatiken sind nicht ins Programm gelinkt, sondern WebAssembly-Ordner (`cargo xtask build-grammars`), zur Laufzeit geladen, erweiterbar ohne `unsafe`; übersetzt mit Winch, alle Dokumente teilen einen `SyntaxParser`. Ein Syntax-Thread (startet nach dem ersten Bild) parst inkrementell und liefert Spans nur für die sichtbaren Zeilen plus 40; über 1 MiB keine Hervorhebung (gemessen und begründet in `docs/measurements/results-linux-syntax.md`). Der Kontext für Tipp-Regeln kommt aus dem aktuellen Baum, sonst aus der Zeilenabtastung (`a_fresh_tree_gives_the_document_its_context`). Belege: 72 Syntax-Tests (`src/syntax/tests.rs`, nativ und mit `STRAX_GRAMMARS` gegen die Wasm-Ordner), `tests/built_grammars.rs`, `crates/strax-app/tests/syntax_thread.rs` (5), Xvfb-Bildschirmfoto mit Rust-Datei. Messung (Linux, Release): 100 KB parsen 13–104 ms (Markdown), neu parsen nach einem Zeichen 0,2–9,3 ms (YAML), 60 Zeilen hervorheben unter 1 ms, erstes Öffnen einer Sprache 23–187 ms im Hintergrund. **Größe: Syntax kostet 8,3 MB, das Programm läge bei rund 21,9 MB und verfehlt „< 20 MB“;** Tim hat mit der Wahl von WebAssembly etwa 23 MB hingenommen. Grammatik-Ordner 36 MB auf der Platte (1,6 MB mit xz).

**M11 (3. Dezember 2026):** Editor-Widget vollständig, aufgeteilt in `crates/strax-app/src/editor/` (Zeichnen, Geometrie, Eingabe, Formung). Syntaxfarben aus den Spans des Syntax-Threads; veraltete Spans wandern mit den Änderungen mit, damit beim Tippen nichts flackert (`highlights.rs`, Tests dort). Unsichtbare Zeichen in allen vier Modi, Kästchen für Steuer- und Unicode-Zeichen mit Tooltip aus `describe_char` nach 500 ms, Strg+Umschalt+8 schaltet um. Alt+Klick, Spaltenauswahl mit Umschalt+Alt+Ziehen und mittlerer Maustaste, passende Klammer (Kern `brackets.rs`, `tests/brackets.rs`). Suchleiste mit Zähler im Hintergrund, Optionen, Ersetzen, Gehe zu Zeile; Treffer nur im sichtbaren Bereich markiert (`search_bar.rs`, `app/search.rs`). Zoom 50–400 % in `zoom_step`-Schritten, Strg+Rad hält die Zeile unter der Maus. Cursorform und Blinken aus dem Theme (Blinken endet nach 10 s Ruhe); Remote-Modus per Einstellung oder Erkennung (`remote.rs`: SSH, RDP unter Windows, X2Go, XRDP, entferntes `DISPLAY`, VMs unter Linux; nicht erkennbar: lokales VNC, VMs unter Windows/macOS). Messung (Xvfb, Release, 3 × 200 Schritte, `docs/measurements/results-linux-m11.md`), Software-Median: Zoomschritt 6,9 ms, Scrollen in 100 MB mit allen unsichtbaren Zeichen 6,1–6,6 ms, Tippen an 10 000 Cursorn 12,5–13,0 ms (p95 ≤ 15,8 ms, ein Einzelwert 16,3 ms unter Last). Dafür nötig: Der iced_graphics-Patch fasst mehr als drei Schadensbereiche zu einem zusammen (vorher 81 bzw. 96 ms je Bild). Startzeit: gemessen nach dem Merge mit M10 (siehe dort).

**M10 (3. Dezember 2026):** Kopfzeile mit Datei-Menü (mit zuletzt geöffneten Dateien) und Menüband aus Daten (`ribbon.rs`), nur beschlossene und freigegebene Gruppen; Strg+F1 klappt ein, ein eingeklapptes Menüband öffnet sich über dem Text, Tooltips mit Name, Kürzel des laufenden Systems und Zustand, KeyTips nur bei allein getipptem Alt (macOS: Strg+F2), Pfeil- und Tab-Taste bewegen den Fokus, Icons als SVG-Pfaddaten über iceds `canvas` (+81 136 Bytes). Tabs oben, links, rechts mit Form, Hover, `●`/`×`, Ordnerhinweis bei gleichen Namen, Mittelklick, Ziehen, Kontextmenü, Liste aller Tabs, Doppelklick für einen neuen Tab (`tests/tabs.rs`); die Tab-Spalte ist fest 236 px breit. Statusleiste: jedes Feld öffnet seine Auswahl und ruft Kern-Befehle. Dialoge für ungespeicherte Änderungen und Fehler (Theme, fehlende Schrift, gescheiterte Umwandlung). Titelleiste: vorerst nativ auf allen Systemen, Begründung in `docs/DESIGN.md` (rahmenlos verlöre unter Windows Größenänderung am Rand und Snap-Layouts). Zwischenablage und Tastenbelegung je System wie VS Code (Tabelle in `docs/KONZEPT-LANG.md`). Startzeit (Xvfb, Software, 20 Läufe, Median bis editierbar, `docs/measurements/results-linux-m10.md`): warm 27,8 ms, kalt 48,3 ms mit offenem Menüband; das Menüband kostet 2,4 ms und bleibt im ersten Bild (Grenze 5 ms). M11 hat den Kaltstart um 4,7 ms verlängert, fast ganz vor `main` (größeres Programm, jetzt 21 925 424 Bytes). Der Software-Renderer zeichnet keine Schatten, sondern 1-px-Ränder: tiny-skia beachtet beim Schatten den Ausschnitt nicht, die Fläche dunkelte bei jedem Hover nach.

**M12 (3. Dezember 2026):** Hell, dunkel und hoher Kontrast aus den Kern-Paletten (`theme.rs`, Kontrastregeln im Kern-Test `tests/themes.rs`). Theme-Dateien in `<Konfiguration>/themes` mit `extends`, nach dem ersten Bild per notify live neu geladen; Probleme als Dialog mit Datei und Zeile. `theme_light`/`theme_dark` folgen dem System: Windows und macOS über `iced::system::theme`, Linux über das xdg-desktop-portal (`gdbus`, nach dem ersten Bild, ohne Portal gilt `theme`). Mehrkosten gemessen: eigenes Theme 0,2 ms (Rauschen), eigene Schrift vor dem ersten Bild 0 ms (sie erscheint, sobald die Systemschriften gelesen sind: warm 20 ms, kalt 383 ms; bis dahin JetBrains Mono, eine fehlende Schrift meldet ein Dialog). Bildschirmfotos aller drei Themes mit Menüband, Suchleiste, Syntaxfarben und Statusleiste auf Xvfb geprüft.

**M14 (3. Dezember 2026):** Datei › Ordner öffnen zeigt den Dateibaum in einer eigenen Spalte gegenüber den Tabs, standardmäßig zu, Strg+B und Ansicht › Anzeigen › Dateibaum schalten ihn, der Zustand steht je Fenster in der Sitzung. Ordner werden erst beim Aufklappen gelesen (`folder_entries`, `.gitignore`), ein nicht rekursiver notify-Wächter folgt nur den gezeigten Ordnern; Tastatur: Pfeile, Rechts/Links, Bild, Pos1/Ende, Enter, Esc (`tests/file_tree.rs`, 18). Schnellöffnen (Strg+P) rankt die Dateiliste eines Hintergrund-Threads mit `rank_matches` und markiert die Treffer-Buchstaben farbig; ohne Ordner die zuletzt geöffneten Dateien (`tests/quick_open.rs`, 11). In Dateien suchen (Strg+Umschalt+F) im Hintergrund mit Abbruch, wachsender Trefferzahl und den Optionen der Suchleiste; Enter oder Klick öffnet die Fundstelle markiert; Grenze 10 000 Treffer (`tests/find_in_files.rs`, 15). Messung (Xvfb, Software, `docs/measurements/results-linux-m14.md`): Start mit wiederhergestelltem Ordner und offenem Baum warm 28,3–28,4 ms gegen 27,9–28,1 ms ohne (die Spalte wird im ersten Bild gezeichnet, damit der Text nicht springt); Strg+P bis zur ersten Liste bei 50 000 Dateien 86–99 ms, mit der letzten Liste 10 ms; In Dateien suchen über 107 MB in 63–85 ms, erster Treffer nach 8 ms. Programm +478 208 Bytes. Offen: Die Trefferkarte schiebt den Text nach unten; Strg+Umschalt+F ohne Ordner tut nichts (der Knopf ist grau).

**M13 (3. Dezember 2026):** Ein Vergleich ist ein Tab „a ↔ b“, dessen Seiten die offenen Tabs selbst sind: Tippen ändert den Tab, Strg+S speichert ihn, Schließen einer Seite schließt den Vergleich; gespeicherte Fassung (links) und Zwischenablage bekommen eine eigene Seite im Vergleichs-Tab. `strax --diff a b` lädt beide Dateien vor dem ersten Bild nebeneinander und geht auch an eine laufende Instanz (`tests/session.rs`, `tests/single_instance.rs`). Werkzeuge › Vergleichen mit Datei, aktivem Tab (auch im Tab-Kontextmenü), gespeicherter Fassung und Zwischenablage. Zeilen beider Seiten stehen in gemeinsamen Reihen mit Platzhaltern, gemeinsam gescrollt; Wort- und Zeichenmarkierung, Übersichtsleiste, F7/Umschalt+F7, Block übernehmen mit den Pfeilen der Mittelleiste oder Alt+→/Alt+← als ein Undo-Schritt, Leerraum und Groß-/Kleinschreibung im Kopf, Hinweis bei unterschiedlichen Zeilenenden oder Zeichensätzen. Der Vergleich läuft in einem Hintergrund-Thread, eine neuere Anfrage gewinnt (`tests/compare.rs`, 27; Kern `tests/diff.rs`). Nebenbei behoben: Frisch geladene Dokumente haben alle Revision 0, darum konnte ein Tab nach dem Wechsel die geformten Zeilen, die Klammer oder die Suchtreffer des anderen zeigen; Caches hängen jetzt an `Document::identity()` plus Revision. Messung (Xvfb, Software, 20 warme Läufe, `docs/measurements/results-linux-m13.md`): erstes Bild 100 KB normal 27,6 ms, `--diff` 32,0 ms mit den Unterschieden schon im ersten Bild; 10 MB normal 38,5 ms, `--diff` 44,3 ms, Unterschiede 23,5 ms danach (p95 24,5), 1000 Unterschiede exakt. Das erste Bild wartet nicht auf den Vergleich; die 4–6 ms gegenüber dem normalen Start kostet das Zeichnen zweier Textflächen und der Leisten in Software. Offen: Die Optionen im Kopf sind nur mit der Maus erreichbar, Pfeile und Chevrons liegen unter 40 px, Vergleiche kommen nach einem Neustart nicht wieder, eigene Seiten haben keine Wiederherstellungskopie (DESIGN.md, „Offene Punkte“).

**M15 (4. Dezember 2026):** Alle Leistungsziele neu gemessen mit Commit 5036dc6 auf Xvfb, Software und wgpu über llvmpipe (`docs/measurements/results-linux-v01.md`): Kaltstart 100 KB 39,5 ms (warm 28,1), Sitzung mit 50 Tabs kalt 41,2 ms, Datei an laufende Instanz 16,0 ms, Tastendruck bis Bild mit einem Cursor in 100 KB Rust 6,5 ms (p95 ≤ 7,3), 100-MB-Log 223 ms, Leerlauf mit einer Rust-Datei 37,4 MiB, Programm 22 658 512 Bytes (verfehlt, hingenommen bis 23 MB). Neu gefunden: Ein Text mit vielen Schriftsystemen hält im Leerlauf 111 MiB, fast alles Systemschriften im Dateicache, die die Schriftersetzung liest (eigener Speicher 13 MiB); mit `WGPU_BACKEND=gl` auf X11 neben einer Wayland-Sitzung stürzt der GPU-Renderer ab, statt auf Software zurückzufallen; nach dem Wiederherstellen einer gescrollten Ansicht ist die oberste Zeile halb verdeckt. README in erster Fassung mit Bildschirmfotos hell und dunkel, Messtabelle mit Links auf die Rohdaten, Nicht-Zielen, „Build from source“ und Tastenkürzeln. `docs/V01-REPORT.md` mit Status jedes Kriteriums und Prüfanleitung für Tim. CI: Grammatiken und genau die Build-Befehle der README auf allen drei Systemen, Linkprüfung mit lychee; `bench.yml` misst zusätzlich 50 Tabs, `--diff` mit 10 MB, die zweite Instanz und einen Tastendruck an einem Cursor und sammelt die Ergebnisse jetzt aus `docs/measurements/`. Keiner der Workflows ist bisher gelaufen (siehe Blocker).

**M2 (3. Dezember 2026):** `settings.toml` im Konfigordner über etcetera (überschreibbar mit `STRAX_CONFIG_DIR`/`STRAX_DATA_DIR`), Standardwerte aus der Vorlage, Fehler mit Zeile als Hinweiszeile, unbekannte Schlüssel als Warnung (Kern: `tests/settings` in `settings.rs`; App: `tests/settings_file.rs`, 7). Strg+, legt die Datei aus der Vorlage an und öffnet sie als Tab (`opening_the_settings_the_first_time_writes_the_template`); notify startet nach dem ersten Bild und lädt nach 150 ms Ruhe neu (auf Xvfb geprüft). Sitzungszustand im Datenordner mit Tabs, aktivem Tab, Cursor, Scrollzeile, Zoom, Menüband eingeklappt, zuletzt geöffneten Dateien und Zeichensätzen (`tests/session.rs` 13, `tests/persistence.rs` 6). Einstellungen und Sitzung lesen kostet 0,1–0,2 ms. `renderer`, `restore_session` und `single_instance` wirken erst beim nächsten Start.

**M9 (3. Dezember 2026):** `iced::daemon` mit mehreren Fenstern (Strg+Umschalt+N), Tab-Modell mit MRU-Reihenfolge, Leistenreihenfolge und Stapel geschlossener Tabs mit Cursor (`tests/tabs.rs` 17, `tests/keys.rs` 13); beim Start wird nur der aktive Tab geladen. Single-Instance über TCP auf 127.0.0.1 mit Token und Instanzdatei 0600 (`tests/single_instance.rs` 12). Wiederherstellungskopien alle 2 s im Hintergrund, Hot Exit, nach `kill -9` kommen Text und Cursor zurück (`tests/recovery.rs` im Kern, Xvfb). Abfrage Speichern/Nicht speichern/Abbrechen auf Xvfb geprüft; die rfd-Dialoge (xdg-portal, ohne GTK) sind übersetzt, aber unter Xvfb ohne Portal nicht sichtbar: Prüfschritt für Tim. Messung (Xvfb, Software, warm, `docs/measurements/results-linux-m9.md`): editierbar nach 23,6 ms (vorher 61,4 ms; iced liefert das nächste Bild früher, Ursache nicht untersucht), Sitzung mit 50 Tabs 25,8 ms, zweiter Aufruf bis der Tab gezeigt wird 18,1 ms (p95 30,8 ms, Ziel < 50 ms). Programm +884 560 Bytes (notify +288 856, rfd +126 696).

**M6 (3. Dezember 2026):** Suche als Text oder regulärer Ausdruck (regex-Crate, Größenlimit 16 MiB) mit Groß-/Kleinschreibung und ganzem Wort, Trefferzahl, nächster/vorheriger Treffer, Ersetzen einzeln und alle mit `$1` als ein Undo-Schritt (`tests/search.rs`, 13). In Dateien suchen (`search_folder`, Crate `ignore`): `.gitignore` nur innerhalb eines Repositorys wie Git und ripgrep, Binärdateien nach den ersten 16 KiB übersprungen, Abbruch vor jeder Datei, jedem Treffer und zwischen 4-MB-Stücken großer Dateien (`tests/folder_search.rs`, 23); 2 000 Dateien mit 51 MB in 29,9 ms (tmpfs) bzw. 31,7 ms (btrfs), warmer Cache (`docs/measurements/results-linux-folder-search.md`). Gehe zu Zeile, Zeilen duplizieren/löschen/sortieren, Groß/klein, Zeilen- und Blockkommentar je Sprache, Duplikate/Leerzeichen am Zeilenende/Leerzeilen entfernen (`tests/lines.rs`, 20). Umwandeln Base64, URL-Kodierung, JSON formatieren mit exakt erhaltenen Zahlen und Schlüsselreihenfolge (`tests/transform.rs`, 39), als `Command::Transform` auf Auswahlen oder den ganzen Text, ein Undo-Schritt, bei Fehler unverändert mit Fehlerposition (`tests/transform_command.rs`, 6). Makros: Aufnahme ohne Undo/Redo, Abspielen als ein Undo-Schritt, auch mit mehreren Cursorn (`tests/macros.rs`, 5).

**M16 (4. Dezember 2026):** Logo in `assets/logo` (SVG aus Tims Bild), in der Kopfzeile als Menüknopf mit Vektorpfaden in den Farben des Themes (`logo.rs`, Test gegen `strax-mark.svg`); Akzent von Hell und Dunkel aus dem Logo-Blau (`light_and_dark_take_their_accent_from_the_logo_blue`). Einstellungsdialog `app/settings_dialog.rs` mit den Abschnitten Appearance, Editor, Start and system; Reiter Ansicht in Start aufgegangen (`ribbon.rs`-Test), Theme und Tab-Position nur im Dialog. 14 mitgelieferte Themes im Kern (`theme/ported.rs`; `popular_free_themes_come_with_their_published_palettes`, `ported_themes_keep_the_window_readable`, `a_theme_file_can_extend_a_ported_theme`), Lizenzhinweise in `about.hbs`. In Dateien suchen nimmt ohne Ordner den Ordner der aktiven Datei oder das Home-Verzeichnis und bietet eine Ordnerwahl. Eigene Titelleiste `app/window_frame.rs`: Ziehen, Doppelklick, Rechtsklick, Fensterknöpfe, Ränder; unter macOS die Ampel des Systems. Auf Xvfb geprüft: Dialog, alle Themes im Dialog, Mocha und Latte, Kopfzeile in drei Themes, Fensterknöpfe mit Hover, Klicks nach dem Ziehen der Kopfzeile. Nicht prüfbar ohne Fenstermanager bzw. Portal: Verschieben, Maximieren, Größe ändern, der Ordnerdialog; dafür Prüfschritt 12 in `docs/DESIGN.md`. Messung (Xvfb, Software, 100 KB, 20 Läufe, Median bis editierbar, Stand vor M16 als `--binary` von der Platte, nicht aus tmpfs): warm 28,1 → 28,0 ms, kalt 48,4 → 49,0 ms (`docs/measurements/results-linux-software-m16*.md`). Der 1-px-Rand unter Linux kostete als Container über dem ganzen Fenster rund 2 ms (`…-m16-rand-quad*.md`); als vier Flächen nichts Messbares. Die Kaltwerte liegen heute für denselben Stand höher als bei M15 (48,4 statt 39,5 ms), zählen also nur im Vergleich miteinander. Programm 22 658 512 → 22 782 800 Bytes (+124 288). Auffällig: rustc stürzte bei Release-Builds mit Fat-LTO viermal ab (3 × SIGSEGV, 1 × SIGILL); derselbe Build lief beim nächsten Versuch durch. Das deutet auf eine Instabilität von Rechner oder Compiler, nicht auf den Code. Später am Tag war die Platte voll (314 MB frei, rund 40 GB in den Build-Ordnern der Worktrees); `cargo test` brach mit „No space left on device“ und SIGBUS in lld ab. Nach dem Entfernen der Worktrees lief der Release-Build beim ersten Versuch durch. Ob die früheren Abstürze schon vom Platzmangel kamen, ist nicht belegt.

**M17 (5. Dezember 2026):** Terminal je Tab, nativ (Begründung oben). Pseudokonsole als eigener Code über libc (`openpty`, `setsid`, `TIOCSCTTY`) bzw. windows-sys (ConPTY), Lese-Thread mit vt100 und eigener Schreib-Thread (`crates/strax-app/src/terminal.rs` und `terminal/`); Antworten auf Statusanfragen, Tasten wie xterm, 16, 256 und Echtfarben mit den Grundfarben von VS Code Dark+ bzw. Light+ je nach Hintergrund. Oberfläche: Widget `terminal_view.rs` mit `terminal_view/paint.rs` (Auswahl, Rad, Eingabemethode, Cursorformen), Trennlinie `divider.rs`, Panel und Fokus in `app/terminal.rs`; Strg+J, Strg+` und Cmd+J sowie Ansicht › Anzeigen › Terminal; im Terminal gehen Strg+Buchstaben an die Shell, Strg+Umschalt-Kürzel an Strax (`keymap::terminal_action`). `terminal_shell` in `settings.toml`. Rückblick 2 000 Zeilen: rund 8 MB bei 127 Spalten, 10 000 Zeilen hätten 40 MB gekostet (eine Zelle von vt100 belegt 32 Bytes). Belege: `crates/strax-app/tests/terminal.rs` (echte Shell im PTY: `pwd`, `stty size`, `exit`), fünf neue Tests in `tests/keys.rs`, Unit-Tests in `terminal/` und `terminal_view/`, `the_terminal_shell_is_the_systems_unless_named`; auf Xvfb mit bash, less und vim geprüft (Liste in `docs/DESIGN.md`, „Terminal“). Messung (Xvfb, Software, 100 KB, 20 Läufe je Durchgang, Median bis editierbar, `docs/measurements/results-linux-software-m17*.md`): warm in der Reihenfolge A-B-B-A vorher 34,8 und 35,1 ms, nachher 32,8 und 32,9 ms; kalt 58,6 → 52,3 ms; Arbeitsspeicher 24,5 → 24,4 MiB. Die Unterschiede liegen im Rauschen dieses Rechners; vor dem ersten Bild entsteht vom Terminal nichts. Programm 23 028 256 → 23 186 240 Bytes (+157 984). Nicht geprüft: Windows (ConPTY nur übersetzt, Build und Tests in der CI) und macOS. Offen: Mausberichte an Programme (Klicks in htop), Terminals kommen nach einem Neustart nicht wieder (`docs/DESIGN.md`, „Offene Punkte“, Prüfschritt 18).
