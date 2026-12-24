# Website

Die Website ist eine Startseite mit vier Nebenseiten (Installation, Kontakt, Impressum, Datenschutz), auf Englisch und auf Deutsch, gebaut mit Astro aus `site/` und veröffentlicht über GitHub Pages: zuerst unter `rellit.github.io/strax`, sobald die Domain eingerichtet ist unter `strax-edit.dev`. Sie folgt derselben Prüffrage wie das Programm: schnell da, ruhig, nichts Überflüssiges. Im Browser läuft kein Framework. Jede Seite hat ein paar Zeilen Skript für die Sprache (siehe „Sprachen“), die Startseite dazu wenige Zeilen für die Download-Markierung; das Skript des Kontaktformulars samt ALTCHA-Löser für den Spamschutz lädt nur die Kontaktseite. Die Abhängigkeiten stehen in `docs/DEPENDENCIES.md`, Abschnitt „Website“.

## Gestaltung

Vorlage ist Richtung A „Desktop (hell)“ aus dem Design-Artefakt „strax-edit.dev – Landingpage“ (Claude, 5. Dezember 2026): ein heller Schreibtisch mit Strax-Fenstern, Datei-Symbolen am linken Rand und einer Taskleiste mit Tabs. Die Farben stehen als Variablen am Anfang von `site/src/styles/global.css`.

Abweichungen vom Entwurf:

- Statt des Platzhalters zeigt das zweite Fenster das Bildschirmfoto aus dem README (`docs/images/strax-light.png`). Es bekommt keine eigene Titelleiste, weil es selbst ein Strax-Fenster ist; sein Tab in der Taskleiste heißt deshalb `brackets.rs` statt `main.rs`. Ein Klick öffnet das Bild in voller Größe.
- Inter und JetBrains Mono kommen von der Seite selbst, nicht von Google Fonts: keine Anfrage an Dritte.
- Die Download-Zeilen laden das Paket direkt (MSI, Disk-Image, AppImage für x86_64). Markiert ist die Zeile für das System des Besuchers, nicht fest Linux; ohne JavaScript ist keine markiert. Linux steht an erster Stelle, wie überall, wo es um Downloads geht. Darunter steht der Hinweis, dass Windows vor den unsignierten Paketen warnt, mit Link auf die Erklärung, dann eine Zeile mit allen Dateien des Release (aarch64, portable Archive, Prüfsummen) und der Installationsseite.
- Neu ist das Fenster `name.md` unter den Messwerten: Strax kommt von „schnurstracks“ (ohne Umwege, sofort), und das ist die Philosophie des Editors. Derselbe Text steht im README unter „The name“.
- Die Tabs der Taskleiste springen zu ihren Fenstern. Zur Installationsseite führen außerdem die Menüleiste, ein Symbol auf dem Schreibtisch der Startseite und deren Download-Knopf. Rechts stehen auf jeder Seite „Install“, „Contact“, „Impressum“, „Privacy“ (die Datenschutzerklärung) und „Licenses“ mit den Lizenztexten der Schriften und Skripte (`/licenses.txt`), auf den deutschen Seiten „Installation“, „Kontakt“, „Impressum“, „Datenschutz“ und „Lizenzen“.
- Rechts in der Menüleiste schaltet „EN | DE“ die Sprache um (siehe „Sprachen“).
- Installation, Kontakt, Impressum und Datenschutz sind je ein einzelnes Fenster in der Mitte des Schreibtischs, ohne Datei-Symbole. Impressum und Datenschutz sind in beiden Sprachen deutsch (`lang="de"`); auf den englischen Seiten bleiben Menü- und Taskleiste englisch.
- Version, Datum und Download-Adressen stehen nicht im Text, sie kommen beim Bauen von GitHub (siehe unten).
- Unter 1140 px Breite stehen Willkommensfenster und Bildschirmfoto untereinander statt überlappend, unter 960 px fehlen die Datei-Symbole (wie im Entwurf), unter 600 px werden die Abstände kleiner.

## Sprachen

Die Seite gibt es auf Englisch (Vorgabe, an der Wurzel) und auf Deutsch (unter `/de/`):

| Seite | Englisch | Deutsch |
| --- | --- | --- |
| Startseite | `/` | `/de/` |
| Installation | `/install/` | `/de/installation/` |
| Kontakt | `/contact/` | `/de/kontakt/` |
| Impressum | `/impressum/` | `/de/impressum/` |
| Datenschutz | `/datenschutz/` | `/de/datenschutz/` |

Die englischen Adressen sind dieselben wie vor der deutschen Fassung. `licenses.txt` gibt es nur auf Englisch, Impressum und Datenschutzerklärung nur auf Deutsch: Ihre englische Fassung ist derselbe Text mit englischer Menü- und Taskleiste und einem englischen Hinweis darüber.

**Deutsche Browser.** GitHub Pages liefert nur Dateien aus und kann nicht nach der Sprache des Browsers (`Accept-Language`) verzweigen. Deshalb entscheidet ein kurzes Skript im Kopf jeder englischen Seite, bevor etwas gezeichnet wird: Ist die erste Sprache des Browsers Deutsch (`de`, `de-DE`, `de-AT`, `de-CH` …), ersetzt es die Seite durch ihre deutsche Fassung, mit Anker und auf derselben Adresse (lokal, `rellit.github.io` oder Domain). Es lässt die Seite stehen, wenn der Besucher die Sprache schon gewählt hat oder von einer anderen Seite der Website kommt (Referrer). Deutsche Seiten leiten nie um: Wer einen Link auf `/de/` geschickt bekommt, soll ihn sehen. Ohne JavaScript gibt es keine Weiterleitung.

**Umschalter.** „EN | DE“ führt zur selben Seite in der anderen Sprache. Der Anker bleibt, weil beide Fassungen ihren Fenstern dieselben IDs geben (`#measured`, `#never` …). Die Wahl merkt sich der Browser in `localStorage` unter `strax-language`, damit die Weiterleitung sie beim nächsten Besuch nicht umkehrt; sie gilt auch umgekehrt, wer mit englischem Browser „DE“ wählt, landet beim nächsten Mal auf Deutsch. Ist der Speicher gesperrt, hält die Wahl über den Referrer, solange der Besucher auf der Seite bleibt. Die Datenschutzerklärung beschreibt das unter Ziffer 2 („Sprache“).

**Suchmaschinen.** Jede Seite nennt beide Fassungen mit `<link rel="alternate" hreflang>`, `x-default` ist die englische. Crawler melden in der Regel Englisch und werden nicht umgeleitet.

**Texte.** Jede Seiten-Komponente unter `site/src/components/pages/` hält ihre Texte für beide Sprachen nebeneinander; Menü- und Taskleiste stehen in `site/src/layouts/Desk.astro`, die Pfade nur in `site/src/data/language.ts`. Die deutschen Seiten duzen wie die Datenschutzerklärung. Zahlen setzt `formatQuantity` in `site/src/data/measurements.ts` je Sprache (39.5 ms, 39,5 ms).

## Aufbau

| Datei | Inhalt |
| --- | --- |
| `site/src/pages/`, `site/src/pages/de/` | die Adressen je Sprache; jede Datei bindet nur ihre Seiten-Komponente mit der Sprache ein |
| `site/src/components/pages/HomePage.astro` | die Startseite |
| `site/src/components/pages/InstallPage.astro` | Installation, Warnungen von Windows und macOS, Download prüfen, Aktualisieren, Deinstallieren. README, Release-Text und Startseite verlinken `#windows-warning` und `#macos`: Die Anker sind in beiden Sprachen gleich und bleiben, wie sie sind |
| `site/src/components/pages/ContactPage.astro`, `site/src/scripts/contact-form.ts`, `site/src/scripts/contact-texts.ts` | das Kontaktformular, sein Skript und dessen Texte je Sprache (`docs/KONTAKT.md`). Dasselbe Skript läuft auf timhaller.de und rellit.de; nur die Texte unterscheiden sich |
| `site/src/components/pages/ImpressumPage.astro`, `PrivacyPage.astro` | Impressum und Datenschutzerklärung |
| `site/src/data/language.ts` | die Sprachen, die Pfade jeder Seite je Sprache, der Speicherschlüssel des Umschalters |
| `site/src/pages/licenses.txt.ts` | Lizenztexte der Schriften und von ALTCHA, beim Bauen aus den npm-Paketen gelesen |
| `site/src/layouts/Desk.astro` | Rahmen jeder Seite: Kopf mit `hreflang`-Verweisen und Weiterleitung, Menüleiste mit Sprachumschalter, Taskleiste mit den Links zu Installation, Kontakt und Rechtstexten |
| `site/src/components/Window.astro`, `DesktopIcon.astro` | Fenster mit Titelleiste, Symbol auf dem Schreibtisch |
| `site/src/styles/global.css` | alle Stile; landen eingebettet im HTML |
| `site/src/data/release.ts` | neuestes veröffentlichtes Release über die GitHub-API: Version, Datum, Release-Seite, Download-Adressen |
| `site/src/data/repository.ts` | Adresse des Repositorys aus `Cargo.toml` (`[workspace.package] repository`) |
| `site/src/data/measurements.ts` | die Messwerte der Tabelle, ihre Beschreibung in beiden Sprachen |
| `site/src/data/maintainer.ts` | Name, Anschrift und E-Mail für Impressum, Datenschutz und Kontakt: Anschrift aus dem Impressum von timhaller.de, E-Mail info@rellit.de |
| `site/src/components/AurCommands.astro` | AUR-Befehle mit Umschalter zwischen paru, yay, pikaur und git (Radioknöpfe, geht ohne Skript) |
| `site/src/components/Command.astro` | ein Befehl mit Kopierknopf, für alle Befehle der Installationsseite; der Knopf erscheint nur mit Skript und kopiert den ganzen Block, Alternativen gehören deshalb in eigene Blöcke |
| `site/src/data/packages.ts` | Adresse und Schlüssel-Fingerabdruck des Paket-Repositorys, für `LinuxPackages.astro` auf der Installationsseite |
| `site/src/data/contact.ts` | Adresse des Kontakt-Relays, Vorgabe `https://rellit.de/api/contact`, beim Bauen änderbar mit `PUBLIC_CONTACT_ENDPOINT` |
| `site/contact-relay/` | der Dienst hinter dem Formular, ein eigenes Rust-Projekt (`docs/KONTAKT.md`) |
| `site/astro.config.mjs` | Adresse der Seite für lokale Builds, Bilder unverändert ausliefern, Zugriff auf Dateien außerhalb von `site/` |

Logo, App-Symbol und Bildschirmfoto liest die Seite aus `assets/` und `docs/images/`; es gibt keine Kopien unter `site/`.

## Lokal bauen

Node.js ab 22.23.4.

```sh
cd site
npm ci
npm run dev      # http://localhost:4321, lädt bei Änderungen neu
npm run build    # schreibt site/dist
npm run preview  # zeigt site/dist
```

Beim Bauen fragt die Seite GitHub nach dem neuesten Release, ohne Anmeldung (60 Anfragen je Stunde). Ohne Antwort baut sie trotzdem, meldet eine Warnung und verlinkt statt der Pakete die Release-Seite. In der CI (`CI` gesetzt) bricht der Build dann ab, damit keine Seite ohne Downloads online geht.

## Veröffentlichen

`.github/workflows/pages.yml` baut und veröffentlicht die Seite:

- bei jedem Push auf `main`, der `site/` (außer `site/contact-relay/`), Logo, Symbole, Bildschirmfotos, `Cargo.toml` oder den Workflow ändert;
- nachdem `publish.yml` für ein veröffentlichtes Release gelaufen ist, damit Version und Downloads stimmen. Ausgelöst über `workflow_run`, nicht über das Release selbst: Ein Release-Ereignis läuft auf dem Tag, und die Umgebung `github-pages` lässt nur `main` veröffentlichen;
- von Hand unter *Actions › Website › Run workflow*.

Pull Requests mit Änderungen an der Seite bauen sie nur, ohne zu veröffentlichen.

Die Adresse fragt der Workflow bei GitHub ab (`actions/configure-pages`) und gibt sie Astro mit `--site` und `--base`: ohne eigene Domain `https://rellit.github.io` mit Pfad `/strax`, mit Domain `https://strax-edit.dev` ohne Pfad. Links, Bilder und Schriften der Seite folgen dem Pfad. Wird die Domain eingetragen, genügt ein neuer Lauf; im Code ändert sich nichts.

## Einrichten

Die Schritte kann nur Tim erledigen; sie brauchen die Rechte am Repository und am Domain-Anbieter.

### Zuerst: `rellit.github.io/strax`

1. Im Repository unter *Settings › Pages › Build and deployment › Source* „GitHub Actions“ wählen. Einen Branch oder Ordner gibt es bei dieser Quelle nicht; was veröffentlicht wird, bestimmt der Workflow.
2. Den Workflow laufen lassen: Er startet bei einem Push auf `main`, der die Seite ändert, oder von Hand unter *Actions › Website › Run workflow*.

Läuft der Workflow auf `main`, bevor Pages eingeschaltet ist, scheitert er im Schritt „Pages address“; nach Schritt 1 genügt *Run workflow*.

### Später: `strax-edit.dev`

1. **Domain bestätigen** (empfohlen, verhindert, dass ein fremdes Repository die Domain übernimmt): in den eigenen Kontoeinstellungen unter *Settings › Pages* die Domain `strax-edit.dev` hinzufügen. GitHub nennt einen TXT-Eintrag; ihn beim Domain-Anbieter anlegen, *Verify* drücken und den Eintrag stehen lassen.
2. **DNS** beim Domain-Anbieter für `strax-edit.dev`:

   | Name | Typ | Wert |
   | --- | --- | --- |
   | `@` | A | `185.199.108.153`, `185.199.109.153`, `185.199.110.153`, `185.199.111.153` (vier Einträge) |
   | `@` | AAAA | `2606:50c0:8000::153`, `2606:50c0:8001::153`, `2606:50c0:8002::153`, `2606:50c0:8003::153` (vier Einträge) |
   | `www` | CNAME | `rellit.github.io` |

   Andere A-, AAAA- oder ALIAS-Einträge für `@` entfernen, sonst bekommt die Seite kein Zertifikat. Mit `www` leitet GitHub `www.strax-edit.dev` auf `strax-edit.dev` um. Adressen Stand 5. Dezember 2026, vor dem Eintragen mit der GitHub-Hilfe „Managing a custom domain for your GitHub Pages site“ vergleichen.
3. **Domain eintragen:** im Repository unter *Settings › Pages › Custom domain* `strax-edit.dev` eintragen und speichern. Eine Datei `CNAME` braucht es nicht; beim Veröffentlichen über einen Workflow ignoriert GitHub sie.
4. **Neu bauen:** *Actions › Website › Run workflow*. Danach verweisen Links, Bilder und Vorschau-Angaben der Seite auf `strax-edit.dev`.
5. **HTTPS:** sobald GitHub das Zertifikat ausgestellt hat (bis zu einem Tag nach dem DNS-Eintrag), *Enforce HTTPS* einschalten. `.dev` steht auf der HSTS-Preload-Liste der Browser: Bis das Zertifikat da ist, öffnet kein Browser die Seite, auch nicht über HTTP.

## Pflegen

- **Messwerte:** `site/src/data/measurements.ts` von Hand, zusammen mit einem neuen Bericht wie `docs/V01-REPORT.md`; Werte als Zahl, Beschreibung englisch und deutsch. Die Fußnote verweist auf `docs/measurements/results-linux-v01.md`.
- **Version und Downloads:** nichts zu tun. Die Seite nimmt die Dateien nach den Namen aus `docs/RELEASE.md` (`strax-<v>-windows-x86_64.msi`, `-macos-universal.dmg`, `-linux-x86_64.AppImage`). Wer die Namen ändert, ändert auch `site/src/data/release.ts`; fehlt eine Datei, führt ihre Zeile zur Release-Seite.
- **Installationshinweise:** ausführlich nur auf der Installationsseite, sonst ein Satz mit Link. Wann der winget- und der Windows-Hinweis wegfallen, steht in `docs/RELEASE.md`, „Ablauf eines Releases“.
- **Bildschirmfoto:** `docs/images/strax-light.png`, dasselbe wie im README.
- **Abhängigkeiten:** Versionen fest in `site/package.json`. Nach einer Aktualisierung die Lizenzen erneut prüfen (`docs/DEPENDENCIES.md`, Abschnitt „Website“). Bei einer neuen ALTCHA-Version prüfen, ob `altcha/lib` und `altcha/workers/pbkdf2` noch so heißen und ob das Protokoll zur Rust-Bibliothek `altcha` im Relay passt (`docs/KONTAKT.md`).
- **Texte:** Jede Änderung an einem Text in beiden Sprachen machen; sie stehen in derselben Datei nebeneinander. Eine neue Seite bekommt ihre Pfade in `site/src/data/language.ts` und je eine Datei unter `site/src/pages/` und `site/src/pages/de/`.
- **Rechtstexte:** Name und Anschrift nur in `site/src/data/maintainer.ts`. Ändert sich etwas an Hosting, Formular oder Server, die Datenschutzerklärung anpassen und ihr Datum („Stand“) neu setzen.

## Was nur Tim prüfen kann

- Die deutschen Texte: Ton, Wortwahl (etwa „Niemals“, „Messwerte“, „Frühe Phase“) und ob die Dateinamen `willkommen.md`, `messwerte.csv`, `niemals.txt` gefallen.
- Die Weiterleitung mit einem deutsch eingestellten Browser auf Windows, macOS und einem Telefon: Startseite und eine Nebenseite frisch öffnen (landet auf `/de/…`), „EN“ wählen, Browser schließen, wieder öffnen (bleibt englisch); in einem privaten Fenster dasselbe.
- Optik im echten Browser auf Windows, macOS und einem Telefon, besonders das überlappende Bildschirmfoto bei 1140 bis 1440 px Breite und die Markierung der Download-Zeile auf jedem System.
- Ob die Seite unter `rellit.github.io/strax` vollständig erscheint und später mit gültigem Zertifikat unter `strax-edit.dev` und `www.strax-edit.dev`.
- Ob Impressum und Datenschutzerklärung inhaltlich stimmen; sie sind nach bestem Wissen geschrieben, aber keine Rechtsberatung. Das Kontaktformular braucht das Relay auf dem Server von rellit.de (`docs/KONTAKT.md`), eingerichtet am 6. Dezember 2026.
