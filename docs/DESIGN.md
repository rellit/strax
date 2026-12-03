# Strax – Design

Stand: 3. Dezember 2026 · Tim Haller · gilt ab Version 0.1 (der Spike bleibt ohne Menüband und Toolbar, siehe `docs/spike/GOAL-SPIKE.md`)

Dieses Dokument legt fest, wie Strax aussieht und sich bedienen lässt: Fensteraufbau, Menüband, Tabs, Editor-Fläche, Statusleiste, Farben, Schrift, Maße und Icons. Was Strax kann, steht in `docs/KONZEPT-LANG.md`. Bei Widersprüchen gelten die Nicht-Ziele und Leistungsziele aus `CLAUDE.md`.

Entwürfe: Leinwand „Moderner Texteditor“ in Claude Design (https://claude.ai/code/artifact/7182ab51-d24b-4bcc-9db1-2b65b4614d80). Die Entwürfe sind klickbare Mockups (HTML), kein Code für Strax.

## Entscheidung

Vier Entwürfe wurden verglichen:

| Entwurf | Idee | Ergebnis |
| --- | --- | --- |
| A · Fokus | Tabs als Pillen, keine Seitenleiste, schwebende Suche | Optik übernommen |
| B · Werkbank | Notepad++-Erbe: Menüleiste, Werkzeugleiste, Liste offener Dateien, Suche in Dateien | Menü übernommen, als Menüband; Dateiliste verworfen |
| C · Leinwand | Befehlsfeld (Strg+K), geteilte Ansicht, Markdown-Vorschau | nicht weiterverfolgt |
| **D · Fokus + Menüband** | Optik von A, Menüband statt Menüleiste, Tabs wahlweise oben, links oder rechts | **gewählt** |

Begründung in Tims Worten: A ist optisch am schönsten, das Menü aus B wird gebraucht, und ein gut gemachtes Menüband ist besser auffindbar als eine Menüleiste. Eine Liste offener Dateien neben den Tabs braucht es nicht.

## Grundsätze

1. **Ruhe vor Funktionen.** Eine Fläche, eine Akzentfarbe, keine Verläufe, keine Panels. Was nicht gebraucht wird, ist nicht sichtbar.
2. **Groß statt winzig.** Strax ist bewusst größer als VS Code: Oberflächenschrift 14,5 px, Editor 15,5 px bei 29 px Zeilenhöhe, Schaltflächen 40–44 px. Lesbar ohne Zoom, auch auf einem 14-Zoll-Laptop.
3. **Hell und Dunkel sind gleichwertig.** Jede Farbe gibt es in beiden Themes, plus „hoher Kontrast“. Kein Theme ist eine Ableitung zweiter Klasse.
4. **Auffindbar statt auswendig.** Jede Funktion ist über das Menüband erreichbar und zeigt dort ihr Tastenkürzel. Wer die Kürzel kennt, kann das Menüband einklappen.
5. **Kein Pixel kostet Startzeit.** Icons sind Vektorpfade im Programm, keine Bilddateien. Nur der sichtbare Menüband-Reiter wird beim Start gelayoutet.
6. **Nie IDE-Optik.** Keine Aktivitätsleiste, keine Panel-Docks, kein Terminal-Bereich, keine Seitenleiste mit Werkzeugfenstern. Die Prüffrage aus `CLAUDE.md` gilt für jede Fläche.

## Fensteraufbau

```
┌───────────────────────────────────────────────────────────────────────────┐
│ ▣ [Datei]  Start  Ansicht  Kodierung  Sprache  Werkzeuge   server.js  ⌕ ◐ ⌃ │  Kopfzeile   54 px
│ ╭───────────────────────────────────────────────────────────────────────╮ │
│ │ Zwischenablage │ Verlauf │ Auswahl │ Suchen …                           │ │  Menüband   118 px (+10 Rand)
│ ╰───────────────────────────────────────────────────────────────────────╯ │
│ (server.js ●) (notizen.md ●) (nginx.conf ×) (todo.txt ×)  +               │  Tableiste   56 px (nur wenn oben)
├───────────────────────────────────────────────────────────────────────────┤
│  1  import http from "node:http";                     ┌ Suche ─────────┐ │
│  2  …                                                 └────────────────┘ │  Editor      Rest
├───────────────────────────────────────────────────────────────────────────┤
│ notizen / server.js            Zeile 15, Spalte 9 · JavaScript · … · LF   │  Statusleiste 40 px
└───────────────────────────────────────────────────────────────────────────┘
```

Kopfzeile, Menüband und Tableiste (oben) teilen sich eine Fläche in der Farbe `ui.chrome`. Das Menüband liegt darin als abgerundete Karte. Der Editor hat die Farbe `editor.background` und ist die größte Fläche. Bei Tabs links oder rechts entfällt die Tableiste; an der gewählten Seite erscheint eine Tab-Spalte.

Bei 1280 × 800 bleiben mit Tabs oben rund 520 px Editor-Höhe (18 Zeilen bei 100 %), mit eingeklapptem Menüband rund 650 px.

## Kopfzeile

- Von links: Logo (32 px, Platzhalter), Knopf **Datei** (gefüllt in Akzentfarbe), die Menüband-Reiter, Dateiname und Ordner des aktiven Tabs (gedämpft), dann rechts Suchen, Hell/Dunkel, Menüband ein-/ausklappen.
- Der aktive Reiter ist eine Pille in `ui.ribbon` mit 1-px-Rand, inaktive Reiter sind Text in `ui.text_muted`.
- Die Kopfzeile dient als Titelleiste: Ziehen verschiebt das Fenster, Doppelklick maximiert. Fensterknöpfe plattformgerecht: Windows und Linux rechts, macOS links (Ampel), dann rückt das Logo nach rechts.
- **Vorbehalt:** Eine eigene Titelleiste braucht Client-Side-Decorations über winit/iced. Klappt das auf einer Plattform nicht sauber (Einrasten unter Windows, Wayland), bleibt die native Titelleiste und die Kopfzeile wird eine normale Leiste darunter. Geprüft mit M10: vorerst native Titelleiste auf allen Plattformen, Begründung unter „Offene Punkte“.

### Das Datei-Menü

Der Knopf **Datei** öffnet ein Aufklappmenü (keine ganzseitige „Backstage“ wie in Office, das wäre zu schwer):

Neu · Öffnen … · Zuletzt geöffnet ▸ · Ordner öffnen … · Speichern · Speichern unter … · Speichern mit Zeichensatz … · Neu öffnen mit Zeichensatz … · Alle speichern · Neues Fenster · Einstellungen (öffnet die TOML-Datei) · Beenden

Jeder Eintrag zeigt sein Tastenkürzel rechtsbündig.

## Menüband

### Aufbau

- Karte mit 14 px Eckenradius, Hintergrund `ui.ribbon`, 1-px-Rand `ui.border`, im hellen Theme ein Hauch Schatten, im dunklen keiner.
- Gruppen nebeneinander, durch 1-px-Linien getrennt, Gruppenname unten mittig (12,5 px, `ui.text_muted`).
- **Große Knöpfe:** mindestens 76 px breit, Icon 28 px über der Beschriftung (13,5 px). Für die wichtigste Aktion einer Gruppe.
- **Kleine Knöpfe:** 40 px hoch, Icon 19 px links neben der Beschriftung (14 px), in zwei Reihen gestapelt.
- Schalter (zum Beispiel Leerraum) zeigen ihren Zustand als Fläche `accent.soft` mit Text `accent.strong`.
- Ist das Fenster zu schmal, scrollt das Menüband waagerecht. Gruppen klappen nicht zu Symbolen zusammen (das wäre schwer zu bauen und schlecht auffindbar).

### Reiter und Inhalte

„Beschlossen“ heißt: Die Funktion steht schon im Konzept. „Kandidat“ heißt: Die Funktion war im Entwurf zu sehen, ist aber nicht beschlossen und muss die Prüffrage aus `CLAUDE.md` bestehen. Kandidaten werden erst gebaut, wenn Tim sie freigibt.

| Reiter | Gruppe | Inhalt | Status |
| --- | --- | --- | --- |
| Start | Zwischenablage | Einfügen (groß), Ausschneiden, Kopieren | beschlossen |
| Start | Verlauf | Rückgängig, Wiederholen | beschlossen |
| Start | Auswahl | Nächstes Vorkommen (Strg+D), Alle Vorkommen (Strg+Umschalt+L), Spaltenauswahl | beschlossen |
| Start | Suchen | Suchen (groß), Ersetzen, Gehe zu Zeile | beschlossen |
| Start | Suchen | In Dateien suchen (braucht einen geöffneten Ordner) | freigegeben |
| Start | Zeilen | Duplizieren, Löschen, Sortieren, Groß/klein | freigegeben |
| Ansicht | Tabs | Oben, Links, Rechts (groß, als Auswahl) | beschlossen |
| Ansicht | Anzeigen | Leerraum, Zeilenenden | beschlossen (Zeilenumbruch und abschaltbare Zeilennummern nicht freigegeben) |
| Ansicht | Schriftgröße | Größer, Kleiner, 100 % | beschlossen |
| Ansicht | Design | Hell, Dunkel, Hoher Kontrast, Wie System | beschlossen |
| Kodierung | Zeichensatz | aktueller Zeichensatz (groß), Neu öffnen mit …, Speichern mit … | beschlossen |
| Kodierung | Zeilenende | LF, CRLF, CR (groß, als Auswahl; Umwandeln ist ein Undo-Schritt) | beschlossen |
| Kodierung | Einrückung | Leerzeichen, Tabs, Breite | beschlossen |
| Sprache | Sprache | aktuelle Sprache (groß), Automatisch erkennen, Alle Sprachen … | beschlossen |
| Sprache | Kommentare | Zeile kommentieren, Block kommentieren | freigegeben |
| Werkzeuge | Vergleichen | Mit Datei vergleichen, Mit aktivem Tab vergleichen | beschlossen |
| Werkzeuge | Text | Duplikate entfernen, Leerzeichen am Zeilenende entfernen, Leerzeilen entfernen | freigegeben |
| Werkzeuge | Umwandeln | Base64, URL-Kodierung, JSON formatieren | freigegeben |
| Werkzeuge | Makro | Aufnehmen, Abspielen | freigegeben |

Tim hat am 3. Dezember 2026 freigegeben: Zeilen und Kommentare, Text-Werkzeuge und Umwandeln, In Dateien suchen, Makros. Nicht freigegeben: Zeilenumbruch und abschaltbare Zeilennummern; sie entfallen. Damit bleibt der Reiter „Werkzeuge“.

### Verhalten

- **Einklappen:** Strg+F1 oder der Pfeil rechts in der Kopfzeile. Eingeklappt bleiben nur die Reiter sichtbar; ein Klick auf einen Reiter öffnet das Menüband vorübergehend über dem Text, bis eine Aktion gewählt oder Esc gedrückt wird. Der Zustand bleibt in der Sitzung erhalten.
- **Standard:** ausgeklappt.
- **Tastatur:** Alt (macOS: Ctrl+F2) zeigt Zugriffsbuchstaben an Reitern und Knöpfen (wie Office-KeyTips), zum Beispiel Alt, A, T, L für Ansicht › Tabs › Links. Pfeiltasten wandern zwischen Knöpfen, Tab zwischen Gruppen.
- **Tooltips:** Name, Tastenkürzel und ein Satz Erklärung, nach 600 ms.
- Das Menüband enthält keine Eingabefelder und keine Galerien. Was eine Eingabe braucht (Gehe zu Zeile, Zeichensatz wählen), öffnet eine kleine Auswahl am Knopf.

## Tabs

### Form

- Pillen: 42 px hoch, 11 px Eckenradius, 6 px Abstand, Innenabstand 16 px links und 8 px rechts.
- **Aktiv:** Fläche `ui.tab_active`, 1-px-Rand `ui.border`, im hellen Theme ein leichter Schatten, Schrift 600.
- **Inaktiv:** keine Fläche, Text `ui.text_muted`, Schrift 500. Hover zeigt die Fläche `ui.tab_hover`.
- Rechts im Tab: `●` in Akzentfarbe bei ungespeicherten Änderungen, sonst `×` (24 px Klickfläche). Beim Hover über `●` wird daraus `×`.
- Gleiche Dateinamen: unterscheidender Ordner gedämpft dahinter („index.html · src“), wie im Konzept.

### Position

Einstellung `tab_position = "top" | "left" | "right"`, Standard `"top"`. Umschaltbar über Ansicht › Tabs, wirkt sofort ohne Neustart.

- **Oben:** Tableiste unter dem Menüband in `ui.chrome`. Viele Tabs: Die Leiste scrollt waagerecht, ein Knopf am Ende zeigt die Liste aller Tabs.
- **Links / rechts:** Spalte in `ui.chrome`, 236 px breit, per Ziehen 180–400 px, mit 1-px-Linie zum Editor. Tabs 46 px hoch, untereinander, mit 4 px Abstand; der Ordner bei gleichen Namen steht als zweite Zeile darunter. Am Ende „Neuer Tab“ mit gestricheltem Rand. Viele Tabs: Die Spalte scrollt senkrecht.
- Die Spalte zeigt **nur offene Tabs**: keine Dateiliste, kein Dateibaum, keine weiteren Bereiche.

Alle Bedienregeln aus dem Konzept (Strg+Tab, Mittelklick, Ziehen ordnet um, Kontextmenü) gelten in allen drei Positionen. Beim Ziehen bewegt sich der Tab entlang der Leiste bzw. Spalte.

## Editor-Fläche

- Hintergrund `editor.background`, Innenabstand oben und unten 16 px, rechts 24 px.
- **Zeilennummern:** Spalte mit 24 px Abstand zum Text, rechtsbündig, Farbe `editor.line_number`; die Spalte wächst mit der Stellenzahl. Die aktuelle Zeile hat Nummer in `editor.foreground` und Hintergrund `editor.current_line` über die ganze Breite.
- **Cursor:** Strich, 2 px, `editor.cursor` (Akzentfarbe). Blinken an, im Remote-Modus aus.
- **Auswahl:** `editor.selection`; Syntaxfarben bleiben in der Auswahl erhalten.
- **Suchtreffer:** `editor.find_match` als Fläche mit 4 px Radius, der aktuelle Treffer zusätzlich mit 1,5-px-Rand in `editor.cursor`.
- **Unsichtbare Zeichen:** `·` für Leerzeichen, `→` für Tab, `LF`/`CRLF`/`CR` als kleines Kürzel am Zeilenende, alles in `editor.whitespace`.

### Suchleiste

- Schwebt oben rechts im Editor (12 px Abstand), Karte in `ui.chrome` mit Rand und Schatten (`ui.shadow`), 14 px Radius.
- Suchfeld 42 px hoch mit 1,5-px-Rand in Akzentfarbe, Trefferzähler im Feld („3 Treffer“, „2 von 5“).
- Knöpfe: vorheriger, nächster Treffer, Groß-/Kleinschreibung, ganzes Wort, regulärer Ausdruck, Ersetzen (klappt ein zweites Feld darunter auf), Schließen.
- Strg+F öffnet und markiert den Suchbegriff, Esc schließt und gibt den Fokus an den Text zurück. Die Suchleiste verdeckt nie die Cursorzeile; liegt sie darunter, scrollt der Text.

## Vergleichsansicht

Gestaltet mit M13 (3. Dezember 2026). Ein Vergleich ist ein Tab wie jeder andere, kein eigenes Fenster und kein Modus des Editors.

```
│ (a.txt) (b.txt) (a.txt ↔ b.txt ×)  +                                                                │  Tableiste
├─────────────────────────────────────────────────────────────────────────────────────────────────────┤
│ a.txt ●    3 differences   Line endings: …   │    │ b.txt     ⌃ ⌄   Aa Ignore case   ¶ Whitesp…  │  │  Kopf 44 px, darunter: Seite · Leiste 44 px · Seite · Übersicht 16 px
├─────────────────────────────────────────────────────────────────────────────────────────────────────┤
│  1   alpha                                   │    │  1   alpha                                   │▕ │
│  2 − beta                                    │→ ← │  2 + beta two                                │▕▆│
│  3 − gone                                    │→ ← │ ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░ │▕ │
│  4   gamma                                   │    │  3   gamma                                   │▕ │
└─────────────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Öffnen:** Menüband „Werkzeuge“, Gruppe „Compare“: *With file …* (Dateidialog), *With tab …* (Auswahlliste der offenen Tabs), *Saved version*, *Clipboard*. Dazu im Kontextmenü eines Tabs „Compare with active tab“ und `strax --diff a b` auf der Befehlszeile (auch an eine laufende Instanz). Der Vergleichs-Tab heißt „a ↔ b“ und steht rechts neben dem aktiven Tab; denselben Vergleich gibt es nur einmal.

**Seiten:** Links steht der aktive Tab, rechts das Gegenüber; nur beim Vergleich mit der gespeicherten Fassung steht die Datei auf der Festplatte links (alt links, neu rechts). Beim Vergleich mit einem Tab, mit einer Datei (sie öffnet als Tab, falls sie es noch nicht ist) und mit `--diff` *sind* die Seiten diese Tabs: Wer in der Vergleichsansicht tippt, ändert den Tab, Strg+S speichert ihn, und wird einer der beiden Tabs geschlossen, schließt der Vergleich mit. Gespeicherte Fassung und Zwischenablage bekommen eine eigene Seite im Vergleichs-Tab, die keinen weiteren Tab belegt. Beide Seiten sind der normale Editor mit allem, was er kann (Suche, Mehrfachcursor, Syntaxfarben); die Suchleiste gehört zur Seite mit dem Fokus und schwebt unter dem Kopf.

**Kopf (44 px, `ui.chrome`, 1-px-Linie `ui.border` darunter):** Er ist in dieselben Spalten geteilt wie darunter die Seiten, damit jeder Name über seiner Seite steht.

- Namen in Oberflächenschrift 14,5 px, `ui.text`; die Seite mit dem Fokus in 600, die andere in 400. Ungespeichert: `●` hinter dem Namen wie bei Tabs. Für die gespeicherte Fassung „name (saved)“, für die Zwischenablage „Clipboard“.
- Links daneben der Stand in 13,5 px `ui.text_muted`: „Comparing …“, „No differences in the text“, „3 differences“, nach dem Zeitlimit „… (coarse)“.
- Der Hinweis auf verschiedene Zeilenenden oder Zeichensätze („Line endings: left LF, right CRLF“) steht dahinter in der Warnfarbe (`syntax.number`, dieselbe wie „Gemischt“ in der Statusleiste). Unterscheiden sich zwei Dateien nur in den Zeilenenden, heißt es „No differences in the text“ plus Hinweis: Der Text ist gleich, die Dateien nicht.
- Rechts die Bedienung: vorheriger und nächster Unterschied (Chevron-Icons, F7 und Umschalt+F7), dann zwei Schalter mit Icon und Text, wie flache Knöpfe der Statusleiste (8 px Radius, eingeschaltet mit `accent.soft`-Fläche und Text in `accent.strong`): *Ignore case* (Icon Groß-/Kleinschreibung) und ein Leerraum-Knopf, der reihum „Whitespace counts“ → „Ignore whitespace at line ends“ → „Ignore all whitespace“ schaltet (Icon ¶). Die Optionen gelten je Vergleich; im Menüband stehen sie bewusst nicht, weil sie nur hier Sinn haben.

**Zeilen und Platzhalter:** Beide Seiten stehen in gemeinsamen Reihen; gleiche Zeilen stehen immer auf derselben Höhe. Wo eine Seite Zeilen hat, die der anderen fehlen, bekommt die andere eine Platzhalterreihe: Fläche `ui.chrome` mit je einer 1-px-Linie `ui.border` oben und unten, ohne Zeilennummer. Platzhalter sind damit neutral (keine Vergleichsfarbe) und sehen aus wie „hier ist nichts“, nicht wie eine leere Zeile. Klicks auf einen Platzhalter landen in der Zeile danach.

- Geänderte, hinzugefügte und entfernte Zeilen tragen über die ganze Breite `diff.changed_line`, `diff.added_line` bzw. `diff.removed_line`.
- Zwischen Zeilennummer und Text steht `−` (links) bzw. `+` (rechts) in `editor.line_number` vor jeder abweichenden Zeile, damit die Art nicht nur an der Farbe hängt (siehe „Barrierefreiheit“).
- In geänderten Zeilen mit einem Gegenstück sind die geänderten Wörter und Zeichen mit `diff.changed_char` hinterlegt (Flächen wie Suchtreffer, Radius 3 px). Ganz hinzugefügte oder entfernte Zeilen bekommen keine Zeichenmarkierung, die Zeilenfarbe sagt dort alles.
- Beide Seiten scrollen gemeinsam, senkrecht und waagrecht. Nur die Seite mit dem Fokus zeigt den Cursor.

**Leiste (44 px zwischen den Seiten, `editor.background`):** Jeder sichtbare Unterschied ist dort ein Band in seiner Zeilenfarbe, so hoch wie seine Reihen. In der ersten Reihe stehen zwei Pfeile, als Vektorpfade gezeichnet (1,8 px wie die Icons): in der linken Hälfte `→` („links nach rechts übernehmen“), in der rechten `←`. Hover zeigt eine Fläche `ui.tab_hover` mit 6 px Radius. Solange das Ergebnis nicht zum Text passt (gleich nach dem Tippen), sind die Pfeile in der gedämpften Farbe für deaktivierte Knöpfe und tun nichts. Tastatur: Alt+→ und Alt+← übernehmen den Unterschied am Cursor. Gerade Bänder statt Verbindungskurven (wie in Meld): Die Reihen stehen ohnehin auf gleicher Höhe, und Bänder kosten im Software-Renderer fast nichts.

**Übersicht (16 px am rechten Rand, `ui.chrome`, 1-px-Linie `ui.border` links):** Die ganze Länge des Vergleichs, jeder Unterschied als Strich in seiner Zeichenfarbe (`diff.added_char`, `diff.removed_char`, `diff.changed_char`; kräftiger als die Zeilenfarben, damit 3 px noch zu sehen sind), mindestens 3 px hoch. Der sichtbare Ausschnitt ist eine leichte Fläche in `ui.text_muted` (12 % Deckkraft) mit Umriss (60 %). Klicken oder Ziehen springt dorthin.

**Startzeit:** Mit `--diff` laden beide Dateien gleichzeitig vor dem ersten Bild; der Vergleich läuft in einem eigenen Thread und zeigt seine Unterschiede, sobald er fertig ist. Gemessen: Unterschiede 0 ms (100 KB) bzw. 23,5 ms (10 MB) nach dem ersten Bild, das erste Bild 4–6 ms später als mit einer Datei (`docs/measurements/results-linux-m13.md`).

## Statusleiste

- 40 px hoch, Fläche `ui.chrome`, 1-px-Linie oben, Schrift 13,5 px in `ui.text_muted`.
- Links: Ordner / **Dateiname** des aktiven Tabs.
- Rechts, Reihenfolge wie im Konzept: Position (`Zeile 15, Spalte 9` bzw. `3 Auswahlen`) · Sprache · Einrückung · Zeichensatz · Zeilenende · Zoom (nur wenn nicht 100 %).
- Jedes Feld ist ein flacher Knopf (32 px hoch, 8 px Radius) und öffnet seine Auswahl. Die Sprache hebt sich als Chip ab (`accent.soft` / `accent.strong`).
- Ein geratener Zeichensatz erscheint als „Windows-1252 (geraten)“; „Gemischt“ bei gemischten Zeilenenden in `syntax.number` (orange), damit es auffällt.

## Farben

Ein Akzent (Indigo), sonst kühle Grautöne. Die Werte sind die Vorgabe für die drei eingebauten Themes. Die Schlüssel sind ein Vorschlag für die Theme-Dateien (TOML), die endgültigen Namen legt die Implementierung fest.

### Oberfläche

| Schlüssel | Hell | Dunkel | Hoher Kontrast | Verwendung |
| --- | --- | --- | --- | --- |
| `ui.chrome` | `#F2F3F7` | `#1C1F28` | `#000000` | Kopfzeile, Tableiste, Tab-Spalte, Statusleiste |
| `ui.ribbon` | `#FFFFFF` | `#21242F` | `#0A0A0A` | Menüband-Karte, aktiver Reiter |
| `ui.border` | `#E1E4EB` | `#2E3240` | `#7A7A7A` | Ränder, Trennlinien |
| `ui.text` | `#1B1E27` | `#E6E8EE` | `#FFFFFF` | Beschriftungen |
| `ui.text_muted` | `#5B6170` | `#A2A8B6` | `#E0E0E0` | Gruppennamen, inaktive Tabs, Statusleiste |
| `ui.tab_active` | `#FFFFFF` | `#2A2E3B` | `#1A1A1A` | aktiver Tab |
| `ui.tab_hover` | `#E7E9F0` | `#252935` | `#262626` | Hover über Tab oder Knopf |
| `ui.shadow` | `0 12 32 #14182820` | keiner | keiner | Suchleiste, Aufklappmenüs |
| `accent` | `#4450D0` | `#8C96FF` | `#FFD23F` | Datei-Knopf, Cursor, ●, Fokus |
| `accent.on` | `#FFFFFF` | `#11132A` | `#000000` | Text auf `accent` |
| `accent.soft` | `#E8EAFD` | `#2D3358` | `#332A00` | eingeschaltete Schalter, Sprach-Chip |
| `accent.strong` | `#3540B5` | `#C3C8FF` | `#FFE680` | Text auf `accent.soft` |

Im hohen Kontrast haben auch inaktive Tabs und Knöpfe einen 1-px-Rand in `ui.border`, damit Flächen ohne Farbunterschied erkennbar bleiben.

### Editor

| Schlüssel | Hell | Dunkel | Hoher Kontrast |
| --- | --- | --- | --- |
| `editor.background` | `#FFFFFF` | `#15171E` | `#000000` |
| `editor.foreground` | `#1B1E27` | `#E6E8EE` | `#FFFFFF` |
| `editor.current_line` | `#F3F4FB` | `#1E2230` | `#1A1A1A` |
| `editor.line_number` | `#656B7A` | `#868DA0` | `#C8C8C8` |
| `editor.cursor` | `#4450D0` | `#8C96FF` | `#FFD23F` |
| `editor.selection` | `#E0E4FD` | `#34407A` | `#00264D` |
| `editor.find_match` | `#FFE27A` | `#6B5A12` | `#5C4A00` |
| `editor.whitespace` | `#8A90A0` | `#6A7182` | `#A0A0A0` |
| `editor.bracket_match` | `#E1E4EB` | `#2E3240` | `#333333` |
| `editor.control_char` | `#B4540A` | `#F5A962` | `#FFC266` |

### Syntax

| Kategorie (tree-sitter) | Hell | Dunkel | Hoher Kontrast | Stil |
| --- | --- | --- | --- | --- |
| `keyword` | `#8E2FB8` | `#D19BFF` | `#FF9EFF` | |
| `string` | `#0F7B4A` | `#7FD6A2` | `#7CFF9B` | |
| `comment` | `#656B7A` | `#8D94A5` | `#C8C8C8` | kursiv |
| `function` | `#2B54C9` | `#8FB3FF` | `#8FD0FF` | |
| `type` | `#0B6C82` | `#6FD3E8` | `#7FF5FF` | |
| `number`, `constant` | `#B4540A` | `#F5A962` | `#FFC266` | |
| `tag` | `#B4261A` | `#FF8A7A` | `#FF9C8A` | |
| `attribute` | `#2B54C9` | `#8FB3FF` | `#8FD0FF` | |
| `variable`, `punctuation` | wie `editor.foreground` | | | |

### Vergleich

| Schlüssel | Hell | Dunkel | Hoher Kontrast |
| --- | --- | --- | --- |
| `diff.added_line` | `#E3F6EA` | `#1B3527` | `#00331A` |
| `diff.removed_line` | `#FDE7E7` | `#3D1F22` | `#400000` |
| `diff.changed_line` | `#FFF3D6` | `#3A3015` | `#332B00` |
| `diff.added_char` | `#B8E8C8` | `#2A5A3C` | `#005A27` |
| `diff.removed_char` | `#F7C1C1` | `#6A2C30` | `#6B0000` |
| `diff.changed_char` | `#FFE08A` | `#5E4C14` | `#5C4D00` |

Hinzugefügt und entfernt unterscheiden sich zusätzlich durch ein Zeichen am Rand (`+`, `−`), nicht nur durch die Farbe.

### Kontrastregeln

Gerechnet nach WCAG 2.x (relative Leuchtdichte), Werte vom 3. Dezember 2026:

| Regel | Hell | Dunkel | Hoher Kontrast |
| --- | --- | --- | --- |
| Text auf Editor-Hintergrund | 16,7:1 | 14,6:1 | 21:1 |
| Schwächste Syntaxfarbe auf Hintergrund (Ziel ≥ 4,5, HK ≥ 7) | 4,98 (`number`) | 5,89 (`comment`) | 10,4 (`tag`) |
| Syntax auf aktueller Zeile (Ziel ≥ 4,5) | ≥ 4,54 | ≥ 5,21 | ≥ 8,6 |
| Syntax auf Auswahl (Ziel ≥ 3) | ≥ 3,96 | ≥ 3,20 | ≥ 7,49 |
| Zeilennummern auf aktueller Zeile (Ziel ≥ 4,5) | 4,86 | 4,77 | 10,4 |
| Gedämpfter Text auf `ui.chrome` (Ziel ≥ 4,5) | 5,59 | 6,91 | 15,9 |
| Unsichtbare Zeichen auf Hintergrund (Ziel ≥ 3) | 3,19 | 3,66 | 8,03 |
| Text auf Suchtreffer | 13,0 | 5,54 | 8,63 |

Die Kriterien aus dem Konzept (hoher Kontrast ≥ 7:1 für Text) sind damit erfüllt. Ein Test in `strax-app` sollte diese Werte aus den eingebauten Themes nachrechnen, damit spätere Farbänderungen sie nicht unterschreiten.

Hinweis: Die Mockups auf der Leinwand nutzen für Zeilennummern und Kommentare noch etwas hellere Werte. Gültig sind die Tabellen hier.

## Schrift

| Verwendung | Größe | Gewicht | Zeilenhöhe |
| --- | --- | --- | --- |
| Editor-Text (100 %) | 15,5 px | 400 | 29 px |
| Oberfläche, Tabs, Reiter | 14,5 px | 500, aktiv 600 | normal |
| Kleine Menüband-Knöpfe | 14 px | 400 | normal |
| Große Menüband-Knöpfe, Statusleiste | 13,5 px | 500 / 400 | normal |
| Gruppennamen im Menüband | 12,5 px | 400 | normal |

12,5 px ist die kleinste Schrift in Strax. Alle Größen sind logische Pixel und folgen der Skalierung des Betriebssystems; der Schrift-Zoom ändert nur den Editor-Text.

- **Editor:** Monospace. In den Entwürfen JetBrains Mono (OFL-1.1). Alternative ohne Mitliefern: Cascadia Mono (Windows 11), SF Mono (macOS), DejaVu Sans Mono (Linux).
- **Oberfläche:** Systemschrift (Segoe UI Variable, SF Pro, Linux-Standardschrift). In den Entwürfen Inter als Platzhalter, sie wird nicht mitgeliefert.
- Hängt an der offenen Entscheidung „Schrift mitliefern oder nur Systemschriften“ und an der Messung, was die Schriftsuche vor dem ersten Bild kostet. Höchstens zwei Schriftfamilien werden vor dem ersten Bild geladen: Oberfläche und Editor.

## Maße und Formen

| Element | Wert |
| --- | --- |
| Raster | 2 px fein, 4 px für Abstände |
| Eckenradius | 14 px Karten (Menüband, Suchleiste) · 11 px Tabs · 9–10 px Knöpfe · 4 px Suchtreffer |
| Klickflächen | mindestens 40 × 40 px; Kopfzeilen-Knöpfe 42–44 px |
| Abstände | 6 px zwischen Tabs · 4 px zwischen Menüband-Knöpfen · 10 px Rand um das Menüband |
| Linien | 1 px; Fokusring 2 px `accent` mit 2 px Abstand |
| Schatten | nur Suchleiste, Aufklappmenüs, aktiver Tab (hell); im dunklen und kontrastreichen Theme keine |

## Icons

- Eigene Linien-Icons im 24-px-Raster, Strichstärke 1,8 (klein) bzw. 1,7 (groß), runde Enden, Farbe = Textfarbe.
- Im Programm als Vektorpfade (SVG-Pfaddaten, zur Build-Zeit eingebettet). Keine PNG-Dateien, kein Icon-Font, nichts wird beim Start dekodiert.
- Benötigt für v0.1: Einfügen, Ausschneiden, Kopieren, Rückgängig, Wiederholen, Suchen, Ersetzen, Gehe zu, Mehrfachauswahl, Spaltenauswahl, Tabs oben/links/rechts, Leerraum (¶), Größer, Kleiner, Sonne, Mond, Kontrast, Zeichensatz, Zeilenende, Einrückung, Sprache, Vergleichen, Schließen, Plus, Pfeil auf/ab.
- Die Pfade aus den Entwürfen sind Platzhalter. Icons und Logo entstehen mit Claude Design (Entscheidung im Konzept).

## Bewegung und Remote-Modus

- Animationen nur für Menüband auf/zu, Suchleiste und Aufklappmenüs: höchstens 120 ms, nur Deckkraft und Position. Nichts wartet auf eine Animation.
- **Remote-Modus** (VM, RDP, VNC, siehe Konzept): keine Animationen, keine Schatten (stattdessen 1-px-Rand), kein Cursorblinken, kein weiches Scrollen. Abgerundete Ecken bleiben.
- Schatten und Rundungen müssen im Software-Renderer (tiny-skia) billig sein. Ist ein Schatten messbar teuer, entfällt er dort ganz.
- **Stand M10:** Im Software-Renderer gibt es vorerst gar keine Schatten (1-px-Rand wie im Remote-Modus). Grund ist ein Fehler in iced_tiny_skia 0.14.1, nicht die Kosten: Der Schatten wird ohne den Ausschnitt des neu gezeichneten Bereichs gemalt, die Fläche darüber aber nur in diesem Ausschnitt. Jedes Teil-Neuzeichnen (etwa beim Überfahren eines Knopfs) dunkelt deshalb die ganze Karte ein Stück nach; nach ein paar Mausbewegungen war das helle Menüband grau. Behebbar mit einer Zeile im Renderer (Ausschnitt-Maske auch beim Schatten übergeben); dafür müsste iced_tiny_skia wie iced_graphics als Kopie gepatcht werden. Mit der GPU (wgpu) bleiben die Schatten.
- Ob es Schatten gibt, entscheidet eine einzige Stelle (`App::chrome_look`): kein Remote-Modus (Einstellung `remote_mode` samt Erkennung in `remote.rs`) und kein Software-Renderer. Menüband, Menüs, Tabs, Suchleiste und die Zeichen-Info im Editor nehmen ihren Schatten von dort.

## Startzeit

Im ersten Bild sind sichtbar: Kopfzeile, Menüband (nur der aktive Reiter), Tableiste, Text und Statusleiste. Damit das nichts kostet:

- Menüband-Inhalte sind feste Daten im Programm; nur der sichtbare Reiter wird gelayoutet, die anderen beim ersten Anklicken.
- Icons sind Vektorpfade im Programm (siehe Icons).
- Tooltips, Aufklappmenüs, Datei-Menü und KeyTips werden erst bei Bedarf gebaut.
- Der Spike baut kein Menüband. Ob es das erste Bild verzögert, wird in Phase 1 gemessen (Kaltstart mit und ohne Menüband, gleiches Messverfahren wie im Spike). Kostet es mehr als 5 ms, wird es nach dem ersten Bild nachgezeichnet.
- **Gemessen mit M10** (Linux, Software-Renderer, `docs/measurements/results-linux-m10.md`): Das offene Menüband kostet gegenüber dem eingeklappten 2,3 ms (warm) bzw. 2,1 ms (Kaltstart-Näherung) bis zum ersten präsentierten Bild, die Icons davon etwa 1 ms. Nach dem Zusammenführen mit M11 sind es 2,4 ms warm und kalt. Es bleibt im ersten Bild.

## Barrierefreiheit

- Alles ist per Tastatur erreichbar: Menüband über Alt und KeyTips, Tabs über Strg+Tab. Was die Statusleiste per Klick anbietet (Sprache, Zeichensatz, Zeilenende), ist auch über das Menüband erreichbar. Ein Befehlsfeld wie Strg+Umschalt+P gibt es bewusst nicht.
- Jeder Knopf hat einen zugänglichen Namen, auch reine Icon-Knöpfe (Grundlage für Screenreader in Phase 3).
- Fokus ist immer sichtbar (2-px-Ring in Akzentfarbe).
- Zustände nie nur über Farbe: ungespeichert = `●`, Vergleich = `+`/`−`, Schalter = Fläche und Zustand im Tooltip.

## Was noch nicht gestaltet ist

Datei-Menü, Kontextmenüs, Tab-Liste bei vielen Tabs, Auswahl-Popups der Statusleiste, Dialoge (ungespeicherte Änderungen, Fehlermeldung bei kaputtem Theme), das Theme „hoher Kontrast“ als Mockup, Logo und Icons in Endfassung. Diese entstehen mit Claude Design auf derselben Leinwand.

## Offene Punkte

- **Vergleichsansicht** (Stand M13):
  - Die Pfeile der Leiste haben je 22 × 29 px Klickfläche, die Chevron-Knöpfe im Kopf 32 × 32 px; beides liegt unter der 40-px-Regel. Eine breitere Leiste nimmt beiden Seiten Text; erst nach Tims Prüfung entscheiden.
  - Die Optionen im Kopf sind nur mit der Maus erreichbar. Damit „alles per Tastatur“ gilt, brauchen sie KeyTips oder Einträge im Menüband-Reiter „Werkzeuge“, solange ein Vergleich aktiv ist.
  - Die Seite ohne Fokus hebt ihre aktuelle Zeile weiter hervor; ob das stört oder beim Lesen hilft, prüft Tim.
  - Der Pfeil `↔` im Tab-Namen wird in der Oberflächenschrift (600) unruhig gezeichnet. Ersatz: ein eigenes Icon im Tab oder „a – b“.
  - Vergleiche kommen nach einem Neustart nicht wieder (die Sitzung speichert nur Tabs mit Dateien).

- **Dateibaum:** entschieden (3. Dezember 2026): eigene Spalte, standardmäßig geschlossen, getrennt von der Tab-Spalte; erscheint nach „Ordner öffnen“. Gestaltung wie die Tab-Spalte (`ui.chrome`, 1-px-Linie zum Editor), auf der den Tabs gegenüberliegenden Seite, bei Tabs oben links.
- **Kandidaten** im Menüband: entschieden (3. Dezember 2026): alle freigegeben. Damit bleibt der Reiter „Werkzeuge“. Zeilenumbruch und abschaltbare Zeilennummern sind nicht freigegeben und entfallen.
- **Eigene Titelleiste** oder native: geprüft mit M10 (3. Dezember 2026) an iced 0.14 und winit 0.30.13. Vorerst bleibt auf allen Plattformen die native Titelleiste; die Kopfzeile ist eine normale Leiste darunter. iced bietet für ein Fenster ohne Rahmen `decorations: false`, `window::drag`, `window::drag_resize`, `window::toggle_maximize` und `window::show_system_menu`. Das reicht nicht für eine saubere eigene Titelleiste:
  - **Windows:** winit entfernt bei einem Fenster ohne Rahmen den Nicht-Client-Bereich (`WM_NCCALCSIZE`) und beantwortet `WM_NCHITTEST` nicht selbst; eine Rückmeldung für eigene Bereiche gibt es in winit nicht. Damit fehlen die Größenänderung am Rand (müsste über `drag_resize` aus unsichtbaren Randflächen nachgebaut werden) und das Einrastmenü von Windows 11, das nur erscheint, wenn der Maximieren-Knopf `HTMAXBUTTON` meldet. Beides ginge nur über eine eigene Fensterprozedur am iced vorbei (unsafe, Plattformcode im Fenster), genau das „Einrasten“, das der Vorbehalt oben nennt. Ziehen an den Bildschirmrand würde mit `window::drag` funktionieren.
  - **Linux:** Unter X11 und unter Wayland ohne Server-Rahmen (GNOME) zeichnet sonst der Fenstermanager bzw. winit (sctk-adwaita) Rahmen und Knöpfe passend zum System. Ohne Rahmen müssten Ränder, Knöpfe, Doppelklick und das Fenstermenü nachgebaut werden, und die Knöpfe sähen anders aus als bei den anderen Programmen auf demselben Desktop.
  - **macOS:** möglich über `fullsize_content_view`, `titlebar_transparent` und `title_hidden`; die Ampel bleibt dann vom System und liegt über der Kopfzeile. Hier nicht prüfbar (kein Mac, die CI baut nur), darum noch nicht eingebaut. Das ist der naheliegende erste Schritt, wenn Tim es auf einem Mac ansehen kann.
  - Die native Titelleiste kostet keine Startzeit und verhält sich in VMs und über Remote Desktop wie bei jedem anderen Programm. Preis: etwa 30 px Höhe mehr als im Entwurf. Neu prüfen, wenn winit eine Rückmeldung für Hit-Tests anbietet.
- **Schriften:** entschieden (3. Dezember 2026): JetBrains Mono wird mitgeliefert; die Oberfläche nutzt die Systemschrift, gefunden über feste Pfade je Plattform ohne Suche.

## Prüfschritte für Tim

Was nur Tim beurteilen kann, sobald es einen Build mit Menüband gibt:

1. Bei 100 % und 150 % Windows-Skalierung: Ist die Oberfläche groß genug, ohne plump zu wirken? Vergleich mit Notepad++ und VS Code nebeneinander.
2. Hell, Dunkel, hoher Kontrast je 10 Minuten mit einer echten Datei arbeiten: Stört eine Farbe, ist etwas zu blass?
3. Tabs links und rechts mit 15 offenen Dateien: Findet man den gesuchten Tab schneller als oben?
4. Menüband ein- und ausgeklappt: Wird es nach einer Woche noch benutzt oder nur noch die Kürzel?
5. Über Remote Desktop: Wirkt Strax ohne Schatten und Animationen noch ruhig und fertig?
6. Vergleichsansicht mit zwei echten Fassungen einer Datei, in allen drei Themes: Sind Platzhalter, Zeilenfarben und Zeichenmarkierung auf einen Blick zu unterscheiden? Treffen sich die Pfeile der Leiste ohne Zielen? Fühlt sich das gemeinsame Scrollen beider Seiten ruhig an?
