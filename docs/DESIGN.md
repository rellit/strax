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
6. **Nie IDE-Optik.** Keine Aktivitätsleiste, keine Panel-Docks, keine Seitenleiste mit Werkzeugfenstern. Die Prüffrage aus `CLAUDE.md` gilt für jede Fläche.

## Fensteraufbau

```
┌───────────────────────────────────────────────────────────────────────────┐
│ ▣  Start  Kodierung  Sprache  Werkzeuge              server.js    ⌕ ⌃ – □ × │  Kopfzeile   54 px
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

Kopfzeile, Menüband und Tableiste (oben) teilen sich eine Fläche in der Farbe `ui.chrome`. Unter dem Menüband teilt sich das Fenster in Spalten: Dateibaum und Tab-Spalte (wenn da) reichen bis zur Statusleiste, die Tableiste steht nur über dem Text. Das Menüband liegt darin als abgerundete Karte. Der Editor hat die Farbe `editor.background` und ist die größte Fläche. Bei Tabs links oder rechts entfällt die Tableiste; an der gewählten Seite erscheint eine Tab-Spalte. Hat das Fenster einen Ordner, kann auf der anderen Seite der Dateibaum stehen (siehe „Ordner“).

Bei 1280 × 800 bleiben mit Tabs oben rund 520 px Editor-Höhe (18 Zeilen bei 100 %), mit eingeklapptem Menüband rund 650 px.

## Kopfzeile

- Von links: das Logo als Menüknopf (Bildmarke, 30 px hoch, in den Farben des Themes, siehe „Logo“), die Menüband-Reiter, Dateiname und Ordner des aktiven Tabs (gedämpft), dann rechts Suchen und Menüband ein-/ausklappen und ganz rechts die Fensterknöpfe.
- Einen Knopf Hell/Dunkel gibt es nicht mehr (Tim, 4. Dezember 2026: „das ist Theming“); das Theme wählt man in den Einstellungen.
- Der aktive Reiter ist eine Pille in `ui.ribbon` mit 1-px-Rand, inaktive Reiter sind Text in `ui.text_muted`.
- Steht eine neuere Version bereit, sitzt links von Suchen ein Knopf „Update to 0.2.0“, gefüllt in `accent` wie die Hauptantwort eines Dialogs, Tooltip mit neuer und laufender Version. Er öffnet den Update-Dialog und verschwindet nach „Skip this version“ oder der Installation. Sonst gibt es ihn nicht, die Kopfzeile bleibt ruhig.

### Eigene Titelleiste

Seit dem 4. Dezember 2026 ist die Kopfzeile die Titelleiste; die des Systems entfällt (Wunsch von Tim: „bauen wir unsere Titlebar selbst und verzichten auf die vom System“). Das spart rund 30 px Höhe. Code: `crates/strax-app/src/app/window_frame.rs`.

- **Freie Fläche** der Kopfzeile (Titel, Lücken zwischen den Knöpfen) verschiebt das Fenster. Zwei Klicks innerhalb von 500 ms maximieren es oder stellen es wieder her. Rechtsklick öffnet das Fenstermenü des Systems (Windows, Wayland; unter X11 gibt winit es nicht her).
- **Fensterknöpfe** (Windows und Linux) ganz rechts, ohne Abstand zum Rand, damit Schließen in der Ecke liegt: Minimieren, Maximieren bzw. Wiederherstellen, Schließen. Je 46 px breit wie unter Windows und so hoch wie die Kopfzeile; Icons 22 px, eine Stufe kleiner gezeichnet als die übrigen. Hover in `ui.tab_hover`, Schließen in Rot `#C42B1C` mit weißem Kreuz wie unter Windows 11, in jedem Theme. Tooltips „Minimize“, „Maximize“/„Restore“, „Close“. Schließen fragt wie das Schließen über das System nach ungespeicherten Tabs.
- **Ränder:** Unsichtbare Streifen, 4 px breit, an allen Kanten ändern die Größe, in den Ecken je 12 px entlang beider Kanten diagonal. Dünn, weil sie über der Kopfzeile und dem Schließen-Knopf liegen. Sie liegen über allem, auch über Dialogen. Im maximierten Fenster gibt es sie nicht.
- **Linux** (X11 und Wayland): Ohne Rahmen des Systems bekommt das Fenster einen 1-px-Rand in `ui.border`, sonst verschwimmt es mit Fenstern derselben Farbe. Maximiert entfällt er.
- **Windows:** winit behält für ein Fenster ohne Rahmen die Fensterstile des Systems (Beschriftung, Systemmenü, Größenrand) und blendet nur den Rahmen aus. Einrasten durch Ziehen an den Bildschirmrand, Win+Pfeiltasten, Alt+F4 und Minimieren über die Taskleiste bleiben deshalb. Windows 11 zeichnet Schatten und runde Ecken (`undecorated_shadow`, `CornerPreference::Round`). Preis des Schattens: eine 1-px-Linie oben, ein bekannter Behelf in winit.
- **macOS:** Die Ampel des Systems bleibt; der Inhalt reicht unter die durchsichtige Titelleiste (`fullsize_content_view`, `titlebar_transparent`, `title_hidden`), und die Kopfzeile lässt links 72 px für die Ampel frei.
- **Grenzen:** Das Einrastmenü von Windows 11 beim Verweilen über Maximieren fehlt, denn es erscheint nur für einen Knopf, den das Fenster dem System als `HTMAXBUTTON` meldet, und diese Rückmeldung (`WM_NCHITTEST`) bietet winit nicht an. Windows+Z öffnet die Einrastlayouts trotzdem. Unter Linux sehen die Knöpfe aus wie die von Strax, nicht wie die des Desktops.

### Das Menü

Das Logo ist der Menüknopf und öffnet ein Aufklappmenü (keine ganzseitige „Backstage“ wie in Office, das wäre zu schwer). Es ist ein flacher Knopf, 42 px hoch wie Suchen rechts, mit Tooltip „Menu“ und KeyTip F, und bleibt gedrückt (`ui.tab_hover`), solange sein Menü offen ist. Bis zum 4. Dezember 2026 stand hier erst ein in Akzentfarbe gefüllter Knopf **Datei**, der neben den Reiter-Pillen wie ein gewählter Reiter aussah, dann kurz ein Knopf ☰ neben dem Logo. Auf Tims Wunsch ist seither das Logo selbst der Menüknopf.

Neu · Öffnen … · Zuletzt geöffnet ▸ · Ordner öffnen … · Vom Server öffnen … (KeyTip V, siehe „Dateien auf einem Server“) · Schnell öffnen … · Speichern · Speichern unter … · Speichern mit Zeichensatz … · Neu öffnen mit Zeichensatz … · Alle speichern · Schreibgeschützt (KeyTip K, Schalter; zeigt rechts „On“, siehe „Schreibschutz“) · Datei folgen (KeyTip G, Schalter, siehe „Änderungen von außen“) · Einstellungen … (öffnet den Dialog, siehe „Einstellungen“) · Nach Updates suchen (KeyTip U; heißt „Update to 0.2.0 …“, solange eine neuere Version bereitsteht) · Über Strax (KeyTip I, siehe „Über Strax“) · Beenden

Jeder Eintrag zeigt sein Tastenkürzel rechtsbündig.

### Über Strax

Auftrag von Tim (23. Dezember 2026), nach dem Vorbild von Franko. Menü › Über Strax (KeyTip I, Befehl `about`) öffnet einen Dialog über dem abgedunkelten Fenster, wie die Einstellungen; Franko nimmt dafür ein eigenes Fenster.

- Karte auf `ui.ribbon`, höchstens 920 × 660 px. Oben das Logo, „Strax“, darunter Version, Commit und Build-Datum, dann System, Zeichenweg (`wgpu (GPU)` oder `tiny-skia (software)`) und Lizenz. Links: Website, Quellcode, Fehler melden; sie öffnen den Browser. Rechts „Diagnose kopieren“: dieselben Angaben als Text für einen Fehlerbericht, immer auf Englisch und ohne persönliche Daten.
- **Info:** ein Satz zu Strax, einer zu den Lizenzen, der MIT-Text.
- **Lizenzen:** links Suche, Filter je Lizenz mit Anzahl und die Liste der Komponenten, rechts der Lizenztext der gewählten. Gezählt wird die Lizenz, unter der Strax eine Komponente nutzt, nicht jede Wahl eines `OR`. Schrift und Farbthemes stehen mit in der Liste; die Grammatiken nicht, weil sie eigene Dateien mit eigener `LICENSE` sind.
- Schließen mit Esc, „Schließen“ oder einem Klick daneben. Die übrigen Bedienelemente erreicht bisher nur die Maus, wie im Update-Dialog.
- **Technik:** `cargo xtask licenses` schreibt die Liste mit cargo-about nach `crates/strax-app/assets/licenses.txt`; nach jeder Änderung an `Cargo.lock` neu ausführen, die CI prüft es mit `--check`. Das Programm liest sie erst, wenn der Reiter Lizenzen zum ersten Mal erscheint. Commit und Datum setzt `crates/strax-app/build.rs` (`STRAX_COMMIT` und `SOURCE_DATE_EPOCH` gehen vor).

### Updates

Strax sucht einmal am Tag nach einer neuen Version, frühestens 10 s nach dem ersten Bild, und zeigt sie nur über den Knopf in der Kopfzeile an; ein Dialog öffnet sich nie von selbst. Abschaltbar in den Einstellungen („Look for updates“) bzw. mit `check_for_updates = false`. Technik und Wege je Paket: `docs/RELEASE.md`, „Updates“.

Der Update-Dialog (Knopf in der Kopfzeile oder Menü › Nach Updates suchen) sieht aus wie die übrigen Dialoge: Karte auf `ui.ribbon`, höchstens 600 px breit, Abdunkeln wie beim Einstellungsdialog.

- **Neue Version:** Titel „Strax 0.2.0 is available“, darunter die laufende Version und die Abschnitte des Changelogs aller Versionen dazwischen, neueste zuerst: Version und Datum halbfett, Überschriften wie `Added` klein in `ui.text_muted`, Listenpunkte mit •. Im Changelog umbrochene Zeilen werden zusammengefügt, der Dialog bricht selbst um. Ab 300 px Höhe scrollt die Liste. Darunter ein Satz in `ui.text_muted`, was der Hauptknopf hier tut.
- **Knöpfe:** links „Release page“ als flacher Textknopf; rechts der Hauptknopf je Installation („Install update“, „Download update“, „Update in terminal“ oder „Open download page“), „Skip this version“ und „Later“. Während des Herunterladens steht statt des Hauptknopfs „Downloading … “ in der Zeile darüber.
- **Fehler** (keine Verbindung, falsche Prüfsumme) stehen in `ui.warning` an der Stelle des Satzes; der Hauptknopf wird „Open download page“.
- **Ohne neue Version** (nur nach Menü › Nach Updates suchen): „Looking for updates“, dann „Strax is up to date“ oder „No answer about updates“ mit der Meldung von curl bzw. wget.
- **Danach:** AppImage: „Strax 0.2.0 is installed“ mit „Restart now“ und „Later“. AUR: „The update runs in <Terminal>“. deb und rpm: Der Dialog verweist auf die Paketverwaltung, „Open download page“ öffnet die Release-Seite. MSI und Disk-Image schließen Strax sofort; ungespeicherte Tabs kommen wie beim Beenden beim nächsten Start wieder.
- Esc und „Later“ schließen den Dialog. Solange er offen ist, gehen keine Tasten an den Text.

## Menüband

### Aufbau

- Karte mit 14 px Eckenradius, Hintergrund `ui.ribbon`, 1-px-Rand `ui.border`, im hellen Theme ein Hauch Schatten, im dunklen keiner.
- Gruppen nebeneinander, durch 1-px-Linien getrennt, Gruppenname unten mittig (12,5 px, `ui.text_muted`).
- **Große Knöpfe:** mindestens 76 px breit, Icon 28 px über der Beschriftung (13,5 px). Für die wichtigste Aktion einer Gruppe.
- **Kleine Knöpfe:** 40 px hoch, Icon 19 px links neben der Beschriftung (14 px), in zwei Reihen gestapelt.
- Schalter (zum Beispiel Leerraum) zeigen ihren Zustand als Fläche `accent.soft` mit Text `accent.strong`.
- **Zu schmal:** Passt das Menüband nicht in die Breite, zeigen die kleinen Knöpfe einer Gruppe nur noch ihr Icon (39 × 40 px), Gruppe für Gruppe von rechts, bis es passt, wie in Office. Entschieden von Tim am 11. Dezember 2026, nachdem die deutsche Oberfläche „Start“ bei 1200 px zum Scrollen gebracht hatte. Große Knöpfe und Gruppennamen behalten ihre Beschriftung, ebenso kleine Knöpfe, deren Beschriftung einen Zustand zeigt („Breite: 4“, „Stop“). Name, Kürzel und Erklärung stehen im Tooltip; KeyTips bleiben, wo sie waren. Reicht auch das nicht, scrollt das Menüband waagerecht. Ganze Gruppen klappen nicht zu einem einzigen Knopf zusammen (schlecht auffindbar).
  - Bei 1200 px (neues Fenster): Englisch zeigt alles beschriftet außer der Gruppe „Compare“; Deutsch zeigt in „Start“ Suchen, Zeilen und Einfügen als Icons, in „Ansicht“ Vergleichen. Bei 760 px passt jeder Reiter ohne Scrollen.
  - Technik: `crates/strax-app/src/first_fit.rs` baut die Fassungen erst beim Layout, von der vollen zur knappsten, und nur bis eine passt; solange Breite und Inhalt gleich bleiben, nur die zuletzt gezeigte. Kosten: beim Tippen nicht messbar, beim Start mit deutscher Oberfläche bei 1200 px rund 0,5 ms, weil das erste Bild vier Fassungen misst (`docs/measurements/results-linux-software-ribbon-fit-*.md`).

### Reiter und Inhalte

„Beschlossen“ heißt: Die Funktion steht schon im Konzept. „Kandidat“ heißt: Die Funktion war im Entwurf zu sehen, ist aber nicht beschlossen und muss die Prüffrage aus `CLAUDE.md` bestehen. Kandidaten werden erst gebaut, wenn Tim sie freigibt.

| Reiter | Gruppe | Inhalt | Status |
| --- | --- | --- | --- |
| Start | Datei | Neu (groß, Strg+N, KeyTip N): ein leerer Tab, ganz vorne, weil das Plus der Tableiste leicht zu übersehen ist | beauftragt (Tim, 11. Dezember 2026); „Nächstes Vorkommen“ hat seitdem den KeyTip O |
| Start | Zwischenablage | Einfügen (groß), Ausschneiden, Kopieren | beschlossen |
| Start | Verlauf | Rückgängig, Wiederholen | beschlossen |
| Start | Auswahl | Nächstes Vorkommen (Strg+D), Alle Vorkommen (Strg+Umschalt+L); der Tooltip von „Alle Vorkommen“ nennt die Spaltenauswahl (Umschalt+Alt+Ziehen) | beschlossen |
| Start | Suchen | Suchen (groß), Ersetzen, Gehe zu Zeile | beschlossen |
| Start | Suchen | In Dateien suchen (im Ordner des Fensters, sonst im Ordner der Datei oder einem gewählten) | freigegeben |
| Start | Suchen | Lesezeichen (klein, KeyTip B, öffnet eine Auswahl; siehe „Lesezeichen“) | beauftragt (M25) |
| Start | Zeilen | Duplizieren, Löschen | freigegeben |
| Start | Einfügen | Datum und Uhrzeit (Auswahl der Formate mit der aktuellen Zeit als Beschriftung), Zahlen (Formular wie der Spalteneditor von Notepad++) | beauftragt (Tim, 11. Dezember 2026, M23); in Start statt Werkzeuge, weil Werkzeuge sonst nicht in 1200 px passt (gemessen auf Xvfb) und Notepad++ beides im Menü Bearbeiten führt |
| Ansicht | Bereiche | Dateibaum, Terminal | beschlossen (Terminal am 5. Dezember 2026 beauftragt, M17; beide am 6. Dezember 2026 aus „Anzeigen“ hierher, weil es dort um Zeichen geht, nicht um die Oberfläche, Tim) |
| Ansicht | Fenster | Geteilte Ansicht (Schalter, Strg+2, KeyTip I), Neues Fenster (Strg+Umschalt+N, KeyTip N) | beauftragt (Tim, 23. Dezember 2026: aus dem Menü hierher) |
| Ansicht | Anzeigen | Leerraum, Zeilenenden, Zeilenumbruch | beschlossen; Zeilenumbruch beauftragt (Tim, 11. Dezember 2026, M27); abschaltbare Zeilennummern nicht freigegeben |
| Ansicht | Schriftgröße | Größer, Kleiner, 100 % | beschlossen |
| Ansicht | Vergleichen | Mit Datei vergleichen, Mit Tab vergleichen (groß), Mit gespeicherter Fassung, Mit letztem Commit, Mit Zwischenablage; jede Beschriftung sagt „Compare with …“, das Icon allein reicht nicht (Tim) | beschlossen („Mit letztem Commit“ mit Git, M21, 9. Dezember 2026) |
| Kodierung | Zeichensatz | aktueller Zeichensatz (groß), öffnet „Neu öffnen mit …“ (nur für eine Datei auf der Platte) und „Speichern mit …“, wie in der Statusleiste | beschlossen |
| Kodierung | Zeilenende | aktuelles Zeilenende (groß), öffnet dieselbe Auswahl wie die Statusleiste; Umwandeln ist ein Undo-Schritt | beschlossen |
| Kodierung | Einrückung | Leerzeichen, Tabs, Breite | beschlossen |
| Sprache | Sprache | aktuelle Sprache (groß); ihre Liste beginnt mit „Detect automatically“ | beschlossen |
| Sprache | Kommentare | Zeile kommentieren, Block kommentieren | freigegeben |
| Sprache | Falten | Alles falten (Strg+K Strg+0), Alles entfalten (Strg+K Strg+J); siehe „Codefaltung“ | beauftragt (Tim, 11. Dezember 2026, M28) |
| Werkzeuge | Text | Sortieren, Groß/klein, Duplikate entfernen, Leerzeichen am Zeilenende entfernen, Leerzeilen entfernen | freigegeben |
| Werkzeuge | Umwandeln | Base64, URL-Kodierung, JSON formatieren, Prüfsumme (MD5, SHA-1, SHA-256, SHA-512) | freigegeben; Prüfsumme beauftragt (Tim, 11. Dezember 2026, M23) |
| Werkzeuge | Bytes | Hex-Editor (groß) | beauftragt (5. Dezember 2026 als Hex-Ansicht, M18; am 6. Dezember 2026 aus Ansicht › Anzeigen hierher, für Tim ein Werkzeug) |
| Werkzeuge | Makro | Aufnehmen, Abspielen | freigegeben |

Tim hat am 3. Dezember 2026 freigegeben: Zeilen und Kommentare, Text-Werkzeuge und Umwandeln, In Dateien suchen, Makros. Nicht freigegeben: Zeilenumbruch und abschaltbare Zeilennummern; sie entfallen. Damit bleibt der Reiter „Werkzeuge“. (Den Zeilenumbruch hat Tim am 11. Dezember 2026 doch beauftragt, M27.)

Am 4. Dezember 2026 hat Tim den Reiter „Ansicht“ aufgelöst: Tab-Position und Theme stehen in den Einstellungen, weil sie selten geändert werden und das Theme später dort auch bearbeitet wird; Anzeigen und Schriftgröße sind in „Start“ aufgegangen. „Start“ war damit rund 1700 px breit und scrollte schon im Standardfenster (1200 px) waagerecht.

Deshalb hat Tim das Menüband am selben Tag neu verteilt: „Ansicht“ ist wieder ein Reiter, mit Anzeigen, Schriftgröße und Vergleichen (wie in IntelliJ unter „View › Compare With“; ein Vergleich ist eine Ansicht zweier Texte). Sortieren und Groß/klein haben kein Tastenkürzel und wandeln Text um wie die übrigen Text-Werkzeuge; sie stehen jetzt in Werkzeuge › Text. „Start“ behält, was man täglich braucht und meist per Kürzel kennt. Gemessen auf Xvfb (x-Position des letzten gezeichneten Pixels im Menüband, Fensterbreite 2560 px): Start 892 px (vorher 1703), Ansicht 913, Kodierung 395 (vorher 700), Sprache 252 (vorher 409), Werkzeuge 986 (vorher 1257). Jeder Reiter passt damit in ein Fenster von 1000 px; der Sitzungszustand speichert den Reiter nicht, es verschiebt sich also nichts.

Ebenfalls am 4. Dezember 2026 hat Tim Knöpfe gestrichen, die nur wiederholen, was einen Klick entfernt schon da ist: „Spaltenauswahl“ (zeigte nur einen Hinweis, wie man zieht; der steht jetzt im Tooltip von „Alle Vorkommen“), „Automatisch erkennen“ und „Alle Sprachen …“ (dieselbe Liste wie der große Sprachknopf) sowie die drei großen Knöpfe LF, CRLF und CR (jetzt ein Knopf mit der Auswahl der Statusleiste). Danach auch „Neu öffnen mit …“ und „Speichern mit …“: der große Zeichensatz-Knopf bot genau diese beiden. Kodierung folgt damit demselben Muster wie Zeilenende und Sprache (der aktuelle Wert groß, die Auswahl beim Klick); „Speichern mit …“ braucht dafür einen Klick mehr. Kodierung schrumpft von rund 700 auf 395 px.

### Verhalten

- **Einklappen:** Strg+F1 oder der Pfeil rechts in der Kopfzeile. Eingeklappt bleiben nur die Reiter sichtbar; ein Klick auf einen Reiter öffnet das Menüband vorübergehend über dem Text, bis eine Aktion gewählt oder Esc gedrückt wird. Der Zustand bleibt in der Sitzung erhalten.
- **Standard:** ausgeklappt.
- **Tastatur:** Alt (macOS: Ctrl+F2) zeigt Zugriffsbuchstaben an Reitern und Knöpfen (wie Office-KeyTips), zum Beispiel Alt, V, B für Ansicht › Bereiche › Dateibaum (B wie Strg+B). Pfeiltasten wandern zwischen Knöpfen, Tab zwischen Gruppen.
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

Einstellung `tab_position = "top" | "left" | "right"`, Standard `"top"`. Umschaltbar in den Einstellungen (Appearance › Tabs), wirkt sofort ohne Neustart.

- **Oben:** Tableiste unter dem Menüband in `ui.chrome`. Viele Tabs: Die Leiste scrollt waagerecht, ein Knopf am Ende zeigt die Liste aller Tabs.
- **Links / rechts:** Spalte in `ui.chrome`, 236 px breit, per Ziehen 180–400 px, mit 1-px-Linie zum Editor. Tabs 46 px hoch, untereinander, mit 4 px Abstand; der Ordner bei gleichen Namen steht als zweite Zeile darunter. Am Ende „Neuer Tab“ mit gestricheltem Rand. Viele Tabs: Die Spalte scrollt senkrecht.
- Die Spalte zeigt **nur offene Tabs**: keine Dateiliste, kein Dateibaum, keine weiteren Bereiche. Der Dateibaum ist eine eigene Spalte (siehe „Ordner“).

Alle Bedienregeln aus dem Konzept (Strg+Tab, Mittelklick, Ziehen ordnet um, Kontextmenü) gelten in allen drei Positionen. Beim Ziehen bewegt sich der Tab entlang der Leiste bzw. Spalte.

## Ordner

Mit Menü › Ordner öffnen … bekommt ein Fenster einen Ordner. Drei Dinge arbeiten mit ihm: Dateibaum, Schnell öffnen und In Dateien suchen; In Dateien suchen geht auch ohne ihn. Alle drei erscheinen nur auf Abruf; ein Fenster ohne Ordner sieht aus wie vorher. Gebaut mit M14.

Eine gemeinsame Bildsprache, damit es eine Art Liste ist und nicht drei:

- **Zeilen** 32 px hoch, 8 px Radius, die ganze Breite ist Klickfläche; Hover wie bei flachen Knöpfen.
- **Auswahl** als Fläche `accent.soft`. Hat der Baum die Tastatur nicht, zeigt er seine Auswahl ruhiger als `ui.tab_hover`.
- **Gefundene Buchstaben** in `accent.strong` und unterstrichen, Treffer in der Ergebnisliste wie im Editor als Fläche `accent.soft` mit Schrift in `accent.strong`. Nicht fett: cosmic-text 0.15 formt ein Wort aus ASCII-Zeichen in einem Stück mit der Schrift seines ersten Buchstabens, ein fetter Buchstabe mitten im Wort machte also den Rest des Worts fett oder gar nichts. Ordnerangaben gedämpft (`ui.text_muted`, 13,5 px) hinter dem Namen.
- **Position:** Ist die Liste länger als der Platz, zeigt ein 3 px schmaler Balken in `ui.border` rechts, wo man ist. Das Mausrad scrollt drei Zeilen je Raste. Gebaut werden nur die sichtbaren Zeilen, auch bei 100 000 Einträgen.
- **Karten** (Schnell öffnen, In Dateien suchen) wie die Suchleiste: `ui.chrome`, 14 px Radius, 1-px-Rand, Schatten wo es Schatten gibt, 8 px Innenabstand, dasselbe Suchfeld mit Akzentrand und dieselben Knöpfe.
- **Hinweise** statt leerer Flächen, als gedämpfter Satz an der Stelle der Liste, zum Beispiel „Reading …“, „The folder is empty.“, „No file matches.“.

### Dateibaum

- Eigene Spalte, 236 px breit wie die Tab-Spalte, Fläche `ui.chrome`, 1-px-Linie zum Editor, Innenabstand 10 px oben und unten, 8 px seitlich.
- **Höhe:** vom Menüband bis zur Statusleiste. Bei Tabs oben steht die Tableiste nur über dem Text, nicht über dem Baum; der Ordnername steht auf einer Höhe mit den Tabs (Tim, 4. Dezember 2026: „die volle Höhe haben und nicht unter den Tabs sitzen“). Die 1-px-Linie unter der Tableiste reicht ebenfalls nur über den Text.
- **Seite:** gegenüber der Tab-Spalte. Tabs oben oder rechts: Baum links. Tabs links: Baum rechts. Baum und Tabs teilen sich nie eine Spalte.
- **Kopf:** Ordnername (Schrift 600) und ein ×-Knopf (28 px), der den Baum ausblendet.
- **Zeilen:** 14 px Einzug je Ebene. Ordner mit Pfeil (zu ›, auf ⌄; 16 px) und Schrift 500; Dateien in Schrift 400 ohne Pfeil, dessen Platz frei bleibt, damit die Namen einer Ebene bündig stehen. Ordner, die nicht gelesen werden können, gedämpft. Reihenfolge: Ordner zuerst, dann Dateien, je nach Name ohne Groß-/Kleinschreibung.
- **Git:** Liegt der Ordner in einem Git-Repository, steht rechts in der Zeile einer geänderten Datei ein Buchstabe in der Farbe ihrer Art (M21): `M` geändert und `R` umbenannt in `diff.changed_mark`, `A` neu im Index und `U` nicht verfolgt in `diff.added_mark`, `D` gelöscht und `!` Konflikt in `diff.removed_mark`. Ein Ordner, in dem etwas geändert ist, trägt dort einen Punkt `•` in `diff.changed_mark`. Der Name selbst behält seine Farbe; den Zustand trägt der Buchstabe, damit er nicht nur an der Farbe hängt. Der Stand kommt von `git status` im Hintergrund, wenn der Baum erscheint, das Fenster den Fokus bekommt, gespeichert wird und Git selbst etwas ändert (Commit, Checkout; beobachtet wird dafür der Ordner `.git`, solange der Baum zu sehen ist). Ohne `git` auf dem Rechner oder außerhalb eines Repositorys gibt es keine Buchstaben und keine Meldung.
- **Was fehlt:** was `.gitignore` (in einem Repository) oder `.ignore` ausschließt, und die Ordner der Versionsverwaltung. Versteckte Dateien wie `.gitignore` oder `.github` stehen im Baum, wie in anderen Editoren.
- **Ein- und ausblenden:** Ansicht › Bereiche › Dateibaum (Schalter) oder Strg+B, je Fenster; der Zustand bleibt in der Sitzung. Nach Datei › Ordner öffnen ist der Baum offen. Ohne Ordner fragen Schalter und Strg+B nach einem Ordner. Standard: kein Ordner, also kein Baum.
- **Lesen:** Ein Ordner wird erst gelesen, wenn er aufgeklappt wird (eine Ebene, im Hintergrund); bis dahin steht „Reading …“. Was auf der Platte dazukommt, verschwindet oder umbenannt wird, erscheint nach 150 ms Ruhe von selbst. Beobachtet werden nur die sichtbaren Ordner, jeder für sich und nicht rekursiv. Ausgeblendet beobachtet der Baum nichts; beim Einblenden liest er die sichtbaren Ordner neu.
- **Maus:** Klick auf eine Datei öffnet sie in einem Tab oder zeigt ihren Tab; Klick auf einen Ordner klappt ihn auf oder zu.
- **Tastatur:** Ein Klick in den Baum gibt ihm die Tastatur, Strg+B beim Einblenden ebenso. Pfeil auf/ab wandert, Bild auf/ab seitenweise, Pos1/Ende zum ersten und letzten Eintrag. Pfeil rechts klappt einen Ordner auf, bei offenem Ordner geht es zum ersten Eintrag darin; Pfeil links klappt zu, sonst geht es zum Elternordner. Enter öffnet die Datei (die Tastatur geht an den Text) oder klappt den Ordner. Esc oder ein Klick in den Text gibt die Tastatur an den Text zurück.

### Schnell öffnen

- Datei › Schnell öffnen … oder Strg+P. Eine Karte, 640 px breit, waagerecht mittig, 6 px unter der Kopfzeile, also über Menüband und Text. Ein Klick daneben oder Esc schließt sie; solange sie offen ist, gehen alle Tasten in ihr Feld. Ausgenommen sind die Tastenkürzel des Programms wie in der Suchleiste (Strg+, öffnet die Einstellungen, statt ein Komma zu tippen), und solange Alt die Zugriffsbuchstaben zeigt oder ein Menü oder Dialog offen ist, bekommt das Feld keine Tasten.
- **Liste:** bis zu 12 Zeilen (in einem niedrigen Fenster weniger, mindestens 3), höchstens 100 Vorschläge. Je Zeile der Dateiname (Schrift 500) und dahinter der Ordner relativ zum geöffneten Ordner, gedämpft; gefundene Buchstaben in beiden hervorgehoben. Pfeil auf/ab und Bild auf/ab wählen, Enter oder Klick öffnet, die Karte schließt sich.
- **Rangfolge** (`rank_matches` im Kern): Die Buchstaben müssen in dieser Reihenfolge vorkommen, Lücken sind erlaubt; durch Leerzeichen getrennte Wörter in beliebiger Reihenfolge. Vorne liegt, was am Anfang eines Pfadteils oder Worts trifft, was zusammenhängend trifft und wessen Wort ganz im Dateinamen steht; bei Gleichstand der kürzere Pfad. Ohne Suchtext stehen die zuletzt geöffneten Dateien des Ordners oben, danach alle Dateien in der Reihenfolge des Ordners.
- **Dateiliste:** Beim ersten Öffnen wird der Ordner im Hintergrund durchlaufen (Regeln wie im Baum); im Feld steht so lange „Listing …“. Bei jedem weiteren Öffnen erscheint sofort die vorige Liste, und der Ordner wird im Hintergrund erneut durchlaufen; hat sich etwas geändert, wird neu sortiert. Ein anderer Ordner bricht das Durchlaufen ab. Bei mehr als 100 000 Dateien wird in den ersten 100 000 gesucht, ein Hinweis sagt das.
- **Ohne Ordner** bietet die Karte die zuletzt geöffneten Dateien an; gibt es keine, sagt ein Satz, dass hier mit einem Ordner dessen Dateien stünden. Kopien von Dateien auf einem Server stehen dort mit ihrem Namen `ssh://…`.
- **Server:** Beginnt der Suchtext mit `ssh://` oder `sftp://`, sagt ein gedämpfter Satz unter dem Feld, was Enter tut („Enter fetches nginx.conf from server with sftp, using your SSH keys or agent.“), oder was am Namen fehlt („Type ssh://[user@]server/path/to/file: the server is missing.“). Enter öffnet dann die Datei vom Server statt eines Vorschlags. Der Platzhalter im leeren Feld nennt die Möglichkeit („Go to a recent file, or ssh://server/path“).

### In Dateien suchen

- Start › Suchen › In Dateien suchen oder Strg+Umschalt+F, immer verfügbar. Eine Karte am Platz der Suchleiste: oben rechts im Editor, 12 px Abstand, 600 px breit. Kein Bereich unter dem Text und keine Seitenleiste (Grundsatz 6). Öffnen schließt die Suchleiste und umgekehrt.
- **Kopf:** Suchfeld und die Knöpfe der Suchleiste: Groß-/Kleinschreibung (Aa), ganzes Wort (ab), regulärer Ausdruck (.*), Schließen. Eine Auswahl innerhalb einer Zeile wird beim Öffnen zum Suchtext.
- **Ordner:** Gesucht wird im Ordner des Fensters; hat es keinen, im Ordner der aktiven Datei, sonst im Home-Ordner. Rechts in der Zeile der Zusammenfassung steht der Ordnername als flacher Knopf mit Ordner-Icon; ein Klick fragt mit dem Ordner-Dialog des Systems nach einem anderen. Der gewählte Ordner gilt nur für die Suche: Er wird nicht der Ordner des Fensters und öffnet keinen Dateibaum (Tim, 4. Dezember 2026: suchen, „ohne dass ich einen Ordner öffnen muss“). Er bleibt, bis das Fenster einen neuen Ordner bekommt.
- **Zusammenfassung** darunter, eine gedämpfte Zeile: bei leerem Feld „Type to search the files in <Pfad>.“, „Searching …“, „12 matches in 3 files so far …“ (zählt während der Suche mit), „12 matches in 3 files“, „No matches“, bei einem ungültigen Ausdruck dessen Fehler. Bei 10 000 Treffern hört die Suche auf und bittet, sie einzugrenzen.
- **Ergebnisliste:** 8 Zeilen, gruppiert nach Datei. Dateizeile: Name (Schrift 600), Ordner gedämpft, Trefferzahl rechts. Darunter die Trefferzeilen: Zeilennummer rechtsbündig in einer 44-px-Spalte, gedämpft; dann die Zeile ab höchstens 24 Zeichen vor dem Treffer, der Treffer wie im Editor als Fläche `accent.soft` mit 4 px Radius und Schrift in `accent.strong`.
- **Suchen:** Nach 120 ms Tipp-Pause beginnt die Suche im Hintergrund; jede neue Eingabe oder Option bricht die laufende ab. Der erste Treffer erscheint sofort, die weiteren in Schüben (alle 40 ms oder je 500), damit die Liste ruhig wächst.
- **Öffnen:** Enter, Klick auf eine Trefferzeile oder Pfeil auf/ab und Enter öffnet die Datei (oder zeigt ihren Tab) und wählt den Treffer aus. Die Karte bleibt offen und behält die Tastatur; mit Pfeil ab und Enter geht es zum nächsten Treffer. Ein Klick auf eine Dateizeile öffnet deren ersten Treffer.
- **Platz:** Solange die Karte offen ist, hält der Text oben ihren größtmöglichen Platz frei, wie bei der Suchleiste; ein gewählter Treffer liegt nie unter der Karte. Liegt die Cursorzeile beim Öffnen unter der Karte, rückt der Text nach unten.
- Esc oder × schließt die Karte, der Suchtext bleibt für das nächste Öffnen. Versteckte Dateien durchsucht sie nicht (Regel des Kerns, `folder_search.rs`).

### Tastatur und Fokus

Die Tastatur gehört genau einem von vier Orten: dem Text, dem Dateibaum, der Karte „In Dateien suchen“ oder dem Terminal (siehe „Terminal“); Schnell öffnen nimmt sie, solange es offen ist. Ein Klick wählt den Ort, Esc kehrt zum Text zurück. Tastenkürzel wie Strg+S, Strg+B, Strg+P oder Strg+Tab wirken überall, auch aus den Feldern der Suchleiste und der Karte (siehe „Suchleiste“), Bearbeitungsbefehle nur im Text: Strg+V im Baum fügt nichts in den Text ein.

## Editor-Fläche

- Hintergrund `editor.background`, Innenabstand oben und unten 16 px, rechts 24 px.
- **Zeilennummern:** Spalte mit 24 px Abstand zum Text, rechtsbündig, Farbe `editor.line_number`; die Spalte wächst mit der Stellenzahl. Die aktuelle Zeile hat Nummer in `editor.foreground` und Hintergrund `editor.current_line` über die ganze Breite.
- **Cursor:** Strich, 2 px, `editor.cursor` (Akzentfarbe). Blinken an, im Remote-Modus aus.
- **Auswahl:** `editor.selection`; Syntaxfarben bleiben in der Auswahl erhalten.
- **Suchtreffer:** `editor.find_match` als Fläche mit 4 px Radius, der aktuelle Treffer zusätzlich mit 1,5-px-Rand in `editor.cursor`.
- **Unsichtbare Zeichen:** `·` für Leerzeichen, `→` für Tab, `LF`/`CRLF`/`CR` als kleines Kürzel am Zeilenende, alles in `editor.whitespace`.
- **Git-Änderungen** (M21): 7 px rechts der Zeilennummern ein 3 px breiter Strich neben jeder Zeile, die sich seit dem letzten Commit geändert hat: durchgehend in `diff.added_mark` für neue Zeilen, gestrichelt (3 px Strich, 2 px Lücke) in `diff.changed_mark` für geänderte, und wo Zeilen entfernt wurden ein kurzer Querbalken (7 × 4 px) in `diff.removed_mark` auf der Grenze zwischen den Zeilen davor und danach. Strich und Strichelung unterscheiden neu und geändert auch ohne Farbe. Siehe „Git“.

### Suchleiste

- Schwebt oben rechts im Editor (12 px Abstand), Karte in `ui.chrome` mit Rand und Schatten (`ui.shadow`), 14 px Radius.
- Suchfeld 42 px hoch mit 1,5-px-Rand in Akzentfarbe, Trefferzähler im Feld („3 Treffer“, „2 von 5“).
- Knöpfe: vorheriger, nächster Treffer, Groß-/Kleinschreibung, ganzes Wort, regulärer Ausdruck, Ersetzen (klappt ein zweites Feld darunter auf), Schließen.
- Strg+F öffnet und markiert den Suchbegriff, Esc schließt und gibt den Fokus an den Text zurück. Die Suchleiste verdeckt nie die Cursorzeile; liegt sie darunter, scrollt der Text.
- **Tastatur im Suchfeld:** Die Tastenkürzel des Programms wirken auch, während ein Feld der Suchleiste die Tastatur hat: Strg+, öffnet die Einstellungen (statt ein Komma zu tippen), Strg+P, Strg+B, Strg+Tab, Strg+S, F3, Strg+Plus/Minus/0 und Strg+Umschalt+8 wirken wie im Text. Beim Feld bleiben Tippen, die Bearbeitungstasten und seine eigenen Strg+A, Strg+C, Strg+X und Strg+V. Was das Feld davon nicht nutzt (Strg+Z, Strg+D, Strg+/, Bild ab, Pfeil ab, Strg+K), verfällt und ändert nie den Text dahinter. Tab und Umschalt+Tab wandern im Kreis zwischen Such- und Ersetzungsfeld, mit nur einem Feld bleibt der Fokus dort; nach einem Klick auf eine Option führt Tab zurück ins Suchfeld. Enter sucht weiter, Umschalt+Enter zurück. Zeigt Alt die Zugriffsbuchstaben oder ist ein Menü oder Dialog offen, bekommt das Feld keine Tasten: Alt, F, T öffnet auch aus dem Suchfeld die Einstellungen, und was im Dialog getippt wird, landet nicht im Suchfeld dahinter. Die Tastenkürzel und die Sperre wirken genauso im Feld von „In Dateien suchen“; dort bewegen Pfeiltasten, Bild auf/ab und Enter aber die Ergebnisliste. Regel im Code: `keymap::field_key`.
- Suchleiste und „In Dateien suchen“ (siehe „Ordner“) stehen am selben Platz; es ist immer nur eine von beiden offen.

## Terminal

Jeder Tab kann ein Terminal haben (M17). Ansicht › Bereiche › Terminal oder Strg+J (macOS Cmd+J, zusätzlich Strg+` außer auf macOS, wo Cmd+` die Fenster wechselt) startet es beim ersten Mal im Ordner der Datei des Tabs, bei einem Tab ohne Datei im Home-Verzeichnis, und gibt ihm die Tastatur. Hat das Terminal die Tastatur, blendet dieselbe Taste es aus; hat der Text sie, holt sie das Terminal zurück.

- **Platz:** unter dem Text, über die Breite der Textspalte (der Dateibaum und eine Tab-Spalte bleiben daneben). Oben eine 5 px hohe Zone mit einer 1-px-Linie in `ui.border`, die sich ziehen lässt (Mauszeiger „Größe senkrecht“); das Terminal ist mindestens 96 px und höchstens 80 % des Fensters hoch, anfangs 260 px. Die Höhe gilt für alle Tabs und Fenster und wird nicht in der Sitzung gespeichert.
- **Kopf:** 30 px in `ui.chrome`: „Terminal“ (Oberflächenschrift, 600), daneben der Startordner in `ui.text_muted` (wird abgeschnitten, wenn er nicht passt), rechts × wie am Tab, das das Terminal ausblendet; die Shell läuft weiter.
- **Fläche:** `editor.background`, Innenabstand 8 px links und rechts, 4 px oben und unten. Schrift, Größe und Zeilenhöhe wie im Editor, auch beim Zoom; eine Zelle ist so breit wie eine Ziffer der Editorschrift. Text ohne eigene Farbe in `editor.foreground`. Die 16 Grundfarben sind die Terminalpaletten von VS Code Dark+ bzw. Light+, je nachdem, ob `editor.background` dunkel oder hell ist; die übrigen 240 sind xterms Würfel und Graustufen, Echtfarben kommen unverändert. Fett und kursiv nehmen den Schnitt der Editorschrift, soweit es ihn gibt; „schwach“ zeichnet mit 60 % Deckkraft.
- **Cursor:** in `editor.cursor`. Mit Tastatur ein ausgefüllter Block mit dem Zeichen darunter in der Hintergrundfarbe, ohne Tastatur nur sein Umriss; verlangt das Programm Strich oder Unterstrich, wird der gezeichnet. Er blinkt nie. Im Rückblick und wenn das Programm ihn versteckt, fehlt er.
- **Auswahl:** Ziehen mit der Maus wählt von Zellkante zu Zellkante, Fläche in `editor.selection`. Strg+Umschalt+C (macOS Cmd+C) kopiert sie; Tippen, Scrollen oder eine neue Größe heben sie auf.
- **Mausrad:** blättert im Rückblick (2 000 Zeilen); Tippen springt zurück ans Ende. Auf dem zweiten Bildschirm (less, vim, htop) gibt es keinen Rückblick, dort sendet das Rad Pfeiltasten, wie xterm.
- **Tasten:** Alles geht an die Shell, auch Strg+Buchstabe (Strg+W, Strg+R, Strg+N), Esc und F1–F12. Beim Programm bleiben nur: Strg+J und Strg+`, Strg+Tab und Strg+Bild auf/ab (Tabs), Strg+Komma und Strg+Plus/Minus/0, und Strg+Umschalt+Buchstabe wie in den Terminals unter Linux: Strg+Umschalt+C kopiert, Strg+Umschalt+V fügt ein, Strg+Umschalt+T, +N, +F, +S wirken wie im Text. Eine Shell unterscheidet Strg+Umschalt+X nicht von Strg+X, ihr fehlt also nichts. Unter macOS erreicht Cmd nie die Shell; Cmd+C und Cmd+V kopieren und fügen ein, alle anderen Cmd-Kürzel wirken wie im Text. Alt (Option unter macOS) sendet Escape vor der Taste, außer wo es Zeichen setzt (AltGr unter Windows, Option unter macOS). Regel im Code: `keymap::terminal_action`, `terminal::keys`.
- **Ende:** `exit` schließt das Terminal, der Text bekommt die Tastatur. Schließen des Tabs beendet die Shell. Ein Tab mit laufendem Terminal wird nicht mehr als „leer“ ersetzt, wenn eine Datei geöffnet wird.
- **Startzeit:** Vor dem ersten Bild geschieht nichts; Pseudokonsole, Threads und der Kanal für ihre Meldungen entstehen mit dem ersten Terminal. Ein verstecktes Terminal oder eines in einem Tab im Hintergrund weckt das Fenster nicht: seine Ausgabe wird erst gemeldet, wenn es wieder gezeichnet wurde.

Auf Xvfb geprüft (5. Dezember 2026, Software-Renderer, bash): Start im Ordner der Datei und im Home-Verzeichnis, Farben, fett, kursiv, unterstrichen, invertiert, Echtfarbe, Cursor, Rückblick mit dem Rad, less auf dem zweiten Bildschirm mit dem Rad, Ziehen der Trennlinie (`stty size` folgt), Auswahl kopieren und in den Text einfügen, Einfügen ins Terminal (bash markiert es als „bracketed paste“), eigenes Terminal je Tab, Strg+Tab aus dem Terminal, `exit`, Schließen des Tabs beendet die Shell. 300 000 Zeilen (`time seq 1 300000`) laufen im Debug-Build in 0,76 s durch.

## Hex-Ansicht

Werkzeuge › Bytes › Hex editor (KeyTip H, ohne Tastenkürzel) zeigt statt des Textes die Bytes des aktiven Tabs (M18) und lässt sie ändern, als Hex-Ziffern wie als Zeichen (M19), markieren, kopieren, einfügen und durchsuchen (M20); derselbe Knopf, eingeschaltet dargestellt, oder × im Kopf bringen den Text zurück. Die Ansicht kommt von der Hex-Extension (`extensions/hex`, `docs/EXTENSIONS.md`); Strax zeichnet, was sie liefert, und hält selbst Cursor, Änderungen und Rückgängig (`crates/strax-app/src/byte_editor.rs`).

- **Welche Bytes:** Hat der Tab keine ungespeicherten Änderungen, die Datei auf der Platte, gelesen nur so weit, wie der Bildschirm Zeilen braucht. Sonst, oder für einen Tab ohne Datei, die Bytes, die Speichern jetzt schreiben würde (Zeichensatz, BOM und Zeilenenden des Tabs); sie werden im Thread der Extensions kodiert, nicht in der Oberfläche. Die Ansicht zeigt den Stand beim Einschalten; aus- und wieder einschalten liest neu. Ändert sich die Datei auf der Platte, solange sie gezeigt wird, bleibt die Länge vom Einschalten; was dahinter fehlt, bleibt leer.
- **Kopf:** 30 px in `ui.chrome` wie beim Terminal: der Name der Ansicht („Hex“, Oberflächenschrift, 600), daneben in `ui.text_muted` „16 423 bytes, as on disk“ bzw. „…, as saving would write them“, nach einer Änderung „16 424 bytes, changed“ (Tausender mit schmalem Leerzeichen), solange sie öffnet „Opening …“; rechts davon „Offset 0x1a · Overwrite“ bzw. „· Insert“, mit Markierung „Offset 0x1e · 4 selected · Overwrite“, dann ×. Eine Meldung des Tabs (etwa ein gescheitertes Speichern) steht an Stelle der Größe in `ui.warning`.
- **Fläche:** `editor.background`, Innenabstände wie im Editor (16 px links, oben und unten). Schrift, Größe und Zeilenhöhe wie im Editor, auch beim Zoom. Je Zeile Versatz (acht Hex-Ziffern, mehr ab 4 GiB), 16 Bytes in zwei Gruppen zu acht, dann dieselben Bytes als ASCII mit `.` für alles Nichtdruckbare; 76 Zeichen, bei 100 % rund 640 px. Was nicht passt, wird abgeschnitten; waagrecht scrollt die Ansicht nicht.
- **Farben je Rolle:** Text `editor.foreground`, gedämpft (Versatz, Null-Bytes) `editor.line_number`, Zahl (Bytes ab 0x80) `syntax.number`, Schlüsselwort (Tab, LF, CR) `syntax.keyword`, Zeichenkette `syntax.string`, Sonderzeichen (übrige Steuerzeichen, 0x7F) `syntax.tag`; fett und kursiv, wenn das Theme es für die Syntaxfarbe sagt. Sonderzeichen nehmen nicht `editor.control_char`, weil das in allen drei eigenen Themes dieselbe Farbe wie `syntax.number` ist und Steuer- und hohe Bytes sonst gleich aussähen.
- **Scrollleiste:** am rechten Rand ein Griff, 6 px breit, 3 px vom Rand, mindestens 24 px hoch, in `editor.line_number` mit 60 % Deckkraft, beim Ziehen in `editor.foreground`; nur, wenn nicht alles passt. Ziehen bewegt die Ansicht mit, ein Klick neben den Griff (16 px breite Zone) holt seine Mitte dorthin; der Mauszeiger ist dort eine Hand. Die Editorfläche hat keine Scrollleiste; die Hex-Ansicht braucht sie, weil man in einer großen Datei springen will, ohne eine Zeile zu kennen.
- **Cursor:** steht auf einem Byte, auf einer der beiden Seiten. Auf der Seite, auf der getippt wird, liegt hinter dem Zeichen (der Hex-Ziffer, die als Nächstes dran ist, oder dem ASCII-Zeichen) ein Kasten in `editor.selection` mit 2 px Unterstrich in `editor.cursor`; im Einfügemodus statt dessen ein 2 px breiter Strich in `editor.cursor` vor dem Zeichen. Auf der anderen Seite rahmt 1 px in `editor.cursor` (60 % Deckkraft) dasselbe Byte ein, beide Ziffern bzw. das Zeichen. Der Cursor blinkt nicht. Nach dem letzten Byte gibt es immer eine Stelle, an der man anhängt (bei einer leeren Datei die einzige).
- **Bearbeiten:** Überschreiben ist der Normalfall, Einfg schaltet auf Einfügen und zurück. Auf der Hex-Seite setzen 0–9 und a–f (auch A–F) die erste, dann die zweite Hälfte des Bytes, danach geht es zum nächsten Byte; andere Zeichen tun nichts. Auf der ASCII-Seite setzt ein druckbares ASCII-Zeichen (Leerzeichen bis `~`) das Byte; andere Zeichen (Umlaute, Steuerzeichen) tun nichts, für sie gibt es die Hex-Seite. Am Ende hängt Tippen an, auch im Überschreibmodus. Entf löscht das Byte am Cursor, Rücktaste das davor. Tab wechselt die Seite. Strg+Z und Strg+Y (oder die Knöpfe im Menüband) nehmen Änderungen zurück bzw. wieder her, eine Änderung je Tastendruck.
- **Markieren:** Umschalt mit den Tasten, die den Cursor bewegen, markiert von der Stelle, an der der Cursor stand; Umschalt+Klick markiert vom Cursor bis zum geklickten Byte, Ziehen mit gedrückter Maustaste vom Byte unter dem Druck bis zu dem unter dem Mauszeiger, beide eingeschlossen. Über den oberen oder unteren Rand hinaus scrollt die Ansicht eine Zeile je Mausbewegung. Strg+A markiert alles, Esc hebt die Markierung auf (und schließt wie im Text zugleich die Suchleiste), eine Bewegung ohne Umschalt ebenso. Die markierten Bytes liegen auf beiden Seiten auf einem Band in `editor.selection`, auf der Hex-Seite samt den Zwischenräumen zwischen zwei markierten Bytes, damit es ein Band ist und keine Reihe von Kästchen; der Cursor steht am Ende der Markierung, an dem sie wächst, und ist dort ein 2 px breiter Strich wie im Einfügemodus, weil ein Kasten wie ein weiteres markiertes Byte aussähe; den Rahmen auf der anderen Seite gibt es dann nicht. Tippen, Entf, Rücktaste und Einfügen ersetzen die Markierung; eine getippte Hex-Ziffer ersetzt sie durch ein Byte, dessen erste Hälfte sie ist, und wartet auf die zweite.
- **Zwischenablage:** Strg+C kopiert die Markierung so, wie die Seite des Cursors sie zeigt: auf der Hex-Seite als Ziffern mit Leerzeichen („48 65 6c“), auf der ASCII-Seite als Zeichen mit `.` für alles Nichtdruckbare. Nur die Hex-Seite gibt also alle Bytes wieder. Strg+X schneidet aus, ein Schritt zum Rückgängigmachen. Mehr als 16 MiB auf einmal kopiert Strax nicht (als Hex-Ziffern wären das 48 MB in der Zwischenablage), der Kopf sagt es. Strg+V nimmt auf der Hex-Seite Hex-Ziffern, groß oder klein, getrennt durch Leerzeichen, Zeilenumbrüche oder Kommas, eine Gruppe darf mit `0x` beginnen („48 65 6c“, „48656C“, „0x48, 0x65“); anderes fügt nichts ein, und der Kopf sagt, welches Zeichen keine Hex-Ziffer ist. Auf der ASCII-Seite fügt Strg+V die UTF-8-Bytes des Textes ein, Umlaute also als zwei Bytes. Ohne Markierung überschreibt Einfügen so viele Bytes, wie es bringt, und hängt an, was über das Ende hinausgeht; im Einfügemodus fügt es ein. Die Knöpfe Kopieren und Ausschneiden im Menüband sind nur mit Markierung aktiv.
- **Suchen:** Strg+F öffnet die Suchleiste wie im Text oben rechts, aber unter dem Kopf, damit Position und × frei bleiben. Über dem Hex-Editor hat sie nur das Feld, ↑, ↓, den Schalter „0x“ und ×; Ersetzen und Gehe zu Zeile gibt es hier nicht, ihre Knöpfe im Menüband sind ausgegraut. Mit „0x“ ist der Suchtext Hex-Ziffern wie beim Einfügen, ohne ist er Text, gesucht als UTF-8. Beim Öffnen steht „0x“ nach der Seite des Cursors; eine Markierung bis 64 Bytes wird der Suchtext, als Hex-Ziffern, außer druckbarem Text auf der ASCII-Seite. Enter, ↓ und F3 suchen vorwärts ab dem Byte nach dem Anfang der Markierung bzw. ab dem Cursor, Umschalt+Enter, ↑ und Umschalt+F3 rückwärts; ohne Treffer bis zum Ende geht es am anderen Ende weiter. Der Treffer wird markiert und in die Ansicht geholt. Statt der Trefferzahl steht im Feld, wo die Suche steht: „Searching …“, „at 0x1a2“, „at 0x10, wrapped“, „Not found“, „Not hex“, „Half a byte“. Die Suche liest die Bytes samt Änderungen in einem eigenen Thread, je 1 MiB, über eine eigene Lesequelle; eine neue Suche oder eine Änderung der Bytes bricht sie ab, ihr Ergebnis verfällt. Trefferzahl und Markieren aller Treffer gibt es nicht: Dafür müsste die ganze Datei gelesen werden, bei jeder Änderung neu.
- **Bedienung:** Pfeile bewegen den Cursor um ein Byte bzw. eine Zeile, Pos1/Ende an Anfang und Ende der Zeile, Bild auf/ab um einen Bildschirm, Strg+Pos1/Ende (macOS Cmd+Pfeil) an Anfang und Ende der Datei; die Ansicht folgt dem Cursor. Pfeil links nach der ersten Ziffer eines Bytes geht zu ihr zurück. Ein Klick setzt den Cursor auf das Byte und die Seite unter dem Mauszeiger, zwischen zwei Bytes auf das nähere. Rad drei Zeilen je Raste und die Scrollleiste bewegen nur die Ansicht, Strg+Rad zoomt. Kürzel wie Strg+S, Strg+W, Strg+Tab, Strg+J und Strg+Plus wirken; was nur für Text Sinn hat (Ersetzen, Gehe zu Zeile, Zeilen- und Text-Werkzeuge), tut nichts, und die zugehörigen Knöpfe im Menüband sind ausgegraut. Speichern, Speichern unter, Rückgängig, Wiederholen, Kopieren, Ausschneiden, Einfügen und Suchen bleiben.
- **Speichern:** Strg+S schreibt die Bytes, wie sie sind, atomar in die Datei (über eine Kopie daneben, die umbenannt wird), Speichern unter in eine neue; ein Tab ohne Datei fragt nach dem Namen. Danach liest ein Text-Tab seinen Text neu aus der gespeicherten Datei, und die Ansicht öffnet wieder auf ihr, mit Cursor und Bildausschnitt wie zuvor; Rückgängig fängt neu an. Speichern unter bei einer Binärdatei ohne Änderung kopiert sie.
- **Ausblenden, Schließen, Beenden:** Wird die Ansicht mit ungespeicherten Änderungen ausgeblendet, werden die Bytes der Text des Tabs (ungespeichert, ein Schritt zum Rückgängigmachen), wenn sie im Zeichensatz des Tabs gültig sind. Sonst, und bei einer Datei, die nicht als Text gezeigt wird, fragt Strax „Unsaved bytes“ mit Save / Don't Save / Cancel. Einen Tab mit geänderten Bytes zu schließen fragt wie bei Text. Beenden behält ungespeicherten Text bis zum nächsten Start, Bytes aber nicht: Was Text werden kann, wird es; für den Rest fragt Strax vor dem Beenden.
- **Binärdatei:** Sieht eine Datei binär aus, zeigt der Tab statt des Textes mittig die Meldung „… looks like a binary file (16423 bytes) and was not opened as text.“ in `ui.text` und darunter den Knopf „Show as hex“ (Akzentknopf wie in Dialogen). Kann die Ansicht nicht öffnen, steht der Grund in `ui.warning` zwischen Meldung und Knopf.
- **Fehler:** Findet Strax keine Hex-Extension, scheitert sie oder bricht ihr Rechenbudget ab, schaltet der Tab zum Text zurück und zeigt den Grund als Meldung („No extension offers a hex view. Strax looks for extensions in …“, „The Hex view stopped: …“).
- **Startzeit:** Vor dem ersten Bild geschieht nichts. Thread, Engine und Übersetzen des Moduls kommen mit dem ersten Einschalten.

Auf Xvfb geprüft (5. Dezember 2026, Software-Renderer, Theme Dunkel): Binärdatei mit Knopf, Farben der Rollen, Rad, Pfeil runter, Strg+Ende, Ziehen der Scrollleiste in einer 100-MB-Datei, ungespeicherter Text („as saving would write them“), Strg+S aus der Hex-Ansicht, × zurück zum Text, Knopf im Menüband ein- und ausgeschaltet.

## Git

Gebaut mit M21 (9. Dezember 2026). Strax zeigt, was sich seit dem letzten Commit geändert hat, und vergleicht damit; committen, Zweige wechseln oder pushen kann es nicht, das bleibt bei Git und anderen Programmen (Nicht-Ziel: keine IDE).

- **Was es braucht:** das Programm `git` im `PATH` (unter macOS das von Xcode bzw. den Command Line Tools; der Platzhalter `/usr/bin/git` zählt nur, wenn `xcode-select -p` einen Ordner nennt, sonst bietet macOS die Installation an). Ohne `git` oder außerhalb eines Repositorys ist alles wie vorher, ohne Meldung.
- **Am Rand:** die Striche neben den Zeilennummern (siehe „Editor-Fläche“). Sie folgen dem Tippen: Der Vergleich des Textes mit dem Stand im Commit läuft nach jeder Änderung in einem eigenen Thread, mit Zeitlimit 250 ms (danach grob wie in der Vergleichsansicht). Nur der aktive Tab eines Fensters hält seine Striche aktuell.
- **Im Dateibaum:** Buchstaben und Punkte (siehe „Dateibaum“).
- **Vergleichen:** Ansicht › Vergleichen › „Compare with last commit“ (KeyTip M) öffnet die Vergleichsansicht mit dem Stand im Commit links („name (last commit)“, eine eigene Seite wie die gespeicherte Fassung) und dem Tab rechts. Der Knopf ist aktiv, wenn die Datei im letzten Commit steht.
- **Wann gelesen wird:** Den Stand im Commit liest `git cat-file` neu, wenn der Tab eine andere Datei oder einen anderen Zeichensatz zeigt, nach dem Speichern, wenn das Fenster den Fokus bekommt und, solange der Dateibaum zu sehen ist, wenn sich der Ordner `.git` ändert. `git status` für den Baum ebenso. Alles läuft in eigenen Threads mit `--no-optional-locks`, damit Strax nie eine Sperre in einem Repository hinterlässt, in dem gerade jemand committet; je Tab und Baum ist höchstens ein Lesen unterwegs. Dateien über 16 MiB im Commit bekommen keine Striche.
- **Startzeit:** Vor dem ersten Bild läuft kein `git`.

## Dateien auf einem Server

Gebaut mit M22 (9. Dezember 2026). Eine Datei auf einem anderen Rechner wird über SSH geholt, hier bearbeitet und beim Speichern zurückgeschickt (`docs/KONZEPT-LANG.md`, „Fall 2“). Kein entfernter Dateibaum, keine Suche auf dem Server, kein Terminal dort.

- **Name:** `ssh://[user@]server[:port]/pfad/datei`; `ssh://server/~/notizen.md` liegt im Home-Ordner auf dem Server. `sftp://` ist dasselbe. `server` ist ein Rechnername, eine IP-Adresse (IPv6 in eckigen Klammern) oder ein `Host` aus `~/.ssh/config`. Leerzeichen und andere Zeichen dürfen als `%20` usw. stehen.
- **Öffnen:** auf der Befehlszeile (`strax ssh://server/etc/hosts`, auch an ein laufendes Strax), in Schnell öffnen durch Tippen des Namens, mit Menü › Vom Server öffnen … (öffnet Schnell öffnen mit `ssh://` im Feld, der Cursor dahinter) und über Zuletzt geöffnet.
- **Anmelden:** macht das `sftp` von OpenSSH mit der Konfiguration des Benutzers: `~/.ssh/config`, Schlüssel, Agent, Jump-Hosts. Strax fragt nie nach einem Passwort oder einem Host-Schlüssel; `sftp` läuft ohne Terminal im Batch-Modus. Scheitert es, sagt die Meldung warum und was hilft: „server is not a known server yet. Connect once with "ssh server" in a terminal and confirm its key.“, „server did not accept the sign-in. Strax signs in with your SSH keys or the SSH agent, not with a password.“, „Server server not found.“, „server did not answer.“; sonst die letzte Zeile von `sftp`.
- **Laden:** Der Tab zeigt „Fetching nginx.conf from server …“, bis die Datei da ist (höchstens 15 s, bis der Server antwortet). Sie liegt dann als Kopie im Datenordner von Strax (`remote/<user@server:port>/…`, mit `~` für den Home-Ordner; Zeichen, die ein Dateiname auf einem der Systeme nicht haben darf, als `%`-Folge) und wird wie jede Datei geöffnet: Zeichensatz, Zeilenenden, Syntax, Wiederherstellung. Ein Tab aus der letzten Sitzung holt seine Datei erst nach dem ersten Bild. Ist der Server nicht erreichbar, zeigt der Tab die Kopie vom letzten Mal mit dem Hinweis „Not fetched from server: … This is the copy from the last time.“; gibt es keine, steht der Grund an Stelle des Textes.
- **Speichern:** Strg+S schreibt die Kopie und schickt sie im Hintergrund zurück; die Meldung „Sending to server …“ steht so lange über der Statusleiste. Die Datei auf dem Server wird an Ort und Stelle überschrieben, wie `sftp put` es tut; Besitzer und Rechte bleiben. Scheitert das Senden, sagt die Meldung „Saved here, but not on server: … Save again to send it.“, der Tab zählt als ungespeichert (`●`), und Schließen oder Beenden fragt. Bis eine Kopie angekommen ist, liegt neben ihr eine Marke (`remote-unsent/`); eine markierte Kopie wird beim Öffnen nicht überschrieben, sondern mit „This copy was saved but has not reached server yet. Save again to send it.“ gezeigt. Es läuft höchstens ein Senden je Tab; wer währenddessen wieder speichert, schickt danach noch einmal.
- **Namen in der Oberfläche:** Der Tab heißt wie die Datei. Die Statusleiste zeigt Server und Ordner („server:/etc/nginx / **nginx.conf**“), die Kopfzeile und Zuletzt geöffnet kürzer („server:…/nginx“).
- **Schließen:** Die Kopie eines geschlossenen Tabs wird gelöscht, sobald nichts mehr zu senden ist.
- **Startzeit:** Vor dem ersten Bild entsteht keine Verbindung; das Programm `sftp` wird erst beim ersten Laden gesucht.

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
- Links: Ordner / **Dateiname** des aktiven Tabs; bei einer Datei auf einem Server Server und Pfad des Ordners („server:/etc/nginx / **nginx.conf**“).
- Rechts, Reihenfolge wie im Konzept: Position (`Zeile 15, Spalte 9` bzw. `3 Auswahlen`) · Sprache · Einrückung · Zeichensatz · Zeilenende · Zoom (nur wenn nicht 100 %).
- Jedes Feld ist ein flacher Knopf (32 px hoch, 8 px Radius) und öffnet seine Auswahl. Die Sprache hebt sich als Chip ab (`accent.soft` / `accent.strong`).
- Ein geratener Zeichensatz erscheint als „Windows-1252 (geraten)“; „Gemischt“ bei gemischten Zeilenenden in `syntax.number` (orange), damit es auffällt.
- Ein schreibgeschützter Tab zeigt vor der Position das Feld „Read-only“ in `syntax.number`; ein Klick hebt den Schutz auf. Ein Tab, der seiner Datei folgt, zeigt stattdessen „Following“ als Chip; ein Klick beendet das Folgen.

### Einfügen und Prüfsummen

Auftrag von Tim (11. Dezember 2026, M23), nach dem Vorbild von Notepad++.

- **Datum und Uhrzeit:** Die Auswahl zeigt jedes Format mit der aktuellen Zeit als Beschriftung (`2026-12-11`, `2026-12-11 14:03`, ISO 8601 mit Versatz, `11.12.2026 14:03`, `12/11/2026 2:03 PM`, RFC 2822, `14:03:27`, Unix-Sekunden); ein Klick fügt an jedem Cursor ein. Die Ortszeit kommt vom Betriebssystem (`localtime_r`, unter Windows `GetLocalTime`), der Kalender aus dem Kern.
- **Zahlen:** ein Formular statt einer Liste: Start, Schritt, Wiederholung, Basis (Dez, Hex, Oct, Bin) und Auffüllen (keins, Nullen, Leerzeichen, jeweils auf die Breite der längsten Zahl). „Insert at every cursor“ oder Enter ersetzt jede Auswahl in der Reihenfolge des Texts durch die nächste Zahl, als ein Rückgängig-Schritt. Ein Feld ohne ganze Zahl wird in `syntax.number` umrandet, der Knopf ist dann aus. Die Felder bleiben bis zum Beenden erhalten.
- **Prüfsumme:** von der Auswahl (als UTF-8, so wie Kopieren sie nimmt), sonst vom Text, wie Speichern ihn schreiben würde (Zeichensatz, BOM, Zeilenenden). Gerechnet wird in einem eigenen Thread; das Ergebnis steht unter dem Text und liegt in der Zwischenablage. MD5 und SHA-1 sind zum Vergleichen von Downloads da, nicht zum Schützen.

Auf Xvfb geprüft (11. Dezember 2026): beide Reiter in 1200 px, Datum einfügen, Formular mit ungültigem Feld und Enter, SHA-256 der Datei.

### Änderungen von außen

Auftrag von Tim (11. Dezember 2026, M24). Nach dem ersten Bild beobachtet Strax die Ordner der offenen Dateien (je ohne Unterordner, weil viele Programme eine neue Datei schreiben und sie über die alte umbenennen). Ob sich eine Datei geändert hat, sagen Änderungszeit und Länge gegenüber dem letzten Lesen oder Schreiben durch den Tab; das eigene Speichern zählt nicht.

- **Ohne ungespeicherte Änderungen** übernimmt der Tab den neuen Text still. Ersetzt wird nur der Teil, der sich unterscheidet, als ein Rückgängig-Schritt; Cursor davor und danach bleiben an ihrem Text, der Ausschnitt bleibt stehen.
- **Mit ungespeicherten Änderungen** fragt Strax: „Reload“ oder „Keep Mine“. Behalten zählt die Änderung als gesehen; gefragt wird erst bei der nächsten wieder.
- **Gelöscht oder verschoben:** Hinweis über dem Text, der Text bleibt; Speichern schreibt die Datei wieder.
- **Speichern über eine fremde Änderung**, die der Beobachter nicht gemeldet hat (Netzlaufwerk) oder die behalten wurde, fragt vorher („Save Anyway“).
- **Datei folgen** (Menü, wie `tail -f`): Der Tab liest die Datei neu, wird schreibgeschützt und hängt danach nur an, was dazukommt; ein Zeichen, dessen Bytes auf zwei Lesevorgänge fallen, erscheint erst vollständig. Steht der Cursor am Ende, folgt die Ansicht. Wird die Datei kürzer (geleert, rotiert), liest der Tab sie von vorn. Folgen geht nur ohne ungespeicherte Änderungen; Ausschalten stellt den Schreibschutz von vorher wieder her. Eine Taste, die etwas ändern würde, nennt „Following“ in der Statusleiste.

Auf Xvfb geprüft (11. Dezember 2026): Anhängen von außen ohne Änderungen, Rückfrage mit Änderungen und „Reload“, Folgen mit drei angehängten Zeilen mit `✓`, Tippen während des Folgens.

### Wortvervollständigung

Auftrag von Tim (11. Dezember 2026, M26). Vorschläge kommen nur aus den Wörtern des Texts: keine KI, kein Sprachserver (Nicht-Ziele).

- **Öffnen:** nach drei Buchstaben eines Worts am Wortende (Buchstaben, Ziffern, `_`, auch Umlaute), oder mit Strg+Leertaste ab einem Buchstaben, auf allen Systemen mit Strg (⌘+Leertaste ist auf macOS Spotlight). Abschaltbar mit `word_completion = false` (Einstellungen › Editor › Tippen › Complete words); Strg+Leertaste geht dann weiter.
- **Vorschläge:** Wörter, die mit den getippten Buchstaben beginnen, Groß- und Kleinschreibung egal, jedes einmal, länger als das Getippte; zuerst die aus der Cursorzeile, dann abwechselnd darüber und darunter. Höchstens 12, gelesen werden höchstens 200 000 Zeichen um den Cursor, so bleibt jede Taste auch in großen Dateien billig.
- **Liste:** unter dem Cursor (über ihm am unteren Rand), links bündig mit dem Wortanfang; Editorschrift in 13,5 px, Zeilen 26 px, höchstens 8 sichtbar, gewählte Zeile in `ui.accent_soft`, Karte wie der Zeichen-Tooltip (`ui.chrome`, `ui.border`, Radius 6, Schatten).
- **Tasten:** Pfeil hoch und runter wählen (rundum), Enter oder Tab übernehmen, Esc schließt nur die Liste. Weitere Buchstaben grenzen ein, Rücktaste erweitert; jede andere Änderung an Text oder Cursorn schließt sie.
- **Übernehmen** ersetzt die getippten Buchstaben an jedem Cursor, an dem sie zum Wort passen, als ein Rückgängig-Schritt.

Nicht im Vergleich und nicht in schreibgeschützten Tabs. Auf Xvfb geprüft (11. Dezember 2026): Liste nach „rep“, Pfeil, Enter, Strg+Leertaste, Esc, Schalter in den Einstellungen.

### Lesezeichen

Auftrag von Tim (11. Dezember 2026, M25), wie in Notepad++. Ein Lesezeichen markiert eine Zeile; es ist kein Teil des Texts, ändert also weder den Verlauf noch den Speicherstand und geht auch in schreibgeschützten Tabs.

- **Setzen:** Strg+F2 (macOS ⌘F2) setzt oder entfernt es in jeder Zeile mit Cursor, eine Zeile mit mehreren Cursorn nur einmal. Ein Klick in die 14 px links der Zeilennummern tut es für die angeklickte Zeile; der Cursor bleibt.
- **Springen:** F2 zum nächsten, Umschalt+F2 zum vorigen, über das Textende hinweg; ein einzelner Cursor am Zeilenanfang.
- **Marke:** ein Punkt von 8 px in `ui.accent` links neben der Zeilennummer, senkrecht in der Zeilenmitte. Kein eigener Theme-Schlüssel.
- **Mitwandern:** Lesezeichen bleiben bei ihrer Zeile. Eingefügte Zeilen darüber schieben sie nach unten; Text, der am Anfang ihrer Zeile eingefügt wird (Enter dort), nimmt sie mit. Gelöschte Zeilen geben ihr Lesezeichen an die Zeile ab, in der das Löschen beginnt (wie Scintilla). Rückgängig schiebt sie zurück, holt gelöschte aber nicht wieder.
- **Start › Suchen › Lesezeichen** öffnet eine Auswahl (420 px hoch, ohne Rollen): Setzen oder entfernen, Nächstes, Voriges; „Markieren“: Zeilen mit „Suchtext“ (die Zeilen, in denen ein Treffer der Suchleiste beginnt; ohne Suchtext öffnet es die Suchleiste mit einem Hinweis), Umkehren, Alle entfernen; „Markierte Zeilen“: Kopieren, Ausschneiden, Löschen, Die anderen Zeilen löschen. Kopiert wird zeilenweise, mit Zeilenende, auch nach der letzten Zeile; Einfügen setzt die Zeilen über die Cursorzeile wie bei Strg+C ohne Auswahl. Löschen ist ein Rückgängig-Schritt. Die leere Zeile nach einem abschließenden Zeilenumbruch zählt beim Umkehren und beim Löschen der anderen nicht mit, so bleibt der Umbruch erhalten.
- **Sitzung:** `bookmarks = [3, 17]` je Tab (Zeilen ab 0).

Auf Xvfb geprüft (11. Dezember 2026): Punkte am Rand, F2, „Lines with “ERROR”“ markiert zwei Zeilen mit Hinweis, „Delete the other lines“, Klick am Rand an und aus.

### Zeilenumbruch

Auftrag von Tim (11. Dezember 2026, M27), nachdem er am 3. Dezember 2026 nicht freigegeben war. Ansicht › Anzeigen › „Wrap lines“ (KeyTip R) schaltet ihn für alle Tabs um; gespeichert als `word_wrap` in den Einstellungen (Einstellungen › Editor › Show › Wrap lines).

- **Wo:** an der Breite des Textbereichs, in ganzen Zellen, mindestens 8. Eine Reihe bricht nach dem letzten Leerzeichen oder Tab, das noch passt; Leerzeichen am Reihenende dürfen über den Rand ragen. Ein Wort, das länger als eine Reihe ist, bricht im Wort. Breite ostasiatische Zeichen und Emoji zählen zwei Zellen. Folgereihen beginnen am linken Rand, ohne Einrückung.
- **Zeilennummer** nur in der ersten Reihe; die Hervorhebung der Cursorzeile deckt alle Reihen. Waagerecht scrollt die Ansicht nicht.
- **Nur sichtbare Zeilen** werden umbrochen und nur die Reihen auf dem Schirm geformt. Die Scrollposition ist die oberste Zeile plus der Anteil ihrer Reihen über dem Rand: So bleibt sie, wenn das Fenster breiter oder schmaler wird oder die Schrift wächst, und eine Datei von 100 MB braucht kein Umbrechen bis zur Stelle.
- **Tasten:** Pfeil hoch und runter, Bild hoch und runter gehen durch die Reihen; die Spalte in der Reihe bleibt über kürzere Reihen hinweg. Am Ende einer Reihe, die in der nächsten weitergeht, steht der Cursor vor deren erstem Zeichen. Pos1 und Ende bleiben bei der ganzen Zeile.
- **Nicht** im Vergleich (die Seiten stehen Zeile an Zeile) und nicht in der Hex-Ansicht.

Grenze: Eine Änderung in einer einzelnen sehr langen Zeile bricht sie ganz neu um, 11 MB in 54 ms (Release). Auf Xvfb geprüft (11. Dezember 2026): siehe Fortschrittsnotiz M27 in `GOAL.md`.

### Codefaltung

Auftrag von Tim (11. Dezember 2026, M28), wie in Notepad++ und VS Code. Falten blendet Zeilen nur aus; sie bleiben Teil des Texts, Speichern, Suchen und Rückgängig sehen sie wie zuvor. Folds ändern weder den Verlauf noch den Speicherstand und gehen auch in schreibgeschützten Tabs.

- **Block:** die Zeilen unter einer Zeile, die tiefer eingerückt sind als sie (Tabs zählen bis zum nächsten Tab-Stopp), Leerzeilen dazwischen eingeschlossen, Leerzeilen am Ende nicht. Die schließende Klammer bleibt also sichtbar. In Markdown: die Zeilen unter einer Überschrift bis zur nächsten Überschrift ihrer Ebene oder höher; `#`-Zeilen in Codezäunen (``` oder ~~~) sind keine Überschriften. Sprachkenntnis braucht es dafür nicht, es geht in jeder Sprache ohne Syntaxbaum.
- **Marken** zwischen Zeilennummer und Text, rechts neben den Git-Strichen: ▸ in `ui.accent` neben jedem gefalteten Block, immer sichtbar; ▾ in der Farbe der Zeilennummern neben jedem Block, der sich falten lässt, nur solange die Maus über den Zeilennummern steht (wie VS Code), damit der Rand beim Lesen ruhig bleibt. Hinter der ersten Zeile eines gefalteten Blocks steht ⋯ in einem dünnen Rahmen in der Farbe der Leerzeichen-Zeichen. Kein eigener Theme-Schlüssel.
- **Klick** auf die Marke faltet oder entfaltet den Block; der Cursor bleibt, wo er ist, es sei denn, er verschwindet (dann ans Ende der ersten Zeile des Blocks). Ein Klick in denselben Streifen neben einer Zeile ohne Block setzt den Cursor wie gewohnt.
- **Tasten** wie in VS Code: Strg+K Strg+L faltet den innersten Block um jeden Cursor oder entfaltet ihn, wenn der Cursor auf der ersten Zeile eines gefalteten Blocks steht; Strg+K Strg+0 faltet alles, Strg+K Strg+J entfaltet alles. Unter macOS mit ⌘.
- **Aufklappen von selbst:** Landet ein Cursor in einem gefalteten Block (Suche, Gehe zu Zeile, Lesezeichen, Rückgängig), klappen dieser Block und alle Blöcke um ihn herum auf. Pfeil hoch und runter, Bild hoch und runter springen über gefaltete Zeilen.
- **Mitwandern:** Folds wandern mit dem Text wie Lesezeichen. Ein Fold, dessen erste Zeile keinen Block mehr beginnt (die Einrückung darunter ist weg, die Überschrift gelöscht), verschwindet.
- **Mit Zeilenumbruch:** beides zusammen; gefaltete Zeilen haben keine Reihen.
- **Nicht** im Vergleich und nicht in der Hex-Ansicht. Die Sitzung merkt sich Folds nicht; nach einem Neustart ist alles offen.

Gemessen (Release, Zeitmessung im Test, 11. Dezember 2026): „Alles falten“ prüft in der Logdatei von 100 MB (1 023 828 Zeilen) jede Zeile in 95 ms; in Markdown liest die Suche nach Blockanfängen von oben (wegen der Codezäune), am Ende einer solchen Datei ebenfalls 95 ms. Die verborgenen Zeilen rechnet der Kern einmal je Textstand und Folds aus, die Marken einmal je Textstand und Ausschnitt, nicht je Bild.

Auf Xvfb geprüft (11. Dezember 2026): siehe Fortschrittsnotiz M28 in `GOAL.md`.

### Funktionsliste

Auftrag von Tim (11. Dezember 2026, M30), wie die „Function List“ von Notepad++, aber als Karte statt als Seitenleiste: Sie nimmt keinen Platz weg, solange man sie nicht braucht.

- **Öffnen:** Strg+R (macOS ⌘R) oder Sprache › Overview › Function list (KeyTip D). Es ist die Karte von Schnell öffnen mit dem Platzhalter „Go to a definition of this file“; Strg+P wechselt darin zu den Dateien.
- **Inhalt:** die Definitionen der Datei in ihrer Reihenfolge: Funktionen, Methoden, Klassen und Structs, Traits und Interfaces, Typen, Module, Makros, Konstanten, in Rust auch `impl`-Blöcke, in Markdown die Überschriften. Innere Definitionen sind je Ebene 16 px eingerückt (höchstens 6 Ebenen). Rechts in `ui.text.muted` Art, umgebende Definition und Zeile: „method in Window · 42“; so bleibt die Zuordnung auch sichtbar, wenn eine Suche die Reihenfolge ändert.
- **Ohne Eingabe** ist die Definition an oder über dem Cursor gewählt und zu sehen. **Tippen** sucht unscharf in den Namen wie Schnell öffnen (gefundene Buchstaben in `accent.strong`, unterstrichen). Pfeile, Bild hoch/runter wählen; Enter oder ein Klick setzt den Cursor auf den Namen. Liegt die Stelle außerhalb des Bildes, steht sie danach drei Zeilen unter dem oberen Rand, damit der Rumpf und ein Kommentar davor zu sehen sind. Esc oder ein Klick daneben schließt.
- **Herkunft:** die Abfragen `tags.scm` der Grammatiken (tree-sitters Format für Definitionen), Verweise werden nicht ausgewertet. Für Markdown, Shell und die `impl`-Blöcke von Rust liefert Strax eigene kleine Abfragen mit (`grammars/queries/`). In HTML zählen die Funktionen in `<script>`, in Markdown nicht die in Codeblöcken. Gesucht wird auf einem eigenen Thread im Baum des aktuellen Textes (bis 90 ms bei 1 MiB, `docs/measurements/results-linux-syntax.md`); bis der Baum da ist, steht „Finding …“ im Feld.
- **Leer:** Sprachen ohne `tags.scm` (Batch, CMake, CSS, Diff, Haskell, INI, JSON, Makefile, Pascal, PowerShell, SQL, TOML, XML, YAML, Zig) zeigen „No functions, classes or headings found in this file.“; Dateien ohne Syntaxbaum (reiner Text, über 1 MiB) sagen das.

### Dokumentkarte

Auftrag von Tim (11. Dezember 2026, M30), wie die „Document Map“ von Notepad++ und die Minimap anderer Editoren. Standardmäßig aus: Sie kostet Breite und ein wenig Zeichenzeit, und viele brauchen sie nicht.

- **Ein- und ausschalten:** Sprache › Overview › Document map (KeyTip M, Umschalter), Einstellungen › Editor › Show › Document map oder `document_map = true` in `settings.toml`. Gilt für alle Fenster und Tabs.
- **Ort:** ein Streifen von 100 px am rechten Rand des Textbereichs, auf dem Hintergrund des Editors, ohne Linie davor. Bei geteilter Ansicht steht er rechts außen und zeigt die Seite mit der Tastatur; so behalten beide Seiten ihre Breite, wenn die Tastatur wechselt. Vergleich, Hex-Ansicht und nicht ladbare Dateien haben keine Karte.
- **Inhalt:** jede Zeile 3 px hoch (Balken 2 px, 1 px Abstand), jedes Zeichen 1 px breit, 8 px Rand links und rechts; Tabs bis zum nächsten Tabstopp. Wörter werden Balken in der Syntaxfarbe (sonst Textfarbe), mit 55 % Deckkraft: ein Bild der Form, nichts zum Lesen. Zeilen sind die Zeilen der Datei, auch bei Zeilenumbruch und eingeklappten Blöcken. Gelesen wird nur der Anfang jeder Zeile, so weit er in die Karte passt.
- **Ausschnitt:** Die Zeilen, die der Editor zeigt, liegen unter einer Fläche in Textfarbe mit 7 % Deckkraft (13 %, solange die Maus über der Karte ist oder zieht).
- **Längere Dateien:** Passt die Datei nicht in die Höhe, scrollt die Karte im Verhältnis mit: oben die ersten Zeilen, wenn der Editor den Anfang zeigt, unten die letzten am Ende (`strax_app::document_map`, 6 Tests).
- **Maus:** Ein Klick neben den Ausschnitt setzt dessen Mitte dorthin; Ziehen am Ausschnitt (oder nach dem Klick weiter) bewegt ihn mit der Maus; das Mausrad scrollt den Text wie im Editor. Der Cursor bleibt, wo er ist.
- **Farben:** Die Karte meldet ihre Zeilen; der Syntax-Thread färbt den Bereich von Editor und Karte zusammen. Dateien ohne Syntaxbaum (über 1 MiB, reiner Text) zeigen graue Balken.
- **Kosten:** Ausgeschaltet nichts; eingeschaltet etwa 0,75 ms je Bild beim Scrollen im Software-Renderer (`docs/measurements/results-linux-document-map.md`).

### Drucken

Auftrag von Tim (11. Dezember 2026, M31), wie „Print“ in Notepad++, aber ohne eigenen Druckdialog: Strax macht ein PDF, das Programm des Systems druckt es. So braucht Strax keinen Druckercode je Plattform, und Drucker, Kopien, Duplex und Seitenauswahl stehen dort, wo man sie kennt.

- **Menü › Print …** (KeyTip H) macht das PDF des aktiven Tabs im temporären Ordner des Systems (`strax-print/<Name>.pdf`, beim nächsten Druck derselben Datei überschrieben) und öffnet es im PDF-Programm des Systems (Linux `xdg-open`, macOS `open`, Windows das verknüpfte Programm). Über dem Text steht „Making the PDF …“, danach „The PDF opens in your PDF viewer; print it from there.“ Kein Tastenkürzel: Strg+P ist Schnell öffnen.
- **Menü › Export as PDF …** (KeyTip B) fragt mit dem Speichern-Dialog des Systems, wohin; vorgeschlagen ist `<Datei>.pdf` neben der Datei. Danach „Saved as …“.
- **Seite:** A4 hoch, 15 mm Rand. Kopf in 8 pt in der Farbe der Zeilennummern: links der volle Pfad (zu lang: vorn mit „…“ gekürzt), rechts „Seite / Seiten“, darunter eine Linie von 0,5 pt. Text in 9 pt bei 11,5 pt Zeilenabstand: 64 Zeilen und bei bis zu fünfstelligen Zeilennummern 87 Spalten je Seite.
- **Zeilen:** Nummern rechtsbündig mit mindestens drei Stellen, zwei Spalten Abstand zum Text. Lange Zeilen brechen wie im Editor nach dem letzten Leerzeichen um, sonst im Wort; die Folgezeilen haben keine Nummer. Tabs reichen bis zum nächsten Tabstopp, Steuerzeichen werden Leerzeichen.
- **Farben:** immer die des eingebauten hellen Themes, mit Fett und Kursiv, weil Papier weiß ist. Ohne Syntaxbaum (reiner Text, über 1 MiB, oder der Baum gehört noch nicht zum aktuellen Text) ist alles in Textfarbe.
- **Schrift:** die mitgelieferte JetBrains Mono, eingebettet als ganze TrueType-Datei, nur die Schnitte, die vorkommen (die OFL erlaubt das Einbetten in Dokumente). Text lässt sich im PDF suchen und kopieren (`ToUnicode`). Zeichen, die JetBrains Mono nicht hat (Chinesisch, Japanisch, Emoji), erscheinen als leeres Kästchen; eine in den Einstellungen gewählte Systemschrift wird nicht gedruckt.
- **Technik:** `strax_app::print` schreibt das PDF selbst (rund 500 Zeilen, keine PDF-Bibliothek; Glyphen über ttf-parser), auf einem eigenen Thread aus einer Kopie von Text und Syntaxbaum. Das PDF ist unkomprimiert, wegen der eingebetteten Schrift mindestens 270 KB groß; 19 326 Zeilen Rust ergeben 308 Seiten und 8,7 MB in 95 ms (`docs/measurements/results-linux-print.md`).
- **Nicht:** Papierformat Letter oder quer, Schriftgröße, nur die Auswahl drucken, eigener Kopf und Fuß, Datum im Kopf, Drucken aus Vergleich und Hex-Ansicht.

### Benannte Sitzungen

Auftrag von Tim (11. Dezember 2026, M31), wie „Save Session“ und „Load Session“ in Notepad++. Strax merkt sich ohnehin die offenen Fenster für den nächsten Start; eine benannte Sitzung hält einen Stand fest, zu dem man später zurückkehrt, etwa je Projekt.

- **Menü › Save session …** (KeyTip M, nach „Save all“) öffnet die Karte von Schnell öffnen mit „Name of the session to save“ und den gespeicherten Sitzungen darunter. Enter speichert unter dem getippten Namen; ein Klick auf eine Sitzung ersetzt sie. Unter dem Feld steht, was Enter tut („Enter saves the open windows and their files as …“ bzw. „Enter replaces the session …“) oder warum der Name nicht geht. Danach über dem Text: „Saved the session “Name”: 2 windows · 5 files.“
- **Menü › Open session …** (KeyTip J, nach „Open recent“) zeigt die Sitzungen, die zuletzt gespeicherte zuerst, mit Fenstern und Dateien daneben; Tippen filtert wie bei Schnell öffnen. Ist das aktuelle Fenster leer (kein Ordner, nur leere neue Tabs), kommt das erste Fenster der Sitzung dort hinein, die anderen als neue Fenster. Dateien, die schon offen sind, bleiben, wo sie sind, und öffnen nicht ein zweites Mal; ist alles offen, heißt es „Everything of the session … is open already.“
- **Was eine Sitzung hält:** je Fenster Ordner, ob der Dateibaum offen ist, und die Tabs mit Datei, je Tab Cursor, Scrollposition, Sprache, Zeichensatz, Schreibschutz und Lesezeichen; der aktive Tab. Neue Tabs ohne Datei und ungespeicherte Änderungen nicht: Die Wiederherstellungskopien gehören zur eigenen Sitzung von Strax und werden aufgeräumt. Fenster ohne Datei und Ordner fallen weg.
- **Ablage:** eine Datei je Sitzung, `sessions/<Name>.toml` im Datenordner, im Format von `session.toml`. Namen höchstens 100 Zeichen, ohne `/ \ : * ? " < > |`, ohne Punkt am Anfang und nicht die Gerätenamen von Windows (CON, NUL, COM1 …), damit dieselbe Sitzung auf jedem System als Datei geht. Löschen und Umbenennen: die Datei im Ordner.
- **Nicht:** Fenstergröße und -lage, zweite Ansicht, Faltungen (merkt sich auch die eigene Sitzung nicht), Sitzungen an beliebiger Stelle speichern, Löschen in der Karte.

### Eigene Tastenkürzel

Auftrag von Tim (11. Dezember 2026, M31), wie der „Shortcut Mapper“ von Notepad++, aber als Abschnitt `[keys]` in `settings.toml` statt als Dialog: Die Einstellungen sind ohnehin eine Datei, die Strax beim Speichern übernimmt, und ein Dialog für rund 100 Befehle wäre mehr Oberfläche als Nutzen.

```toml
[keys]
"Ctrl+Alt+P" = "print"
"F5" = "insert_date_time"
"Ctrl+R" = "none"
```

- **Tasten:** Ctrl, Shift, Alt (Option), Cmd (Windows- bzw. Super-Taste unter Windows und Linux) in beliebiger Reihenfolge und Schreibweise, mit `+` verbunden, dann ein Buchstabe, eine Ziffer oder ein Zeichen (die Taste ohne Shift, also `Ctrl+Shift+8`, nicht `Ctrl+*`), F1 bis F12, Enter, Tab, Space, Backspace, Delete, Insert, Escape, Home, End, PageUp, PageDown, Left, Right, Up, Down. Buchstaben, Ziffern, Zeichen und Space brauchen Ctrl, Alt oder Cmd, sonst tippen sie. Buchstaben gelten auf jeder Tastaturbelegung als der lateinische Buchstabe der Taste, wie die eingebauten Kürzel.
- **Befehle:** jede Schaltfläche des Menübands und jeder Eintrag des Menüs unter einem festen englischen Namen, der sich mit den Beschriftungen (und der Übersetzung, M33) nicht ändert, dazu Befehle, die nur Tasten haben (`close_tab`, `next_tab`, `toggle_bookmark`, `toggle_fold`, `find_next` …), 96 insgesamt; die Vorlage von `settings.toml` listet sie. `none` schaltet ein eingebautes Kürzel ab. Öffnet ein Befehl eine Auswahl (Datum und Uhrzeit, Zeichensatz, Sprache …), erscheint sie am Menüknopf, weil das Menüband einen anderen Reiter zeigen oder eingeklappt sein kann.
- **Vorrang:** Eigene Kürzel kommen vor den eingebauten, im Text, in der Hex- und Vergleichsansicht, in Suchfeld, Dateibaum und Schnell öffnen. Ein eigenes Kürzel auf Strg+K schaltet die Zweitastenkürzel Strg+K … ab. Im Terminal gelten sie nicht: Dort bekommt die Shell die Tasten.
- **Anzeige:** Menü und Tooltips zeigen das eigene Kürzel eines Befehls; ein eingebautes Kürzel, dessen Tasten ein anderer Befehl bekommen hat oder das abgeschaltet ist, verschwindet dort.
- **Fehler:** Unlesbare Tasten, unbekannte Befehle (mit dem nächstliegenden Namen: „unknown command 'pritn', perhaps 'print'“) und doppelte Tasten (die spätere Zeile gilt) erscheinen wie andere Fehler der Einstellungen mit Zeile über dem Text. Änderungen gelten beim Speichern der Datei.
- **Nicht:** Zweitastenkürzel (Strg+K Strg+X) als eigene Kürzel, Befehle mit Argument (eine bestimmte Sprache, ein bestimmtes Datumsformat), Kürzel je Sprache, ein Dialog zum Belegen.

### Eigene Sprachen

Auftrag von Tim (11. Dezember 2026, M32), wie die „User Defined Languages“ von Notepad++, aber als Datei statt als Dialog: je Sprache eine TOML-Datei im Ordner `languages` des Konfigordners. Der Dateiname ohne `.toml` ist die Kennung (in der Sitzung gespeichert), `name` steht in Statusleiste und Auswahl.

```toml
name = "Nim"
extensions = ["nim", "nims"]
file_names = []
line_comments = ["#"]
block_comments = [["#[", "]#"]]
strings = ['"', ['"""', '"""']]
escape = "\\"
case_sensitive = true
keywords = ["proc", "let", "if"]
types = ["int", "string"]
constants = ["true", "false"]
numbers = true
```

- **Anlegen:** Sprachauswahl (Statusleiste oder Sprache-Knopf) › ganz unten „Define a language …“ legt `example.toml` aus einer kommentierten Vorlage an, falls sie fehlt, und öffnet sie. Gespeicherte Änderungen gelten sofort (der Ordner wird beobachtet).
- **Erkennung:** Dateinamen, dann Endungen eigener Sprachen kommen vor den eingebauten, so kann eine eigene Sprache auch eine Endung übernehmen. Eine Kennung, die eine eingebaute Sprache trägt (`rust.toml`), wird abgelehnt. Offene Dateien, deren Sprache nicht von Hand gewählt ist, werden nach jeder Änderung neu erkannt.
- **Farben:** Zeile für Zeile ohne Grammatik, auf dem Syntax-Thread: Kommentare, Zeichenketten (mit Escape-Folgen), Schlüsselwörter, Typen, Konstanten, Zahlen (`42`, `3.14`, `1e-9`, `0xFF`, `10u8`). An jeder Stelle gewinnt der längste Anfang (`"""` vor `"`, `#[` vor `#`). Ein einzelnes Anführungszeichen endet spätestens am Zeilenende, Blockkommentare und Paare wie `["\"\"\"", "\"\"\""]` reichen über Zeilen; der Zustand am Anfang jeder gelesenen Zeile wird gemerkt, nach einer Änderung ab ihrer Zeile neu gelesen. Schlüsselwörter mit Satzzeichen (`#include`, `{.pragma`) gelten, wo ein Wort beginnen kann. Drucken und PDF färben mit derselben Regel.
- **Tippen:** Kommentieren nimmt das erste Zeilen- und Blockkommentar-Zeichen der Datei; `"`, `'` und `` ` `` schließen sich, wenn die Datei sie als Zeichenkette kennt.
- **Start:** Die Dateien werden erst nach dem ersten Bild gelesen, vor dem Start des Syntax-Threads; die erste Datei erscheint also wie bisher und bekommt ihre Sprache mit den Farben.
- **Fehler:** wie bei Themes ein Dialog mit Datei, Zeile und Grund (unbekannte Schlüssel, falsche Werte, TOML-Fehler); ein falscher Wert verdirbt den Rest nicht.
- **Nicht:** Funktionsliste, Faltung nach Syntax und Kontext für Tippregeln (dafür braucht es einen Syntaxbaum), Abschnitte `[language.<eigene Kennung>]` in `settings.toml` (die Einstellungen werden vor den Sprachdateien gelesen und melden die Kennung als unbekannt), Operatoren, verschachtelte Kommentare, ein Dialog zum Bearbeiten.

### Zweite Ansicht

Auftrag von Tim (11. Dezember 2026, M29), wie „Clone to Other View“ und „Move to Other View“ in Notepad++. Der Textbereich teilt sich in zwei gleich breite Seiten mit einer Linie von 1 px in `ui.border` dazwischen.

- **Öffnen:** Strg+2 (macOS ⌘2) zeigt den aktiven Tab ein zweites Mal rechts und gibt der rechten Seite die Tastatur; Ansicht › Fenster › „Geteilte Ansicht“ (KeyTip I, gedrückt, solange sie offen ist) öffnet und schließt sie; im Menü eines Tabs zeigt „Show beside“ diesen Tab auf der anderen Seite. Schließen nur über diesen Knopf; schließt einer der beiden Tabs, ist es wieder eine Seite.
- **Tastatur:** Die Seite mit der Tastatur zeigt immer den aktiven Tab. Darum wirken Tableiste, Menüband, Statusleiste, Suchleiste, Speichern und alle Befehle wie bisher auf sie; ein anderer Tab aus der Tableiste erscheint auf dieser Seite. Ein Klick in die andere Seite oder Strg+1 (links) und Strg+2 (rechts) holt die Tastatur dorthin; der Klick setzt zugleich den Cursor. Wählt man in der Tableiste den Tab der anderen Seite, geht die Tastatur dorthin.
- **Dieselbe Datei an zwei Stellen:** Jede Seite hat eigene Scrollposition und eigene Cursor. Die der Seite ohne Tastatur warten im Dokument („geparkt“) und wandern mit dem Text wie Lesezeichen; sie sind als Auswahl und Zeile zu sehen, ohne Caret. Tippen auf einer Seite scrollt die andere nicht mit. Wechselt die Seite mit der Tastatur zu einem anderen Tab, behält die andere die Datei an ihrer Stelle mit ihren Cursorn.
- **Farben:** Der Syntax-Thread färbt beide Ausschnitte; liegen sie nah beieinander, als ein Bereich.
- **Nicht:** Vergleich und Hex-Editor zeigen sich über die ganze Breite (die zweite Seite bleibt verborgen, bis wieder Text aktiv ist). Die Sitzung merkt sich die zweite Ansicht nicht. Die Tableiste zeigt nicht an, welcher Tab auf der anderen Seite steht.

Auf Xvfb geprüft (11. Dezember 2026): siehe Fortschrittsnotiz M29 in `GOAL.md`.

### Schreibschutz

Auftrag von Tim (11. Dezember 2026, M23). Ein schreibgeschützter Tab lässt Cursor, Auswahl, Suchen und Kopieren zu, aber keine Änderung am Text, auch kein Rückgängig. Eine Taste, die etwas ändern würde, zeigt den Hinweis „This tab is read-only …“ über dem Text. Ein- und ausgeschaltet wird er im Menü oder mit einem Klick auf das Feld der Statusleiste; die Sitzung merkt ihn sich. Dateien, die der Benutzer nicht schreiben darf (unter Unix ohne Schreibrecht, unter Windows mit dem Attribut „Schreibgeschützt“), öffnen schreibgeschützt. Ändert sich die Datei auf der Platte, folgt der Text trotzdem.

### Sprache der Oberfläche

Auftrag von Tim (11. Dezember 2026, M33). Die Oberfläche spricht Englisch oder Deutsch. Ohne Einstellung folgt sie dem System: unter Linux die erste Sprache aus `LANGUAGE`, sonst `LC_ALL`, `LC_MESSAGES`, `LANG` (wie gettext), unter Windows die Sprache der Windows-Oberfläche (`GetUserDefaultUILanguage`), unter macOS die erste bevorzugte Sprache (`NSLocale.preferredLanguages`). Andere Sprachen zeigen Englisch. `interface_language = "system" | "en" | "de"` in `settings.toml` oder Einstellungen › Start und System › Sprache legt sie fest; ein Wechsel wirkt sofort, ohne Neustart.

- **Technik:** Der englische Text steht im Code und ist der Schlüssel seiner Übersetzung, wie bei gettext. `tr("…")` gibt einen festen Text in der Sprache der Oberfläche, `trf("… {} …", &[…])` einen mit Werten; eine Übersetzung darf die Werte mit `{0}`, `{1}` umstellen. Die Kataloge sind sortierte Listen im Programm (`crates/strax-app/src/locale/german.rs`), gesucht wird durch Halbieren; es wird keine Datei gelesen. Menüband und Menü übersetzen ihre Daten beim Zeichnen, so bleibt `ribbon.rs` englisch.
- **Tastenkürzel** heißen auf Deutsch wie auf deutschen Tastaturen und unter Windows: Strg, Umschalt, Entf, Einfg, Pos1, Ende, Bild↑/Bild↓, Pfeile als ↑ ↓ ← →. Sie haben einen eigenen kleinen Katalog, weil „Left“ zugleich ein Platz der Tabs („Links“) ist.
- **Anrede:** Du, wie auf der Website. Begriffe des Menübands wie in der Tabelle unter „Menüband“.
- **Prüfung:** Die Tests lesen jeden `tr`/`trf`-Text aus den Quellen sowie alle Namen und Erklärungen von Menüband und Menü und verlangen eine deutsche Übersetzung mit denselben Platzhaltern; ein Eintrag, den der Code nicht mehr nutzt, fällt ebenso auf (`crates/strax-app/tests/locale.rs`).
- **Bleibt Englisch:** die Namen der Einstellungen, Befehle und Tasten in `settings.toml`, Theme- und Sprachdateien, die Meldungen zu Fehlern in diesen Dateien (sie nennen Schlüssel der Datei), Kommandozeile und `--help`, Protokoll (`--verbose`), Unicode-Namen von Zeichen im Tooltip und die Namen der Sprachen und Zeichensätze.

## Einstellungen

Menü › Einstellungen … und Strg+, öffnen einen Dialog über dem abgedunkelten Fenster. `settings.toml` bleibt die Quelle: Jede Änderung im Dialog steht sofort in der Datei (Kommentare und Reihenfolge bleiben, wie bei jedem Schreiben über `set_setting`) und wirkt sofort; einen Knopf „Übernehmen“ gibt es nicht. Wer lieber in der Datei arbeitet, kommt über „Edit settings.toml“ unten im Dialog hin.

- Karte auf `ui.ribbon`, 14 px Radius, höchstens 820 × 600 px, Schatten wie bei Popups; Abdunkeln 25 % (50 % ohne Schatten, damit der Dialog auch im Remote-Modus absetzt).
- Links die Abschnitte (180 px, gewählter Abschnitt wie ein eingeschalteter Knopf), rechts ihr Inhalt, scrollbar. Jede Zeile: Name, darunter ein Satz in `ui.text_muted`, rechts das Bedienelement. Überschriften gliedern einen Abschnitt.
- **Appearance:** Theme als Karten mit Vorschau (die eigenen und „Like the system“ aus Hell und Dunkel), Tab-Position, Schrift, Schriftgröße, Zoom-Schritt. Die Schriftliste zeigt die Monospace-Schriften des Systems nur bei `system_fonts = true`; sonst gibt es nur die mitgelieferte.
- Unter den Einstellungen von Appearance folgen „More themes“ mit den mitgelieferten Themes (siehe „Mitgelieferte Themes“) und „Your themes“ mit den Dateien aus dem Theme-Ordner; die Überschrift „Your themes“ erscheint nur, wenn es solche Dateien gibt. Lange Namen brechen unter der Vorschau um.
- **Editor:** Leerzeichen zeigen, Zeilenenden zeigen, Zeilen umbrechen, Dokumentkarte, Klammern und Tags schließen, Wörter vervollständigen, Einrückung, Tab-Breite, Einrückung erkennen, Zeilenende neuer Dateien.
- **Start and system:** Sitzung wiederherstellen, eine laufende Instanz, nach Updates suchen, Sprache der Oberfläche (System, English, Deutsch; jede Sprache mit ihrem eigenen Namen), Zeichnen (wirkt beim nächsten Start), Remote-Modus.
- Bedienelemente: Segmente für bis zu vier Werte, Schalter für ja/nein, Minus und Plus für Zahlen, eine Aufklappliste nur für die Schrift.
- Schließen mit Esc, „Done“ oder einem Klick neben den Dialog. Solange er offen ist, gehen keine Tasten an den Text.
- **Tastatur** (seit 4. Dezember 2026): Jede Einstellung ist ohne Maus erreichbar und änderbar. Tab und Umschalt+Tab wandern in Lesereihenfolge durch die Abschnittsliste, die Bedienelemente des Abschnitts, „Edit settings.toml“ und „Done“ und fangen am Ende wieder vorn an. Strg+Bild ab/auf und Strg+Tab/Strg+Umschalt+Tab wechseln von überall den Abschnitt, in der Abschnittsliste auch die Pfeiltasten (rundum); danach steht der Fokus auf der Liste und der Inhalt oben.
  - **Segmente:** Pfeiltasten wählen den Nachbarwert, rundum; Pos1/Ende den ersten oder letzten.
  - **Schalter und Knöpfe:** Leertaste oder Enter.
  - **Zahlen:** Pfeil rechts/oben und `+` vergrößern, Pfeil links/unten und `-` verkleinern.
  - **Schrift:** Pfeiltasten wählen in der geschlossenen Liste die vorige oder nächste Schrift, Pos1/Ende die erste oder letzte, ein Buchstabe die nächste mit diesem Anfang. Aufklappen lässt sich die Liste nur mit der Maus, weil `pick_list` in iced 0.14 keine Tastatur kennt.
  - **Theme-Karten:** Tab landet auf dem gewählten Theme (sonst der ersten Karte), die Pfeiltasten wandern von Karte zu Karte und halten an den Rändern, Pos1/Ende springen zur ersten oder letzten Karte, Leertaste oder Enter wählt.
- **Fokusring:** 2 px in `accent` mit 2 px Abstand außen um das Bedienelement bzw. die Karte, damit er sich vom Rand der gewählten Karte und von der Füllung von „Done“ unterscheidet; in der Abschnittsliste liegt er wie im Menüband auf dem gewählten Eintrag. Beim Öffnen steht der Fokus auf der Abschnittsliste. Der Ring erscheint erst nach einer Taste und verschwindet bei einem Klick (wie `:focus-visible` im Browser), damit er Mausnutzer nicht irritiert. Ein fokussiertes Element außerhalb des sichtbaren Bereichs scrollt mit 12 px Rand herein. Regeln: `crates/strax-app/src/dialog_focus.rs`.
- Nicht im Dialog: Tastenkürzel und Listen wie Sprachen je Dateiendung; die bleiben der Datei vorbehalten, ein Dialog dafür wäre ein eigener Editor.
- Der Dialog lädt die Theme-Vorschauen und die Schriftliste erst beim Öffnen, nicht beim Start.

### Themes bearbeiten

Von Tim am 4. Dezember 2026 freigegeben. Sein Wunsch: Themes lassen sich in Strax selbst bearbeiten (deshalb stehen sie in den Einstellungen und nicht im Menüband), und was ein Nutzer macht, ist eine eigene Datei, die er weitergeben kann. Die mitgelieferten Themes bleiben im Programm; eigene Themes muss niemand zu Strax beitragen.

**Einstieg.** Rechts neben der Überschrift „Theme“ steht ein flacher Knopf für das Theme, das gerade zu sehen ist (bei „Like the system“ das helle oder dunkle): „Customize Nord…“ für ein mitgeliefertes Theme, „Edit Paper…“ für eine eigene Datei. Die Karten selbst bekommen keine Knöpfe; ein Klick auf eine Karte wählt weiter nur.

**Die Seite.** Der Knopf ersetzt den Inhalt von Appearance durch die Editor-Seite; Größe und Navigation des Dialogs bleiben. Oben, fest stehend:

- „‹ Appearance“ (zurück), das Namensfeld, darunter gedämpft „Based on Nord · my-nord.toml“.
- Segmente **Window · Editor · Syntax · Compare**. Es ist immer nur eine Gruppe zu sehen, 6 bis 11 Farben, nicht 37 auf einmal.
- Bei Editor, Syntax und Compare eine Vorschau, rund 130 px hoch, in den Farben des Themes: sechs Zeilen Code mit Zeilennummern, aktueller Zeile, Auswahl, Suchtreffer, Klammerpaar, Leerzeichenpunkten und je einem Wort jeder Syntaxkategorie; bei Compare zwei Zeilen links und rechts mit Zeilen- und Zeichenfarben. Window braucht keine, denn der Dialog selbst ist in diesen Farben gezeichnet.

Darunter, scrollbar, eine Zeile je Farbe:

```
[■]  Line numbers                          [ #868DA0 ]  ↺
     editor.line_number · from Nord
```

- Links ein Farbfeld (28 px), ein Klick klappt die Farbauswahl darunter auf. Daneben der Name und gedämpft der Schlüssel in der Datei, damit man die Datei lesen lernt.
- Geerbte Farben tragen „from Nord“. Selbst gesetzte haben den Namen in 600 und den Knopf ↺: Er löscht die Zeile aus der Datei, die Farbe der Basis gilt wieder.
- Rechts das Hex-Feld, 96 px: `#RRGGBB` oder `#RRGGBBAA`, das `#` darf fehlen. Die Farbe gilt, sobald die Eingabe vollständig ist; bis dahin bleibt die alte, und der Rand des Felds steht in der Warnfarbe.

**Was sich bearbeiten lässt:** die Farbschlüssel aus „Farben“, mit den Namen der Theme-Dateien.

| Gruppe | Schlüssel |
| --- | --- |
| Window (11) | `ui.chrome`, `ui.ribbon`, `ui.border`, `ui.text`, `ui.text_muted`, `ui.tab_active`, `ui.tab_hover`, `ui.accent`, `ui.accent_on`, `ui.accent_soft`, `ui.accent_strong` |
| Editor (11) | `editor.background`, `foreground`, `current_line`, `line_number`, `cursor`, `selection`, `selection_inactive`, `find_match`, `whitespace`, `bracket_match`, `control_char` |
| Syntax (9) | `syntax.keyword`, `string`, `comment`, `function`, `type`, `number`, `constant`, `tag`, `attribute` |
| Compare (6) | `diff.added_line`, `removed_line`, `changed_line`, `added_char`, `removed_char`, `changed_char` |

Nicht auf der Seite: `ui.shadow` (ein zusammengesetzter Wert), Fett und Kursiv der Syntax, Schrift und Cursor des Themes. Sie bleiben der Datei vorbehalten; „Open file“ öffnet sie als Tab, wie „Edit settings.toml“. Schrift und Schriftgröße stehen ohnehin in Appearance.

**Farbe wählen** ohne Farbwähler: iced 0.14 hat keinen, und eine Abhängigkeit wie `iced_aw` wäre für ein Feld zu viel. Das Farbfeld klappt zwei Reihen auf, immer nur in einer Zeile:

- **Heller und dunkler:** die Farbe in je drei Schritten Richtung Schwarz und Weiß (10, 20, 30 %), in der Mitte die aktuelle. Damit lässt sich eine Farbe fein stellen, ohne Zahlen zu tippen.
- **Aus diesem Theme:** bis zu zwölf andere Farben des Themes (Text- und Akzentfarben zuerst), damit die Palette zusammenpasst.

**Speichern** geschieht wie im übrigen Dialog sofort, ohne „Übernehmen“:

- **Mitgeliefertes Theme:** Solange nichts geändert ist, entsteht keine Datei. Die erste Änderung schreibt `themes/<name>.toml` im Konfigurationsordner, den Dateinamen aus dem Namensfeld („My Nord“ → `my-nord.toml`, gibt es ihn schon: `my-nord-2`), und stellt `theme = "my-nord"` ein, wie ein Klick auf eine Karte („Like the system“ endet damit).
- **Eigene Datei:** Sie selbst wird geändert. Jede Änderung ersetzt, ergänzt oder löscht genau eine Zeile; Kommentare, Reihenfolge, Zeilenenden und was die Seite nicht kennt (Schrift, Cursor, Schatten, Fett und Kursiv) bleiben stehen, wie bei `set_setting` für settings.toml. Ein neuer Name ändert nur `name`, nicht den Dateinamen, damit settings.toml weiter stimmt. Kann eine Zeile nicht sicher ersetzt werden (etwa bei `editor = { … }` in einer Zeile), zeigt die Seite die Farben nur an und bietet „Open file“ an.
- In „Your themes“ steht künftig der `name` der Datei statt des Dateinamens.
- Eine neue Datei sieht so aus:

```toml
# Made in Strax: only the colours that differ from "nord".
name = "My Nord"
extends = "nord"

[editor]
background = "#2B303B"

[syntax]
comment = "#7B88A1"
```

- **Live:** Nach jedem Schreiben lädt Strax das Theme sofort aus der Datei, auf demselben Weg wie beim Start. Zu sehen ist also genau, was die Datei ergibt, im ganzen Fenster und im Dialog. Der Beobachter des Theme-Ordners lädt 150 ms später dasselbe noch einmal; das ändert nichts.
- Ein Rückgängig gibt es nicht. Dafür ↺ je Farbe und „Delete theme“ für eine eigene Datei, mit Rückfrage in der Seite („Delete my-nord.toml?“ Ja/Nein); danach gilt wieder die Basis.

**Kontrast.** Nach jeder Änderung rechnet der Kern die Regeln aus „Kontrastregeln“ für das ganze Theme nach. Es sind dieselben wie im Test `built_in_themes_keep_the_contrast_rules`, dazu Text auf dem Menüband und auf den Vergleichsfarben; sie stehen als Daten im Kern, und ein Test prüft, dass Hell, Dunkel und hoher Kontrast keine Warnung bekommen. Ziele: 4,5:1 für Text, 3:1 für Formen ohne Text (Cursor, Akzent, unsichtbare Zeichen) und für Text auf der Auswahl. Erreicht schon die Basis die Ziele des hohen Kontrasts (7:1), gelten diese.

- Gewarnt wird nur bei Regeln, an denen eine selbst gesetzte Farbe beteiligt ist. Wer Nord anpasst, sieht keine Warnung für dessen blasse Kommentare, die so gewollt sind (siehe „Mitgelieferte Themes“), solange er weder Kommentare noch Hintergrund ändert.
- Die Warnung steht unter der Zeile der geänderten Farbe, mit ⚠ in der Warnfarbe (nicht nur Farbe, siehe „Barrierefreiheit“): „⚠ Comments on this: 3.1:1, needs 4.5:1“. Höchstens drei Zeilen, dann „and 4 more“. Ein Segment trägt ein ⚠, wenn eine seiner Zeilen eine Warnung hat, damit sie auch aus einer anderen Gruppe zu sehen ist.
- „Fix“ neben der Warnung schiebt die geänderte Farbe in Schritten von 5 % Richtung Schwarz oder Weiß, bis ihre Regeln erfüllt sind (dieselbe Regel wie bei den mitgelieferten Themes).
- Gespeichert wird auch mit Warnung; es ist das Theme des Nutzers.

**Themes weitergeben.** Ein eigenes Theme ist genau eine Datei im Theme-Ordner. „Customize“ kopiert nur mitgelieferte Themes; eine Datei aus dem Editor erweitert also ein Theme, das jeder mit Strax hat, und gilt bei jedem, der sie bekommt. Eigene Dateien werden selbst bearbeitet, ihr `extends` bleibt, wie es ist.

- „Your themes“ steht immer da, mit „Add theme file …“ rechts neben der Überschrift: ein Dateidialog; die Datei wird wie beim Laden geprüft (ein Syntaxfehler mit Zeile verhindert das Hinzufügen) und in den Theme-Ordner kopiert, dann gewählt. Ohne eigene Dateien steht dort ein gedämpfter Satz, dass sie hier erscheinen.
- Die Editor-Seite bekommt „Export …“ (Speichern-Dialog), um die Datei weiterzugeben. Beides über rfd, das schon da ist.
- Die mitgelieferten Themes bleiben Konstanten im Programm (Tim, 4. Dezember 2026); ein Umzug in Dateien im Repository, damit andere Themes zu Strax beitragen, ist nicht gewünscht.

**Startzeit und Nicht-Ziele.** Vor dem ersten Bild geschieht nichts davon: Die Seite liest Basis und Datei erst beim Öffnen; Vorschau, Farbauswahl und Kontrastregeln gibt es nur, solange sie offen ist. Keine neue Abhängigkeit. Das Menüband bleibt, wie es ist; der Dialog behält seine Größe und zeigt je Gruppe nur wenige Zeilen.

**Im Kern** kommt dazu, testgetrieben: die Liste der Farbschlüssel mit Lesen und Setzen am `Theme`; die Kontrastregeln als Daten mit „wer ist beteiligt“; das Ändern einer einzelnen Farbe in einem Dateitext, ohne den Rest anzufassen (über die Positionen, die der TOML-Parser schon liefert); der Name einer neuen Datei aus dem Namensfeld.

## Farben

Ein Akzent, sonst kühle Grautöne. Der Akzent von Hell und Dunkel ist das Blau des Logos (Entscheidung von Tim, 4. Dezember 2026; vorher Indigo `#4450D0`/`#8C96FF`), im hohen Kontrast bleibt er Gelb. Die Werte sind die Vorgabe für die drei eingebauten Themes. Die Schlüssel sind ein Vorschlag für die Theme-Dateien (TOML), die endgültigen Namen legt die Implementierung fest.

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
| `accent` | `#0063FC` | `#4DA3FF` | `#FFD23F` | Logo, Cursor, ●, Fokus, Hauptknopf eines Dialogs |
| `accent.on` | `#FFFFFF` | `#07172C` | `#000000` | Text auf `accent` |
| `accent.soft` | `#E3EDFF` | `#173A66` | `#332A00` | eingeschaltete Schalter, Sprach-Chip, gewählte Auswahl in den Einstellungen |
| `accent.strong` | `#0049BF` | `#BEDBFF` | `#FFE680` | Text auf `accent.soft` |

Im hohen Kontrast haben auch inaktive Tabs und Knöpfe einen 1-px-Rand in `ui.border`, damit Flächen ohne Farbunterschied erkennbar bleiben.

### Editor

| Schlüssel | Hell | Dunkel | Hoher Kontrast |
| --- | --- | --- | --- |
| `editor.background` | `#FFFFFF` | `#15171E` | `#000000` |
| `editor.foreground` | `#1B1E27` | `#E6E8EE` | `#FFFFFF` |
| `editor.current_line` | `#F2F6FD` | `#1E2230` | `#1A1A1A` |
| `editor.line_number` | `#656B7A` | `#868DA0` | `#C8C8C8` |
| `editor.cursor` | `#0063FC` | `#4DA3FF` | `#FFD23F` |
| `editor.selection` | `#D6E6FF` | `#1C3F75` | `#00264D` |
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
| `diff.added_mark` | `#2B9A55` | `#4CB874` | `#3FDB7A` |
| `diff.removed_mark` | `#D1353F` | `#E5545C` | `#FF6B6B` |
| `diff.changed_mark` | `#B07800` | `#D9A633` | `#FFD23F` |

Hinzugefügt und entfernt unterscheiden sich zusätzlich durch ein Zeichen am Rand (`+`, `−`), nicht nur durch die Farbe. Die drei `*_mark` (M21) sind die Striche für Git-Änderungen am Rand und die Buchstaben im Dateibaum; sie sind kräftiger als die Zeichenfarben, weil ein 3 px schmaler Strich auf dem Editor-Hintergrund zu sehen sein muss. In den mitgelieferten Themes kommen sie aus Grün, Rot und Gelb des jeweiligen Themes, aufgehellt oder abgedunkelt bis 3:1 auf dem Hintergrund.

### Kontrastregeln

Gerechnet nach WCAG 2.x (relative Leuchtdichte), Werte vom 4. Dezember 2026 (blauer Akzent):

| Regel | Hell | Dunkel | Hoher Kontrast |
| --- | --- | --- | --- |
| Text auf Editor-Hintergrund | 16,7:1 | 14,6:1 | 21:1 |
| Schwächste Syntaxfarbe auf Hintergrund (Ziel ≥ 4,5, HK ≥ 7) | 4,98 (`number`) | 5,89 (`comment`) | 10,4 (`tag`) |
| Syntax auf aktueller Zeile (Ziel ≥ 4,5) | ≥ 4,60 | ≥ 5,21 | ≥ 8,6 |
| Syntax auf Auswahl (Ziel ≥ 3) | ≥ 3,95 | ≥ 3,43 | ≥ 7,49 |
| Zeilennummern auf aktueller Zeile (Ziel ≥ 4,5) | 4,92 | 4,77 | 10,4 |
| Gedämpfter Text auf `ui.chrome` (Ziel ≥ 4,5) | 5,59 | 6,91 | 15,9 |
| Unsichtbare Zeichen auf Hintergrund (Ziel ≥ 3) | 3,19 | 3,66 | 8,03 |
| Text auf Suchtreffer | 13,0 | 5,54 | 8,63 |
| `accent.on` auf `accent` (Ziel ≥ 4,5, HK ≥ 7) | 5,01 | 6,85 | 14,5 |
| `accent.strong` auf `accent.soft` (Ziel ≥ 4,5, HK ≥ 7) | 6,59 | 8,05 | 11,5 |
| `accent` auf `ui.chrome`, Logo und Fokus (Ziel ≥ 3) | 4,52 | 6,27 | 14,5 |
| Cursor auf Hintergrund (Ziel ≥ 3) | 5,01 | 6,82 | 14,5 |
| Git-Markierungen auf Hintergrund und `ui.chrome` (Ziel ≥ 3) | ≥ 3,23 | ≥ 4,51 | ≥ 7,57 |

Die Kriterien aus dem Konzept (hoher Kontrast ≥ 7:1 für Text) sind damit erfüllt. Der Kern-Test `built_in_themes_keep_the_contrast_rules` (`crates/strax-core/tests/themes.rs`) rechnet diese Regeln aus den eingebauten Themes nach; `light_and_dark_take_their_accent_from_the_logo_blue` hält Akzent und Cursor im Farbton des Logos.

Hinweis: Die Mockups auf der Leinwand nutzen für Zeilennummern und Kommentare noch etwas hellere Werte. Gültig sind die Tabellen hier.

Die Regeln gelten für die drei eigenen Themes. Für die mitgelieferten gelten schwächere, siehe nächster Abschnitt.

## Mitgelieferte Themes

Neben Hell, Dunkel und hohem Kontrast bringt Strax 14 verbreitete freie Themes mit (Wunsch von Tim, 4. Dezember 2026, „auf jeden Fall die Catppuccin-Themes“). Name in `settings.toml` und für `extends`, dann die Beschriftung im Dialog:

| Name | Im Dialog | Art |
| --- | --- | --- |
| `catppuccin-latte` | Catppuccin Latte | hell |
| `catppuccin-frappe` | Catppuccin Frappé | dunkel |
| `catppuccin-macchiato` | Catppuccin Macchiato | dunkel |
| `catppuccin-mocha` | Catppuccin Mocha | dunkel |
| `dracula` | Dracula | dunkel |
| `nord` | Nord | dunkel |
| `gruvbox-dark` | Gruvbox Dark | dunkel |
| `gruvbox-light` | Gruvbox Light | hell |
| `solarized-dark` | Solarized Dark | dunkel |
| `solarized-light` | Solarized Light | hell |
| `one-dark` | One Dark | dunkel |
| `tokyo-night` | Tokyo Night | dunkel |
| `rose-pine` | Rosé Pine | dunkel |
| `rose-pine-dawn` | Rosé Pine Dawn | hell |

- Sie stehen als Konstanten im Kern (`crates/strax-core/src/theme/ported.rs`), wie die eigenen Themes: keine Dateien, nichts wird beim Start gelesen.
- `theme_light` und `theme_dark` nehmen sie auch, etwa Latte und Mocha nach dem System. Im Dialog setzt „Like the system“ weiter Hell und Dunkel; ein anderes Paar gibt es nur über die Datei.
- Eine Theme-Datei kann eines davon mit `extends` erweitern und einzelne Farben ändern.
- Quellen und Lizenzen der Paletten: `docs/DEPENDENCIES.md`, „Farbpaletten (im Programm)“.

**Übernommen** wird, was die Palette veröffentlicht: Hintergrund, Fenster (die dunklere Stufe, z. B. Catppuccin `mantle`), Text, gedämpfter Text, Akzent, Cursor, Auswahl, Rot, Orange, Gelb, Grün und die acht Syntaxfarben in den Rollen, die das Theme selbst dafür vorsieht.

**Abgeleitet** wird, was Strax darüber hinaus braucht:

| Schlüssel | Regel |
| --- | --- |
| `ui.ribbon` | Editor-Hintergrund |
| `ui.border` | 12 % Text in Fensterfarbe |
| `ui.tab_active` | dunkle Themes die Fläche über dem Hintergrund (Catppuccin `surface0`), helle der Hintergrund |
| `ui.tab_hover` | 6 % Text in Fensterfarbe |
| `ui.shadow` | wie bei Hell in hellen Themes, sonst keiner |
| `accent.on` | Hintergrund oder Text des Themes, was auf `accent` besser lesbar ist; erreicht keines 4,5:1, Schwarz oder Weiß |
| `accent.soft` | 22 % Akzent im Hintergrund |
| `accent.strong` | Akzent mit 35 % Text, bis ≥ 4,5:1 auf `accent.soft` geschoben |
| `editor.current_line` | halb zwischen Hintergrund und Fläche |
| `editor.selection` | die Auswahlfarbe des Themes mit der Deckkraft, die es angibt |
| `editor.find_match` | 35 % Gelb im Hintergrund, bis Text darauf ≥ 4,5:1 hat |
| `editor.whitespace` | 60 % gedämpfter Text im Hintergrund |
| `editor.bracket_match` | Fläche |
| `editor.control_char` | Orange |
| `diff.*` | Grün, Rot, Gelb: 14 % im Hintergrund für Zeilen, 30 % für Zeichen |

**Kontrast:** Die Farben des Texts bleiben die des Originals, auch wo sie unter den Regeln der eigenen Themes liegen. Wer Nord oder Rosé Pine wählt, will sie so sehen; ein „verbessertes“ Nord wäre kein Nord mehr. Am schwächsten sind in dunklen Themes die Kommentare (Nord 2,4:1, One Dark 2,3:1), in hellen das Gelb und Orange (Catppuccin Latte Typen 2,3:1, Rosé Pine Dawn Strings und Zahlen 2,1:1, Solarized Light Kommentare 2,5:1). Text auf Hintergrund liegt überall bei mindestens 4,1:1 (Solarized Light).

Die Fensterfarben dagegen werden geschoben, bis sie lesbar sind, denn für Menüband, Tabs und Statusleiste hat das Original sie nicht gewählt: Text und gedämpfter Text auf Fenster und Menüband, `accent.strong` auf `accent.soft`, Zeilennummern auf der aktuellen Zeile und Text auf Suchtreffern je ≥ 4,5:1. Geschoben heißt: in Schritten von 5 % Richtung Schwarz oder Weiß, so wenig wie nötig. `accent.on` auf `accent` erreicht 4,5:1 nach der Regel oben; der Akzent selbst bleibt der veröffentlichte und hat auf dem Fenster in allen 14 Themes ≥ 3:1 (Logo und Fokus). Der Kern-Test `ported_themes_keep_the_window_readable` rechnet das für alle 14 nach, `popular_free_themes_come_with_their_published_palettes` prüft Stichproben der veröffentlichten Werte.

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
| Eckenradius | 14 px Karten (Menüband, Suchleiste, Schnell öffnen, In Dateien suchen) · 11 px Tabs · 9–10 px Knöpfe · 8 px Listenzeilen · 4 px Suchtreffer |
| Klickflächen | mindestens 40 × 40 px; Kopfzeilen-Knöpfe 42–44 px |
| Abstände | 6 px zwischen Tabs · 4 px zwischen Menüband-Knöpfen · 10 px Rand um das Menüband |
| Linien | 1 px; Fokusring 2 px `accent` mit 2 px Abstand |
| Schatten | nur Suchleiste, Karten über dem Text (Schnell öffnen, In Dateien suchen), Aufklappmenüs, aktiver Tab (hell); im dunklen und kontrastreichen Theme keine |

## Icons

- Eigene Linien-Icons im 24-px-Raster, Strichstärke 1,8 (klein) bzw. 1,7 (groß), runde Enden, Farbe = Textfarbe.
- Im Programm als Vektorpfade (SVG-Pfaddaten, zur Build-Zeit eingebettet). Keine PNG-Dateien, kein Icon-Font, nichts wird beim Start dekodiert.
- Benötigt für v0.1: Einfügen, Ausschneiden, Kopieren, Rückgängig, Wiederholen, Suchen, Ersetzen, Gehe zu, Mehrfachauswahl, Leerraum (¶), Größer, Kleiner, Zeichensatz, Zeilenende, Einrückung, Sprache, Vergleichen, Schließen, Plus, Pfeil auf/ab, Pfeil rechts/unten und Ordner (Dateibaum, M14).
- Die Pfade aus den Entwürfen sind Platzhalter. Die Icons entstehen mit Claude Design (Entscheidung im Konzept); das Logo steht (siehe „Logo“).

## Logo

Tim hat das Logo am 4. Dezember 2026 festgelegt: eine kursiv geneigte Seite mit Eselsohr, drei Textzeilen und einem Text-Cursor, links drei Tempostreifen, die nach links auslaufen; darunter der Schriftzug „Strax“ in fetter Kursiver. Das Blau läuft von `#00AEFF` oben links nach `#0040DC` unten rechts.

- **Dateien** in `assets/logo/`: `strax-logo-original.webp` ist die Vorlage (2000 × 2000 px). Daraus erzeugt `generate.py` die Vektordateien: `strax-mark.svg` (nur die Bildmarke), `strax-logo.svg` (Marke und Schriftzug für hellen Grund) und `strax-logo-dark.svg` (heller Schriftzug für dunklen Grund). Die Bildmarke ist aus vermessenen Formen neu gebaut, damit ihre Kanten in jeder Größe sauber sind; der Schriftzug ist mit potrace aus der Vorlage nachgezogen. README und später die Homepage nutzen diese Dateien in Blau.
- **Im Programm** steht nur die Bildmarke, als Vektorpfade wie die Icons (`crates/strax-app/src/logo.rs`, von `generate.py` geschrieben; ein Test prüft, dass sie mit `strax-mark.svg` übereinstimmen). Sie nimmt die Farben des Themes an: Rahmen, Streifen und Cursor in `accent`, die Seite in `ui.ribbon`, die Textzeilen in `ui.text_muted`. Im hohen Kontrast ist sie also gelb. Statt des Blauverlaufs eine Fläche (Grundsatz „keine Verläufe“); nur die Tempostreifen laufen nach links in Transparenz aus, sonst wären sie keine.
- **Programm-Icon** (Fenster, Taskleiste, Dateimanager) in `assets/icon/`, ebenfalls von `generate.py` geschrieben (braucht dafür `rsvg-convert` aus librsvg): die Bildmarke in ihren Originalfarben mittig auf einem quadratischen, durchsichtigen Grund, so breit wie das Quadrat. Unter 24 px fehlt der Text-Cursor: Sein Strich wäre dort ein Viertelpixel und machte die Seite nur fleckig; die Textzeilen bleiben, weil sie die Seite als Text lesbar machen. Jede Größe wird einzeln aus dem Vektor gerechnet, nichts wird herunterskaliert.
  - `strax.ico` (Windows): 16, 20, 24, 32, 40, 48, 64 und 256 px, damit Windows bei 100 bis 200 % Skalierung eine passende Größe findet; bis 64 px als 32-Bit-Bitmap, die jeder Teil von Windows liest, 256 px als PNG.
  - `strax.icns` (macOS): 16 bis 1024 px als PNG, mit Inhaltsverzeichnis wie von `iconutil`.
  - `hicolor/` (Linux): PNG in 16, 24, 32, 48, 64, 128, 256 und 512 px und das SVG, in der Ordnerstruktur des Icon-Themes `hicolor`.
  - `strax-64.rgba`: das 64-px-Icon als rohe RGBA-Bytes für das Fenster unter X11.
- **Windows:** `crates/strax-app/build.rs` schreibt `strax.ico` als übersetzte Ressourcendatei (`.res`, byte-gleich mit der Ausgabe von `llvm-rc` für `1 ICON "strax.ico"`) und gibt sie dem Linker; link.exe und lld-link lesen `.res` selbst, es braucht also weder rc.exe noch eine Build-Abhängigkeit. Damit zeigen Explorer, Verknüpfungen und angeheftete Programme das Icon. Das laufende Fenster bekommt es erst, wenn es offen ist (`app/window_icon.rs`): Strax lädt die Ressource in den Größen, die Windows für großes und kleines Icon nennt, und setzt beide mit `WM_SETICON`. Über iced setzt winit nur das kleine Icon (`ICON_SMALL`), Taskleiste und Alt+Tab fragen aber nach dem großen. Nur Builds mit MSVC bekommen das Icon; für `windows-gnu` bräuchte GNUs ld es als COFF-Objekt aus windres, das lohnt erst, wenn es solche Builds gibt.
- **Linux:** Unter X11 bekommt jedes Fenster das 64-px-Icon mit den Fenstereinstellungen (`_NET_WM_ICON`); die Bytes sind ins Programm übersetzt, beim Start wird nichts gelesen oder dekodiert. App-ID unter Wayland und Fensterklasse unter X11 (`WM_CLASS`) sind `strax`, der Name des Programms; vorher war die Klasse leer. Wayland kennt keine Fenster-Icons: Der Compositor sucht die Desktop-Datei mit dem Namen der App-ID und nimmt deren Icon. Ein Entwurf liegt in `assets/linux/strax.desktop` (`desktop-file-validate` ohne Meldung); ein Test prüft, dass `Exec`, `Icon` und `StartupWMClass` den Programmnamen tragen. Bis ein Paket sie installiert, für einen Benutzer:

  ```bash
  cp -r assets/icon/hicolor ~/.local/share/icons/
  cp assets/linux/strax.desktop ~/.local/share/applications/
  ```
- **macOS:** `strax.icns` ist für das spätere App-Bundle gedacht: Es kommt nach `Strax.app/Contents/Resources/strax.icns`, die `Info.plist` nennt es mit `CFBundleIconFile` = `strax`. winit setzt unter macOS kein Fenster-Icon; ohne Bundle zeigt das Dock das allgemeine Programm-Icon.
- **Startzeit:** Vor dem ersten Bild kommt unter Linux nur dazu, dass die 16 KB Pixel in die Fenstereinstellungen kopiert und an den X-Server geschickt werden; unter Windows nichts, das Icon folgt dem offenen Fenster. Gemessen (Linux, Xvfb, Software-Renderer, 100 KB, je 20 Läufe, Median bis editierbar; der Stand davor als `--binary`, vorher und nachher abwechselnd in der Reihenfolge A-B-B-A, weil andere Builds liefen): warm 28,0 → 28,4 ms und 28,2 → 28,2 ms, kalt 49,1 → 48,9 ms. Der Unterschied liegt im Rauschen zwischen den Runden (`docs/measurements/results-linux-software-icon*.md`).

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
- Tooltips, Aufklappmenüs, das Menü und KeyTips werden erst bei Bedarf gebaut.
- Der Spike baut kein Menüband. Ob es das erste Bild verzögert, wird in Phase 1 gemessen (Kaltstart mit und ohne Menüband, gleiches Messverfahren wie im Spike). Kostet es mehr als 5 ms, wird es nach dem ersten Bild nachgezeichnet.
- **Gemessen mit M10** (Linux, Software-Renderer, `docs/measurements/results-linux-m10.md`): Das offene Menüband kostet gegenüber dem eingeklappten 2,3 ms (warm) bzw. 2,1 ms (Kaltstart-Näherung) bis zum ersten präsentierten Bild, die Icons davon etwa 1 ms. Nach dem Zusammenführen mit M11 sind es 2,4 ms warm und kalt. Es bleibt im ersten Bild.
- **Ordner (M14):** Vor dem ersten Bild wird kein Ordner gelesen und kein Beobachter gestartet. Stellt die Sitzung ein Fenster mit Ordner und offenem Dateibaum wieder her, zeigt das erste Bild die Spalte nur mit Kopf und „Reading …“, damit der Text danach nicht zur Seite springt; die Einträge kommen nach dem ersten Bild. Gemessen (Linux, Software-Renderer, `docs/measurements/results-linux-m14.md`): 0,2–0,4 ms mehr bis zum ersten präsentierten Bild (rund 1 %), gleich bei einem Ordner mit 50 000 Dateien.

## Barrierefreiheit

- Alles ist per Tastatur erreichbar: Menüband über Alt und KeyTips, Tabs über Strg+Tab. Was die Statusleiste per Klick anbietet (Sprache, Zeichensatz, Zeilenende), ist auch über das Menüband erreichbar. Ein Befehlsfeld wie Strg+Umschalt+P gibt es bewusst nicht; Schnell öffnen (Strg+P) findet nur Dateien, keine Befehle.
- Jeder Knopf hat einen zugänglichen Namen, auch reine Icon-Knöpfe (Grundlage für Screenreader in Phase 3).
- Fokus ist immer sichtbar (2-px-Ring in Akzentfarbe).
- Zustände nie nur über Farbe: ungespeichert = `●`, Vergleich = `+`/`−`, Schalter = Fläche und Zustand im Tooltip.

## Was noch nicht gestaltet ist

Menü, Kontextmenüs, Tab-Liste bei vielen Tabs, Auswahl-Popups der Statusleiste, Dialoge (ungespeicherte Änderungen, Fehlermeldung bei kaputtem Theme), das Theme „hoher Kontrast“ als Mockup, Icons in Endfassung. Diese entstehen mit Claude Design auf derselben Leinwand.

## Offene Punkte

- **Vergleichsansicht** (Stand M13):
  - Die Pfeile der Leiste haben je 22 × 29 px Klickfläche, die Chevron-Knöpfe im Kopf 32 × 32 px; beides liegt unter der 40-px-Regel. Eine breitere Leiste nimmt beiden Seiten Text; erst nach Tims Prüfung entscheiden.
  - Die Optionen im Kopf sind nur mit der Maus erreichbar. Damit „alles per Tastatur“ gilt, brauchen sie KeyTips oder Einträge im Menüband-Reiter „Ansicht“, solange ein Vergleich aktiv ist.
  - Die Seite ohne Fokus hebt ihre aktuelle Zeile weiter hervor; ob das stört oder beim Lesen hilft, prüft Tim.
  - Der Pfeil `↔` im Tab-Namen wird in der Oberflächenschrift (600) unruhig gezeichnet. Ersatz: ein eigenes Icon im Tab oder „a – b“.
  - Vergleiche kommen nach einem Neustart nicht wieder (die Sitzung speichert nur Tabs mit Dateien).

- **Einstellungen** (Stand M16):
  - Theme-Editor: umgesetzt (4. Dezember 2026), siehe „Themes bearbeiten“; Code in `app/theme_editor.rs`, Dateibearbeitung und Kontrast im Kern (`theme/file.rs`, `theme/contrast.rs`). Auf Xvfb geprüft: Anpassen von Dark, Light und hohem Kontrast, Hex-Eingabe, Farbfelder, Warnungen mit „Fix“, ↺, Umbenennen, Esc zurück, Löschen mit Rückfrage; die Datei enthält nur die geänderten Schlüssel, ein geleerter Abschnitt verschwindet wieder. Nicht prüfbar ohne Portal: „Add theme file …“ und „Export …“ (Dateidialoge), dafür Prüfschritt 15.
  - „Customize …“ und „Add theme file …“ sind per Tastatur erreichbar wie die übrigen Bedienelemente. Die Seite des Theme-Editors selbst ist es noch nicht: Tab springt dort nur zwischen den Abschnitten links und den Knöpfen unten, die Felder und Farbfelder erreicht nur die Maus. Esc führt zurück zu Appearance, der Fokus steht dann auf „Customize …“.
  - Bei 800 px Fensterhöhe zeigt die Seite unter der Vorschau nur drei bis vier Farbzeilen. Ob die Vorschau beim Scrollen stehen bleiben soll oder mitscrollen darf, entscheidet Tim nach Prüfschritt 15.

- **Programm-Icon** (Stand 4. Dezember 2026):
  - macOS zeigt Programm-Icons seit Big Sur meist auf einer abgerundeten Kachel; `strax.icns` hat die Marke ohne Kachel, so breit wie das Icon. Ob eine Kachel kommt, entscheidet Tim, wenn es ein App-Bundle gibt.
  - Die App-ID ist `strax`. Die Freedesktop-Spezifikation empfiehlt eine umgekehrte Domain (etwa `org.example.Strax`), Flathub verlangt sie. Dafür müsste Tim eine Domain festlegen; dann ändern sich App-ID, Name der Desktop-Datei und der Icons zusammen.
  - Die kleinen Größen sind aus dem Vektor gerechnet, nicht von Hand aufs Pixelraster gesetzt. Wirken 16 und 24 px unter Windows unscharf (Prüfschritt 13), wäre eine von Hand gesetzte Fassung der nächste Schritt.
- **Dateibaum:** entschieden (3. Dezember 2026): eigene Spalte, standardmäßig geschlossen, getrennt von der Tab-Spalte; erscheint nach „Ordner öffnen“. Gestaltung wie die Tab-Spalte (`ui.chrome`, 1-px-Linie zum Editor), auf der den Tabs gegenüberliegenden Seite, bei Tabs oben links. Umgesetzt mit M14, siehe „Ordner“.
- **Kandidaten** im Menüband: entschieden (3. Dezember 2026): alle freigegeben. Damit bleibt der Reiter „Werkzeuge“. Zeilenumbruch und abschaltbare Zeilennummern sind nicht freigegeben und entfallen (Zeilenumbruch am 11. Dezember 2026 doch beauftragt, M27).
- **Eigene Titelleiste:** mit M10 (3. Dezember 2026) noch verworfen, weil winit unter Windows keine Hit-Test-Rückmeldung bietet und unter Linux Rahmen und Knöpfe nachgebaut werden müssen. Am 4. Dezember 2026 auf Tims Wunsch doch eingebaut, mit den Grenzen unter „Eigene Titelleiste“. Neu prüfen, wenn winit Hit-Tests anbietet: dann ginge das Einrastmenü von Windows 11.
- **Terminal** (Stand M17):
  - Mausmeldungen an Programme (Klicks in htop oder in vim mit `mouse=a`) gibt es nicht; das Rad sendet dort Pfeiltasten. Eine Auswahl mit der Maus geht immer.
  - Unter Windows ist ConPTY nur übersetzt und mit Clippy geprüft, nicht gelaufen (Prüfschritt 18).
  - Das Terminal kommt nach einem Neustart nicht wieder; die Sitzung speichert weder Shell noch Ausgabe.
- **Hex-Ansicht** (Stand M20):
  - Kein „Gehe zu Versatz“ und kein Ersetzen in der Hex-Ansicht; die Suche zählt ihre Treffer nicht.
  - Zieht man beim Markieren über den Rand, scrollt die Ansicht nur, solange sich die Maus bewegt; hält man sie still, bleibt sie stehen.
  - Geänderte Bytes überleben keinen Absturz: Anders als Text kommen sie in keine Wiederherstellungskopie.
  - Ändert ein anderes Programm die Datei, während der Hex-Editor sie zeigt, merkt Strax das erst, wenn die Ansicht neu öffnet; Speichern überschreibt dann die fremde Änderung.
  - Kein waagrechtes Scrollen: Bei sehr großer Schrift oder schmalem Fenster ist die ASCII-Spalte abgeschnitten.
  - Kein Tastenkürzel; ob Hex eines braucht, entscheidet Tim nach Prüfschritt 19.
  - Die Hex-Ansicht kommt nach einem Neustart nicht wieder; der Tab zeigt dann seinen Text bzw. die Karte der Binärdatei.
- **Git** (Stand M21):
  - Nur der aktive Tab eines Fensters hält seine Striche aktuell; ein Tab im Hintergrund holt sie nach, wenn er nach vorn kommt.
  - Ohne sichtbaren Dateibaum merkt Strax einen Commit aus einem anderen Programm erst, wenn das Fenster den Fokus bekommt oder gespeichert wird; mit Commits aus dem eingebauten Terminal also erst beim nächsten Speichern oder Fokuswechsel.
  - Kein Tooltip an den Buchstaben im Baum und kein Klick auf einen Strich am Rand, der den alten Stand zeigt; dafür gibt es „Compare with last commit“.
  - Submodule zählen nur mit ihrem eigenen Commit, nicht mit Änderungen darin (`--ignore-submodules=dirty`).
- **Dateien auf einem Server** (Stand M22):
  - Ändert jemand die Datei auf dem Server, während sie in Strax offen ist, überschreibt Speichern seine Änderung ohne Frage; Strax vergleicht vor dem Senden nicht.
  - Kein Passwort: Wer sich nur mit Passwort anmelden kann, braucht einen Schlüssel oder den Agent. Ein Dialog dafür müsste ein Terminal für `ssh` nachbauen.
  - Die Kopien liegen unverschlüsselt im Datenordner, solange der Tab offen ist oder eine Kopie noch zu senden ist; bei Dateien mit Geheimnissen (etwa `.env`) bleibt dort eine Kopie, bis der Tab schließt.
  - Unter Windows und macOS nur übersetzt, nicht mit einem echten Server geprüft (Prüfschritt 21). Unter Windows braucht es das OpenSSH der Windows-Features (`C:\Windows\System32\OpenSSH\sftp.exe`), das seit Windows 10 1809 meist installiert ist.
  - Kein Öffnen-Dialog für den Server und kein entfernter Dateibaum; den Pfad muss man kennen.
- **Deutsche Oberfläche:** entschieden (11. Dezember 2026): Der Reiter „Start“ war auf Deutsch bei 1200 px rund 280 px zu breit. Tim hat gewählt, dass kleine Knöpfe dann nur ihr Icon zeigen (siehe „Menüband › Aufbau“); verworfen sind kürzere deutsche Beschriftungen (reichten allein nicht) und ein breiteres neues Fenster.
- **Schriften:** entschieden (3. Dezember 2026): JetBrains Mono wird mitgeliefert; die Oberfläche nutzt die Systemschrift, gefunden über feste Pfade je Plattform ohne Suche.

## Prüfschritte für Tim

Was nur Tim beurteilen kann, sobald es einen Build mit Menüband gibt:

1. Bei 100 % und 150 % Windows-Skalierung: Ist die Oberfläche groß genug, ohne plump zu wirken? Vergleich mit Notepad++ und VS Code nebeneinander.
2. Hell, Dunkel, hoher Kontrast je 10 Minuten mit einer echten Datei arbeiten: Stört eine Farbe, ist etwas zu blass?
3. Tabs links und rechts mit 15 offenen Dateien: Findet man den gesuchten Tab schneller als oben?
4. Menüband ein- und ausgeklappt: Wird es nach einer Woche noch benutzt oder nur noch die Kürzel?
5. Über Remote Desktop: Wirkt Strax ohne Schatten und Animationen noch ruhig und fertig?
6. Dateibaum (M14) mit einem echten Projekt, einmal mit Tabs oben, einmal mit Tabs links: Passt die Seite, ist die Spalte breit genug, sind Pfeile und Einzug ruhig genug?
7. Schnell öffnen (Strg+P) in einem großen Ordner: Kommt die Liste schnell genug, findet die Rangfolge die gemeinte Datei mit drei, vier Buchstaben?
8. In Dateien suchen (Strg+Umschalt+F): Reichen acht Zeilen Ergebnisliste? Stört es, dass der Text nach unten rückt, wenn die Karte über der Cursorzeile aufgeht?
9. Tastatur zwischen Text, Baum und Karte: Ist jederzeit klar, wohin getippt wird? Der Cursor im Text blinkt weiter, auch wenn der Baum die Tastatur hat.
10. Einstellungen nur mit der Tastatur (Strg+Komma, dann Tab, Pfeile, Leertaste) in Hell, Dunkel und hohem Kontrast: Ist der Fokusring sofort zu finden? Lassen sich fokussierte und gewählte Theme-Karte auseinanderhalten (beide haben einen Rand in `accent`, die gewählte zusätzlich eine Füllung)? Reicht es, dass die Schriftliste per Tastatur nur geschlossen durchblättert wird?
11. Vergleichsansicht mit zwei echten Fassungen einer Datei, in allen drei Themes: Sind Platzhalter, Zeilenfarben und Zeichenmarkierung auf einen Blick zu unterscheiden? Treffen sich die Pfeile der Leiste ohne Zielen? Fühlt sich das gemeinsame Scrollen beider Seiten ruhig an?
12. Eigene Titelleiste unter Windows 11: Fenster an der Kopfzeile ziehen, an den Bildschirmrand ziehen (Einrasten), Doppelklick, Rechtsklick (Fenstermenü), Win+Pfeiltasten, Alt+F4, Klick aufs Taskleistensymbol. An allen vier Kanten und Ecken die Größe ändern: Trifft man die 4-px-Ränder, ohne zu suchen? Schließen mit der Maus in die obere rechte Ecke werfen, maximiert und nicht maximiert. Stört die 1-px-Linie oben im hellen Theme? Dasselbe kurz unter GNOME (Wayland) und über Remote Desktop.
13. Programm-Icon unter Windows (Release-Build mit MSVC) bei 100 % und 150 %: `strax.exe` im Explorer in den Ansichten Details, Mittelgroß und Extra groß; das laufende Strax in der Taskleiste, in Alt+Tab und im Task-Manager; angeheftet an Taskleiste und Start. Ist es überall das Icon und nicht das allgemeine Programmsymbol? Ist es scharf, und ist die Seite in 16 und 24 px noch als Seite zu erkennen?
14. Programm-Icon unter Linux mit Wayland (GNOME oder KDE): Icons und Desktop-Datei wie unter „Logo“ installieren, Strax starten. Zeigen Dock bzw. Taskleiste und Alt+Tab das Icon und gruppieren sie das Fenster unter „Strax“? Ohne installierte Desktop-Datei bleibt es beim allgemeinen Symbol, das ist erwartet.
15. Theme-Editor (Einstellungen › Appearance › „Customize …“): ein mitgeliefertes Theme anpassen, bis es gefällt. Sind Farbfelder, Hex-Feld und Vorschau genug, oder fehlt ein Farbwähler? Stören die Warnungen oder helfen sie, und trifft „Fix“ eine brauchbare Farbe? Mit „Export …“ eine Datei speichern, sie löschen und mit „Add theme file …“ wieder holen, unter Windows und unter GNOME (Portal-Dialog). Ist die Seite in einem kleinen Fenster noch zu bedienen?
16. Updates, sobald es eine Version nach 0.1.0 gibt, jeweils mit der vorigen Version installiert: Erscheint der Knopf „Update to …“ spätestens 10 s nach dem Start? Liest sich der Dialog, auch mit mehreren Versionen dazwischen? Dann „Install update“ bzw. „Download update“ unter Windows (MSI: startet das Installationsprogramm nach dem Schließen, fragt es nach Administratorrechten, ist danach die neue Version im Startmenü?), unter macOS (öffnet sich das Disk-Image, lässt sich Strax nach „Programme“ ziehen und ersetzen?), mit der AppImage (unter GNOME und KDE; findet ein Starter wie Gear Lever die neue Datei?) und aus dem AUR (öffnet sich das Terminal, läuft paru oder yay durch?). Stört der Knopf in der Kopfzeile, oder fällt er zu wenig auf?
17. Schrift mit dem GPU-Renderer (`renderer = "gpu"`) unter Windows und macOS gegen Software (`renderer = "software"`, nur zum Vergleich): Ist sie jetzt gleich kräftig? Seit dem 4. Dezember 2026 mischt wgpu die Farben wie tiny-skia (`web-colors`, `docs/DEPENDENCIES.md`); auf Xvfb ist die Textfläche pixelgleich, auf echter Hardware ungeprüft.
18. Terminal (Strg+J) unter Windows mit PowerShell und `cmd`, unter macOS mit zsh und unter Linux mit bash oder fish, je in Hell und Dunkel: Startet es im Ordner der Datei, ein neuer Tab im Home-Verzeichnis? Fühlt sich Tippen sofort an, auch wenn im Terminal gerade viel Ausgabe läuft? Passen die 16 Grundfarben zum Theme (`ls --color`, `git diff`, `git log --graph`)? vim, less und htop öffnen, Fenster dabei größer und kleiner ziehen und die Trennlinie verschieben. Strg+C bricht ab, Strg+R sucht im Verlauf, Esc geht an vim. Kopieren mit Strg+Umschalt+C, Einfügen mehrerer Zeilen mit Strg+Umschalt+V (bzw. Cmd+C/V): Führt die Shell das Eingefügte erst nach Enter aus? AltGr-Zeichen (`@`, `{`, `\` auf deutscher Tastatur) und ein Eingabemethoden-Zeichen (etwa ´ + e) tippen. Unter Windows: Schließt das Schließen des Tabs auch eine laufende `ping -t`? Über Remote Desktop: bleibt die Ausgabe flüssig?
19. Hex-Ansicht (Werkzeuge › Bytes › Hex editor) unter Windows, macOS und Linux, je in Hell, Dunkel und hohem Kontrast, mit einer echten Binärdatei (ein Bild, eine `.exe`, ein ZIP) und einer großen Logdatei: Öffnet die Binärdatei mit der Karte und „Show as hex“, und ist die Karte ruhig genug? Sind Versatz, Null-Bytes, Steuerzeichen (rot, `syntax.tag`), hohe Bytes (`syntax.number`) und Tab/LF/CR (`syntax.keyword`) auf einen Blick auseinanderzuhalten, oder ist es zu bunt? Scrollen mit Rad und Touchpad, Bild auf/ab, Strg+Ende, den Griff der Scrollleiste in der großen Datei ziehen: Fühlt es sich sofort an, und ist der 6 px schmale Griff gut genug zu treffen? Eine Datei bearbeiten, dann Hex einschalten: Steht „as saving would write them“, und stimmen die Bytes nach „Save with“ in UTF-16? Bearbeiten: in einer Kopie einer Binärdatei auf der Hex-Seite ein paar Bytes überschreiben, mit Tab auf die ASCII-Seite wechseln und Text tippen, mit Einfg einfügen, mit Entf und Rücktaste löschen, ans Ende anhängen, Strg+Z/Strg+Y; ist der Cursor auf beiden Seiten gut zu sehen, und trifft ein Klick das gemeinte Byte? Strg+S, dann die Datei mit einem anderen Programm prüfen. Markieren mit Umschalt+Pfeilen und durch Ziehen, auch über den unteren Rand hinaus: Ist das Band auf beiden Seiten gut zu sehen, und stört es den Cursor? Strg+C auf der Hex- und auf der ASCII-Seite, jeweils in einen anderen Editor einfügen; Hex-Ziffern aus einem anderen Programm mit Strg+V einfügen, dann Text auf der ASCII-Seite; Text auf der Hex-Seite einfügen: Ist die Meldung im Kopf verständlich? Strg+F mit „0x“ ein und aus, F3 bis zum Umlauf, Umschalt+F3 zurück: Sagt das Feld genug, und findet die Suche in der großen Datei schnell genug? In einer Textdatei ein Byte ändern und die Ansicht schließen: steht die Änderung im Text? Ein ungültiges Byte (etwa `ff` in UTF-8) eintippen und schließen: kommt die Frage? Beenden mit geänderter Binärdatei: kommt die Frage? Braucht Hex ein Tastenkürzel? Über Remote Desktop: bleibt das Scrollen flüssig?
20. Git (M21) in einem echten Repository, unter Windows, macOS und Linux, je in Hell, Dunkel und hohem Kontrast: eine Datei ändern, Zeilen einfügen, ändern und löschen. Sind die drei Striche am Rand (durchgehend grün, gestrichelt gelb, roter Querbalken) auf einen Blick auseinanderzuhalten, und stören sie neben den Zeilennummern? Folgen sie dem Tippen ohne Flackern? Im Dateibaum: Sind `M`, `A`, `U`, `D` und der Punkt am Ordner gut zu lesen, ohne dass der Baum unruhig wird? Im Terminal oder einem anderen Programm committen, dann zurück ins Fenster: verschwinden Striche und Buchstaben? Ansicht › Vergleichen › „Compare with last commit“: Ist die linke Seite der Stand im Commit, auch bei einer Datei in UTF-16 oder Windows-1252? Unter macOS ohne installierte Command Line Tools: keine Rückfrage zum Installieren, kein Fehler.
21. Dateien auf einem Server (M22), unter Windows (OpenSSH aus den Windows-Features), macOS und Linux, mit einem Server aus `~/.ssh/config` und einem mit Agent: `strax ssh://server/etc/hosts`, dann in Schnell öffnen `ssh://server/~/…` tippen und über Menü › Open from server … öffnen. Steht „Fetching …“, bis die Datei da ist, und erscheint sie mit richtigem Zeichensatz und Zeilenende? Ändern, Strg+S: Kommt „Sending to …“ und verschwindet wieder, und ist die Datei auf dem Server danach geändert, mit Besitzer und Rechten wie vorher? Netzwerk trennen, speichern: Ist die Meldung verständlich, kommt beim Schließen die Frage? Wieder verbinden, speichern: geht es durch? Einen Server, dessen Host-Schlüssel noch fehlt, und einen, der nur Passwörter annimmt: Sagen die Meldungen, was zu tun ist? Mit einem Server, der nicht antwortet (15 s), Strax mit diesem Tab neu starten: Erscheint das Fenster sofort, und reagieren Dateibaum und Menü während des Wartens? Zuletzt geöffnet: Stehen die Server-Dateien mit Server und Ordner da, und öffnen sie wieder?
22. Zeilenumbruch (M27) unter Windows, macOS und Linux, je mit GPU und Software: Ansicht › Anzeigen › Wrap lines in einer Datei mit langen Absätzen (Markdown), einer mit eingerücktem Code und einer Logdatei von 100 MB. Fühlt sich Scrollen mit Rad und Touchpad durch lange Absätze gleichmäßig an, ohne Springen an Zeilengrenzen? Tippen mitten in einem Absatz: Springt der Rest ruhig in die nächste Reihe, ohne Flackern? Pfeil hoch und runter durch einen Absatz und über kurze Zeilen: Bleibt die Spalte, wo man sie erwartet? Fenster breiter und schmaler ziehen: Bleibt die Stelle oben stehen? Stört es in Code, dass Folgereihen nicht eingerückt sind? Japanischer Text und Emoji: Bricht er vor dem Rand? Über Remote Desktop: bleibt das Scrollen flüssig?
23. Codefaltung (M28) unter Windows, macOS und Linux: eine Rust- oder Python-Datei und eine Markdown-Datei mit Codeblöcken. Maus über die Zeilennummern: Erscheinen die ▾ schnell genug und stören sie nicht beim Lesen, wenn die Maus weggeht? Sind ▸ und ⋯ in Hell, Dunkel und hohem Kontrast zu sehen, und ist das Ziel für den Klick groß genug (auch mit dem Touchpad)? Strg+K Strg+0 und Strg+K Strg+J, dann Pfeil runter über gefaltete Blöcke: Springt der Cursor, wie man es erwartet? Suche nach einem Wort in einem gefalteten Abschnitt: Klappt er ruhig auf, ohne dass die Ansicht springt? Mit Zeilenumbruch an: Scrollen durch gefaltete und umbrochene Zeilen gleichmäßig? Fehlt es, dass die Sitzung die Folds nicht behält?
24. Zweite Ansicht (M29) unter Windows, macOS und Linux: Strg+2 in einer langen Datei, rechts weit nach unten scrollen, dann abwechselnd links und rechts klicken und tippen. Ist klar, welche Seite die Tastatur hat (nur dort blinkt der Cursor)? Reicht die 1-px-Linie als Trennung, in Hell, Dunkel und hohem Kontrast? Fehlt in der Tableiste ein Zeichen für den Tab der anderen Seite? Mit Tab-Menü › Show beside zwei verschiedene Dateien nebeneinander: Ist es verständlich, dass ein Tab aus der Tableiste auf der Seite mit der Tastatur erscheint? Sind Strg+1 und Strg+2 auf deutscher und US-Tastatur gut erreichbar?
25. Funktionsliste (M30) unter Windows, macOS und Linux: Strg+R in einer großen Rust-, Python- oder TypeScript-Datei und in einer langen Markdown-Datei. Ist die Einrückung mit der Angabe „method in …“ rechts verständlich, oder wäre ein Symbol je Art besser? Stimmt die vorgewählte Definition an der Cursorstelle? Ist es angenehm, dass der Sprung die Stelle drei Zeilen unter den oberen Rand setzt? Ist Strg+R gut gewählt (in Notepad++ hat die Funktionsliste keine Taste)?
26. Dokumentkarte (M30) unter Windows, macOS und Linux, in Hell, Dunkel und hohem Kontrast: Sprache › Overview › Document map in einer langen Quelltextdatei. Ist die Karte mit 100 px zu breit oder zu schmal, sind 55 % Deckkraft der Balken und 7 % für den Ausschnitt richtig gewählt? Fühlen sich Klick, Ziehen und Mausrad auf der Karte flüssig an, auch über Remote Desktop? Bei geteilter Ansicht: Ist es verständlich, dass die Karte rechts außen die Seite mit der Tastatur zeigt, oder sollte jede Seite eine eigene Karte haben?
27. Drucken (M31) unter Windows, macOS und Linux: Menü › Print … in einer langen Quelltextdatei und in einer Datei mit Umlauten. Öffnet sich das PDF im gewohnten Programm, und druckt es von dort richtig (auch auf einem Drucker mit Letter-Papier, wo A4 verkleinert wird)? Sind 9 pt und die Farben des hellen Themes auf Papier gut lesbar? Fehlt im Kopf etwas (Datum, Name statt vollem Pfad)? Wird „nur die Auswahl drucken“ gebraucht? Export as PDF: Ist der vorgeschlagene Name `<Datei>.pdf` richtig?
28. Benannte Sitzungen (M31): Menü › Save session … mit zwei Fenstern (eines mit Ordner), dann alle Tabs schließen und Menü › Open session …. Ist der Platz in der Karte von Schnell öffnen verständlich, oder wird ein eigener Dialog erwartet? Stört es, dass neue Tabs ohne Datei nicht mitkommen? Werden Löschen und Umbenennen in der Karte gebraucht, oder reicht die Datei im Ordner `sessions` des Datenordners?
29. Eigene Tastenkürzel (M31) unter Windows, macOS und Linux: in `settings.toml` einen Abschnitt `[keys]` anlegen, etwa `"F5" = "insert_date_time"`, `"Ctrl+Alt+P" = "print"` (macOS: `"Cmd+Alt+P"`) und `"Ctrl+R" = "none"`, speichern. Wirken die Kürzel sofort, auch mit deutscher Tastaturbelegung und bei Zeichen wie `Ctrl+#`? Sind die Befehlsnamen der Vorlage verständlich, und fehlt ein Befehl? Wird ein Dialog zum Belegen vermisst?
30. Eigene Sprachen (M32): in der Sprachauswahl „Define a language …“ wählen, in `example.toml` Name, Endung und Schlüsselwörter einer Sprache eintragen, die Tim kennt (etwa eine Konfigurationssprache aus der Arbeit), speichern und eine passende Datei öffnen. Reichen die Möglichkeiten (Kommentare, Zeichenketten, drei Gruppen von Wörtern, Zahlen), oder fehlen Operatoren, Ordner-Faltung oder mehr Gruppen? Ist der Platz am Ende der Sprachauswahl auffindbar? Sind die Fehlermeldungen beim Vertippen verständlich?
31. Deutsche Oberfläche (M33) unter Windows, macOS und Linux mit deutschem System: Strax ohne `interface_language` starten. Ist alles deutsch, auch Tooltips der Knöpfe (auf Xvfb kam kein Tooltip, weil dort keine Mausbewegung ankam), Dialoge und Hinweise? Klingen die Begriffe natürlich (etwa „Zeilenenden säubern“, „Dokumentkarte“, „Leiser Text“ im Theme-Editor), stört das Du? Unter Einstellungen › Start und System › Sprache auf English und zurück: Wechselt alles sofort? Unter Windows: Ist die Sprache der Windows-Oberfläche erkannt, auch wenn Regionalformat und Anzeigesprache verschieden sind?
32. Knappes Menüband unter Windows, macOS und Linux, auf Deutsch und Englisch: das Fenster von voller Breite langsam schmaler ziehen, in „Start“ und „Ansicht“. Verlieren die Gruppen ihre Beschriftungen in einer sinnvollen Reihenfolge (von rechts), oder sollte eine oft genutzte Gruppe wie „Suchen“ sie länger behalten? Sind die Icons allein zu erkennen, und kommt der Tooltip mit Name und Kürzel schnell genug? Wirkt das Umspringen beim Ziehen unruhig? Mit der Tastatur (Alt, dann H): Sitzen die KeyTips klar unter den Icons?
