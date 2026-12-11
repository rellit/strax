# Strax – Konzept

*Schnell. Schlank. Nur ein Editor.*

Stand: 5. Dezember 2026 · Tim Haller

## Vision und Nicht-Ziele

Strax ist ein Texteditor, der beim Öffnen einer Datei sofort da ist, modern aussieht und auf Windows, macOS und Linux läuft. Er ist der Bildbetrachter unter den Editoren, kein Photoshop. Lizenz: MIT, kostenlos.

**Strax ist:**

- ein Werkzeug zum schnellen Ansehen und Bearbeiten einzelner Dateien und kleiner Ordner
- schlicht, ruhig und zeitgemäß in der Optik, mit wenigen sehr guten Themes und einem Menüband statt klassischer Menüleiste (Design: `docs/DESIGN.md`)
- erweiterbar durch schlanke, eng begrenzte Extensions (Hex-Ansicht, Git, SSH; Git und SSH sind seit dem 9. Dezember 2026 eingebaut und nutzen die Programme des Systems, siehe „Git und SSH ohne Extension“)

**Strax wird nie:**

- eine IDE: kein Debugger, keine Build-Systeme, keine Projekt-Konfiguration
- ein KI-Editor: keine Agenten, kein Chat, keine Code-Vervollständigung per KI
- ein Sprachserver-Host (LSP)
- eine Plattform mit Marktplatz, über die sich Strax in etwas anderes verwandeln lässt

Jede neue Funktion muss eine Frage bestehen: Macht sie den Start langsamer oder die Oberfläche voller? Wenn ja, gehört sie nicht in den Kern.

## Leistungsziele

Das Kernversprechen ist messbar: Doppelklick auf eine Datei, und nach unter 150 ms kann man tippen. Gemessen wird mit dem Workflow `Bench` auf Windows, macOS und Linux, von Hand gestartet (Methode: `docs/spike/MESSMETHODE.md`, Ergebnisse unter `docs/measurements/`). Automatisch prüft die CI nur die Programmgröße; Startzeiten schwanken auf geteilten CI-Rechnern zu stark für eine harte Grenze.

| Messgröße | Ziel | Gemessen auf |
| --- | --- | --- |
| Kaltstart bis Datei editierbar | unter 150 ms | aktueller Laptop, SSD, Datei 100 KB |
| Datei öffnen bei laufender Instanz | unter 50 ms | wie oben |
| Tastendruck bis Zeichen sichtbar | unter 8 ms (GPU), unter 16 ms (Software) | 60-Hz-Bildschirm |
| Arbeitsspeicher im Leerlauf | unter 60 MB | eine Datei offen |
| Datei mit 100 MB öffnen | unter 1 s bis zur ersten Ansicht | Log-Datei |
| Datei mit 1 GB | öffnet, scrollt flüssig, wird stufenweise geladen | Log-Datei |
| Programmgröße | unter 30 MB | Installer ohne Extensions |

### Sind die Ziele auf Windows und Linux erreichbar?

**Windows: erreichbar, wenn die Grafikschnittstelle schnell hochfährt; gemessen ist es noch nicht.** Der Engpass ist nicht Rust, sondern das Hochfahren der Grafikschnittstelle.

- In einem iced-Issue zur Startzeit unter Windows kostete allein das Anlegen der Vulkan-Instanz rund 500 bis 600 ms; mit DirectX 11 ging die Zeit vor allem ins Kompilieren der Shader ([iced #615](https://github.com/iced-rs/iced/issues/615)). Der Bericht ist älter, zeigt aber das Muster. Folge: Unter Windows nie Vulkan, sondern DirectX 12. `auto` versucht dort zuerst DirectX 12 und fällt auf Software zurück; ob die GPU schnell genug startet, zeigt erst die Messung (`docs/SPIKE-REPORT.md`, „Prüfanleitung für Tim“, Abschnitt A).
- Windows Defender prüft neue, unsignierte Programme beim ersten Start, und SmartScreen zeigt eine Warnung. Abhilfe ist Code-Signierung; für Open-Source-Projekte gibt es kostenlose Angebote, die vor Version 1.0 zu prüfen sind.
- Der warme Start über die laufende Instanz (unter 50 ms) ist unkritisch, weil nur ein Dateipfad übergeben wird.

**Linux: Die 150 ms gelten für native Pakete.** Ein Rust-Programm braucht kaum Systembibliotheken (libc, X11/Wayland, Fontconfig), native Pakete sind deshalb einfach zu bauen. Container-Formate kosten bei jedem Start zusätzlich Zeit:

| Format | Was beim Start zusätzlich passiert | Für Strax |
| --- | --- | --- |
| Nativ (tar.gz, .deb, .rpm, AUR) | nichts | Hauptweg, Leistungsziele gelten hier |
| AppImage | Abbild wird per FUSE eingehängt und beim Lesen entpackt; braucht FUSE auf dem System ([Vergleich](https://botmonster.com/self-hosting/flatpak-vs-snap-vs-appimage-definitive-linux-packaging-comparison/)) | angeboten als portable Variante, Aufschlag messen und dokumentieren |
| Flatpak | Sandbox wird bei jedem Aufruf aufgebaut, auch wenn nur ein Pfad an die laufende Instanz geht; Dateizugriff außerhalb der Freigaben nur über Portale | angeboten, mit Hinweis auf langsameren Start |
| Snap | Abbild wird eingehängt, gilt als langsamstes der drei Formate ([Analyse](https://users.aalto.fi/~ltuuri/apu/flatpak/)) | nicht anbieten |

## Rendering: CPU oder GPU, und wann wofür

Strax bekommt zwei Wege, Pixel auf den Bildschirm zu bringen, und wählt beim Start automatisch; welcher Weg wo gewählt wird, steht unter „Der versteckte Preis der GPU“. Beide Wege zeichnen exakt dasselbe Bild.

### Was „Rendering“ hier bedeutet

Ein Editor muss bei jeder Änderung ein Bild erzeugen: Hintergrund, Text, Cursor, Markierung, Zeilennummern. Bei 60 Bildern pro Sekunde bleiben dafür knapp 16 ms pro Bild, bei 120 Hz nur 8 ms. Die Frage ist, wer dieses Bild rechnet.

- **CPU-Rendering (Software):** Der Prozessor berechnet jeden Pixel selbst und schickt das fertige Bild an das Fenster. Funktioniert überall, braucht keinen Grafiktreiber und startet ohne Wartezeit.
- **GPU-Rendering:** Die Grafikkarte zeichnet. Strax schickt ihr nur Anweisungen wie „zeichne Buchstabe A an Position x, y“. Die GPU ist für viele gleichartige Aufgaben gebaut und schafft das in Bruchteilen einer Millisekunde.

### Der Trick mit dem Glyphen-Atlas

Jeder Buchstabe wird nur einmal gerendert und in einer Art Stempelkasten auf der Grafikkarte abgelegt, dem Glyphen-Atlas. Danach ist Text nur noch „Stempel X an Position Y“. So sind Scrollen und Tippen auf der GPU fast kostenlos, auch bei 4K und 120 Hz.

### Wann welcher Weg sinnvoll ist

| Situation | Besser | Warum |
| --- | --- | --- |
| Normaler Laptop oder PC, Full HD, 60 Hz | beides gut | Text ist für eine moderne CPU leichte Arbeit |
| 4K- oder 5K-Bildschirm, 120 Hz und mehr | GPU | viermal mehr Pixel, halbe Zeit pro Bild |
| Weiches Scrollen, Animationen, Minimap | GPU | viele Bilder pro Sekunde ohne CPU-Last |
| Sehr große Dateien, schnelles Scrollen | GPU | viele Glyphen pro Bild |
| Virtuelle Maschine, Remote Desktop (RDP, VNC) | Software | dort gibt es meist keine echte GPU (nächster Abschnitt) |
| Alte oder kaputte Grafiktreiber | Software | GPU-Start schlägt fehl oder flackert |
| Akkubetrieb, Datei nur kurz ansehen | Software | GPU muss nicht hochfahren |

### Der versteckte Preis der GPU: Startzeit

Bevor die GPU zeichnen kann, muss Strax den Treiber ansprechen und Shader (kleine Grafikprogramme) laden. Geplant war deshalb, das erste Bild per CPU zu zeichnen und die GPU im Hintergrund hochfahren und übernehmen zu lassen.

Der Spike hat das unter Linux gemessen (`docs/SPIKE-REPORT.md`): Vulkan kostet am Start warm rund 45 ms und kalt rund 80 ms mehr als Software, dazu dauerhaft rund 58 MB Speicher. Eine Übergabe von CPU zu GPU während des Laufs kann iced nicht. Deshalb gibt es keine Übergabe: `auto` wählt beim Start einen Renderer, unter Linux Software, unter Windows und macOS zuerst DirectX 12 bzw. Metal mit Software als Rückfall. Für Windows und macOS entscheidet die noch ausstehende Messung.

### Einstellung für den Nutzer

`renderer: auto | gpu | software` – Standard ist `auto`. Wer in einer VM arbeitet oder Probleme hat, stellt fest auf `software`.

## Remote und virtuelle Maschinen

Strax soll auch in VMs und über Remote Desktop schnell sein. Das löst der Software-Renderer plus ein sparsamer Zeichenmodus, nicht die GPU. Mit „Remote“ sind zwei verschiedene Dinge gemeint, die getrennt gelöst werden.

### Fall 1: Strax läuft in einer VM oder wird per Remote Desktop bedient

**Das Problem:** Eine VM (VirtualBox, Hyper-V, VMware, Cloud-Server) hat meist keine echte Grafikkarte. Das Betriebssystem täuscht dann eine GPU vor, die in Wahrheit auf der CPU rechnet (unter Linux „llvmpipe“, unter Windows „WARP“). Ein GPU-Editor läuft dort langsamer als ein reiner Software-Editor, weil er für eine Grafikkarte optimiert ist, die es nicht gibt. Bei Remote Desktop (RDP, VNC) kommt hinzu: Jedes geänderte Pixel muss übers Netz.

**Die Lösung in Strax:**

- **Erkennung:** Beim Start prüft Strax, ob die GPU echt oder emuliert ist, und ob die Sitzung remote läuft. Dann wählt `auto` den Software-Renderer.
- **Nur zeichnen, was sich ändert (Damage Tracking):** Tippt man ein Zeichen, wird nur diese Zeile neu gezeichnet und übertragen, nicht das ganze Fenster. Das spart in VMs CPU und bei Remote Desktop Bandbreite.
- **Remote-Modus:** keine Animationen, kein weiches Scrollen, kein Cursor-Blinken. Jede Animation erzeugt sonst einen Strom von Bildern übers Netz.

### Fall 2: Dateien auf einem anderen Rechner bearbeiten

Strax läuft lokal, die Datei liegt auf einem Server. Dafür gibt es zwei Ansätze:

| Ansatz | So funktioniert es | Für Strax |
| --- | --- | --- |
| Datei über SSH holen (SFTP) | Strax lädt die Datei über SSH, man bearbeitet sie lokal, Speichern schreibt sie zurück | **ja**, optional (gebaut mit M22 über das `sftp` des Systems statt als Extension) |
| Server-Agent wie bei VS Code oder Zed | Ein Programm auf dem Server führt Suche, Git und Sprachserver aus | **nein**, das ist IDE-Gebiet |

Die SSH-Extension nutzt die vorhandene SSH-Konfiguration des Nutzers (`~/.ssh/config`, Schlüssel, Agent). Bedienung: `strax ssh://server/etc/nginx/nginx.conf` oder „Datei öffnen“ mit einem SSH-Pfad. Optional kommt ein entfernter Dateibaum dazu, mehr nicht.

Stand 9. Dezember 2026 (M22): gebaut ohne Extension, mit dem `sftp` von OpenSSH, das die Konfiguration des Nutzers ganz liest. Geöffnet wird auf der Befehlszeile, in Schnell öffnen und über Menü › „Open from server …“; einen entfernten Dateibaum gibt es nicht. Gestaltung: `docs/DESIGN.md`, „Dateien auf einem Server“.

WSL unter Windows braucht nichts Besonderes: Pfade wie `\\wsl$\Ubuntu\home\...` sind normale Dateipfade.

### Warum „optional“ hier wirklich optional bedeutet

Die SSH-Funktion ist eine Extension, die erst geladen wird, wenn man einen SSH-Pfad öffnet. Wer sie nie nutzt, zahlt weder Startzeit noch Speicher dafür.

Das gilt auch ohne Extension (M22): Strax sucht `sftp` erst, wenn jemand eine Datei vom Server öffnet, und vor dem ersten Bild entsteht keine Verbindung. Git und SSH zusammen machen das Programm um 101 152 Bytes größer und bringen keine Abhängigkeit mit (`docs/DEPENDENCIES.md`, „Git und SSH“).

## Technik-Stack

Strax wird in Rust geschrieben, mit iced als Oberfläche, weil iced beide Renderer (GPU und Software) schon mitbringt. Der Editor-Bereich selbst ist ein eigenes, hochoptimiertes Widget.

| Baustein | Wahl | Begründung |
| --- | --- | --- |
| Sprache | Rust | nativ, kein Laufzeitsystem, kein Garbage Collector, Start in Millisekunden |
| Fenster und Eingabe | winit (über iced) | Standard für Windows, macOS, Linux (X11 und Wayland) |
| Oberfläche | iced | GPU-Renderer (wgpu) und Software-Renderer (tiny-skia) mit Umschaltung eingebaut |
| GPU-Schnittstelle | wgpu | spricht Vulkan, Metal, DirectX 12 und OpenGL, je nach System |
| Textlayout und Fonts | cosmic-text | Schriftauswahl, Fallback für Emoji und asiatische Zeichen, Rechts-nach-links |
| Textspeicher | ropey (Rope) | Einfügen und Löschen auch in riesigen Dateien ohne Kopieren |
| Große Dateien | memmap2 | Datei wird eingeblendet statt komplett geladen |
| Syntaxhervorhebung | tree-sitter | schnell, inkrementell, Grammatiken für über 100 Sprachen |
| Suche | regex + grep-searcher (aus ripgrep) | Suchen im Ordner so schnell wie ripgrep |
| Encodings | encoding_rs | UTF-8, UTF-16, Windows-1252 usw., stammt aus Firefox |
| Zeichensatz-Erkennung | chardetng | errät den wahrscheinlichsten Zeichensatz ohne BOM, stammt aus Firefox, passt zu encoding_rs |
| Dateivergleich (Diff) | eigene Implementierung (Myers) | gute fertige Crates nur unter Apache-2.0, siehe Lizenzen |
| Einstellungen und Themes | toml + serde | eine lesbare Textdatei |
| Konfigordner finden | etcetera | statt `dirs`, das indirekt MPL-2.0 mitbringt |
| Dateiänderungen beobachten | notify | erkennt, wenn eine offene Datei von außen geändert wird |
| Git (Extension) | gix | reines Rust, kein externes git nötig; **gebaut mit dem `git` des Systems** (M21, siehe „Git und SSH ohne Extension“) |
| SSH (Extension) | russh | reines Rust, SFTP-Unterstützung; **gebaut mit dem `sftp` von OpenSSH** (M22) |
| Extensions | WebAssembly (Laufzeit offen: wasmtime oder wasmi) | abgeschottet, plattformunabhängig |

### Warum nicht Java, Electron oder Zeds GPUI

- **Java/JavaFX:** Die JVM braucht allein 200 bis 500 ms zum Start. GraalVM Native Image hilft, macht aber das Bauen für drei Plattformen mühsam.
- **Electron oder Tauri:** Ein Webbrowser im Hintergrund kostet Startzeit und Speicher, genau das, was Strax vermeiden will.
- **GPUI (Zeds Unterbau):** sehr schnell, aber ohne Software-Fallback und eng an Zed gekoppelt. Für VMs und Remote ungeeignet.

### Risiko

iced ist noch nicht in Version 1.0, die Schnittstellen ändern sich gelegentlich. Abhilfe: Der Editor-Kern kennt iced nicht (siehe Architektur). Müsste man wechseln, betrifft das nur die Oberflächenschicht.

### Lizenzen der Abhängigkeiten

Strax selbst steht unter MIT, ohne Ausnahme. Die Abhängigkeiten stehen nicht alle unter MIT. Geprüft am 3. Dezember 2026 über crates.io und mit `cargo metadata` für den geplanten Phase-1-Stack (iced 0.14, ropey, memmap2, encoding_rs, chardetng, regex, notify, tree-sitter mit HTML/XML, toml, serde, etcetera) auf Windows, macOS und Linux:

- **289 Crates** landen im Programm. **259** davon stehen unter MIT oder lassen MIT als Wahl zu (`MIT OR Apache-2.0`).
- **30** lassen MIT nicht zu. Alle sind freizügig (permissive), **keine** ist Copyleft (kein GPL, LGPL, AGPL, MPL).

Die wichtigsten Abweichungen:

| Crate | Lizenz | Woher | Ersetzbar? |
| --- | --- | --- | --- |
| winit | Apache-2.0 | Fenster und Eingabe, fest in iced | nein, ohne iced aufzugeben |
| tiny-skia | BSD-3-Clause | Software-Renderer von iced | nein, ohne Software-Renderer aufzugeben |
| encoding_rs | (MIT oder Apache-2.0) und BSD-3-Clause (Datentabellen) | Zeichensätze | praktisch nein, es gibt keine gleichwertige Alternative |
| notify | CC0-1.0 (gemeinfrei) | Dateibeobachtung | unnötig, CC0 ist freier als MIT |
| unicode-linebreak, ab_glyph, owned_ttf_parser, mundy, clipboard_* u. a. | Apache-2.0 | Textumbruch, Schriften, Systemthema, Zwischenablage (über iced) | nein, ohne iced aufzugeben |
| foldhash, slotmap, clipboard-win, xxhash-rust, inotify, libloading u. a. | Zlib, BSL-1.0, ISC, BSD-2-Clause | Hilfscrates über iced und notify | nein, ohne iced aufzugeben |

Später dazu kommen: russh für die SSH-Extension (Apache-2.0), wasmtime falls statt wasmi (Apache-2.0 mit LLVM-Ausnahme). Stand 9. Dezember 2026: wasmtime ist gekommen (Grammatiken, Extensions), russh nicht; SSH nutzt das `sftp` des Systems, das nicht ins Programm gelinkt wird. Diff-Bibliotheken wie imara-diff und similar stehen nur unter Apache-2.0, deshalb ist der Diff im Konzept eine eigene Implementierung. Liefert Strax eine Schrift mit, steht diese praktisch immer unter der SIL Open Font License (JetBrains Mono, Fira Code, Cascadia Code, Source Code Pro).

**Was das bedeutet:** „Jede Abhängigkeit nur MIT“ ist mit iced (und mit jedem anderen Rust-GUI-Stack, der auf winit aufbaut) nicht erreichbar. Erreichbar ist: **Strax steht vollständig unter MIT, alle Abhängigkeiten sind freizügig, nichts ist Copyleft.** Das ist das übliche Modell großer MIT-Projekte in Rust. Wer Strax weitergibt oder verändert, muss nur die MIT-Bedingungen von Strax einhalten. Die einzige Pflicht für uns: Die Lizenztexte der Abhängigkeiten liegen jedem Release bei.

**Entscheidung (3. Dezember 2026):**

- Erlaubte Lizenzen für Abhängigkeiten: MIT, Apache-2.0 (auch mit LLVM-Ausnahme), BSD-2-Clause, BSD-3-Clause, ISC, Zlib, BSL-1.0, Unicode-3.0, CC0-1.0, Unlicense; für eine mitgelieferte Schrift OFL-1.1.
- Verboten: alles mit Copyleft (GPL, LGPL, AGPL, MPL, EUPL, CDDL) und alles ohne Lizenzangabe.
- Bei Wahlmöglichkeit wird MIT gewählt.
- Durchgesetzt mit `cargo-deny` in der CI: Eine neue Abhängigkeit mit nicht erlaubter Lizenz lässt den Build fehlschlagen.
- `cargo-about` erzeugt beim Release `THIRD-PARTY-LICENSES.html`, die dem Programm beiliegt.

## Architektur

Strax besteht aus vier Schichten mit klaren Grenzen. Der Editor-Kern ist reines Rust ohne Oberfläche und ohne Grafik. Er lässt sich deshalb einzeln testen und überlebt auch einen Wechsel des UI-Frameworks.

```
Der Editor-Kern kennt weder Oberfläche noch Grafikkarte

┌──────────────────────────────────────────────────────────────────────┐
│ Oberfläche (iced)                                                    │
│ Fenster, Menüband, Tabs, Dateibaum, Editor-Widget, Themes, Eingabe   │
└──────────────┬──────────────────────────┬────────────────────────────┘
               │ zeichnen                 │ Befehle, sichtbarer Text
               ▼                          ▼
┌──────────────────────┐   ┌──────────────────────────┐     ┌───────────────────────────┐
│ Renderer             │   │ Editor-Kern              │ API │ Extension-Host            │
│ auto-Wahl beim Start │   │ Textspeicher (ropey)     │◄───►│ WebAssembly, abgeschottet │
│ GPU: wgpu            │   │ Undo/Redo, Mehrfachcursor│     │ lädt erst bei Bedarf      │
│ Software: tiny-skia  │   │ Syntax (tree-sitter)     │     │ Git · Hex · SSH           │
│ zeichnet nur         │   │ Suche, Encodings         │     │ nur über enge API         │
│ Änderungen           │   │ Eingaberegeln, Diff      │     │                           │
└──────────────────────┘   └────────────┬─────────────┘     └─────────────┬─────────────┘
                                        │ Dateien                         │ Dateien, Netzwerk
                                        ▼                                 ▼
┌──────────────────────────────────────────────────────────────────────────────────────┐
│ Plattform                                                                            │
│ Dateisystem, große Dateien (memmap), Datei-Beobachtung, Single-Instance, Einstellungen│
└──────────────────────────────────────────────────────────────────────────────────────┘
```

Die Oberfläche fragt den Kern nur nach dem sichtbaren Ausschnitt; eine 1-GB-Datei kostet beim Zeichnen also so viel wie eine kleine.

### Schneller Start durch Single-Instance

Läuft Strax schon, schickt ein zweiter Aufruf (Doppelklick im Explorer, `strax datei.txt` im Terminal) nur den Dateipfad an die laufende Instanz und beendet sich sofort. Die Datei erscheint dann in unter 50 ms, weil nichts neu gestartet werden muss.

### Harte Grenzen für Extensions

Extensions dürfen:

- ein Seitenpanel anlegen (Git-Status, Dateibaum aus der Ferne)
- Markierungen am Zeilenrand setzen (geänderte Zeilen)
- eine alternative Ansicht einer Datei liefern (Hex)
- eine neue Dateiquelle anmelden (`ssh://`)

Extensions dürfen nicht:

- beim Start laufen, solange niemand sie braucht
- das Tippen blockieren: alles läuft im Hintergrund, mit Zeitlimit
- selbst zeichnen oder die Oberfläche umbauen
- auf das Netzwerk oder Dateien zugreifen, ohne dass der Nutzer es einmal erlaubt hat

Diese Liste ist die Schutzmauer gegen das „Millionen Plugins machen eine IDE daraus“-Problem.

### Warum WebAssembly für Extensions

WebAssembly (kurz Wasm) ist ein kompaktes Programmformat, ursprünglich für Webbrowser entwickelt, inzwischen auch außerhalb verbreitet. Eine Extension wird einmal in eine `.wasm`-Datei übersetzt und läuft dann in einer abgeschotteten Laufzeitumgebung innerhalb von Strax. Zed nutzt denselben Ansatz für seine Extensions.

- **Eine Datei für alle Systeme:** Native Plugins müsste man für Windows, macOS und Linux, jeweils für x86 und ARM, getrennt bauen, also sechs Varianten. Eine `.wasm`-Datei läuft überall.
- **Abschottung:** Eine Extension sieht nur, was Strax ihr ausdrücklich gibt. Dateien und Netzwerk gibt es nur nach Freigabe durch den Nutzer. Ein fehlerhaftes oder bösartiges Plugin kann den Rechner nicht durchsuchen.
- **Absturzsicher:** Hängt oder stürzt eine Extension ab, beendet Strax nur sie. Editor und ungespeicherter Text bleiben unberührt. Ein Rechenbudget pro Aufruf verhindert, dass eine Extension das Tippen blockiert.
- **Grenzen sind technisch erzwungen:** Was nicht in der Schnittstelle steht, kann eine Extension nicht tun. Das ist der wirksamste Schutz gegen das Wuchern zur IDE.
- **Freie Sprachwahl:** Extensions lassen sich in Rust, C, Zig oder Go schreiben.

**Der Preis:** Wasm-Code läuft etwas langsamer als nativer Code, und die Laufzeitumgebung vergrößert das Programm. Zwei Kandidaten:

| Laufzeit | Arbeitsweise | Stärke | Schwäche |
| --- | --- | --- | --- |
| wasmi | Interpreter | klein, Extension startet sofort | rechenintensive Aufgaben langsamer |
| wasmtime | übersetzt in Maschinencode | nahezu native Geschwindigkeit | deutlich größer, erstes Laden dauert länger |

Für Git, Hex und SSH reicht vermutlich wasmi, weil die schwere Arbeit (Dateien lesen, Netzwerk) Strax selbst über die Schnittstelle erledigt. Seit v0.1 ist allerdings wasmtime für die Syntax-Grammatiken ohnehin im Programm; wasmi wäre eine zweite Laufzeit. Entschieden wird mit der Extension-API in Phase 2.

Entschieden am 5. Dezember 2026 (M18): wasmtime mit dem Übersetzer Winch, dieselbe Laufzeit wie für die Grammatiken, mit eigener Engine, Rechenbudget (Fuel) und Speichergrenze.

### Git und SSH ohne Extension

Entschieden am 9. Dezember 2026 mit M21 und M22 (Begründung in `GOAL.md`): Git und SSH sind keine Wasm-Extensions geworden, sondern Teil der App, die das `git` und das `sftp` des Systems als eigene Prozesse startet.

- **Warum nicht als Extension:** Beide brauchen, was eine Extension nicht darf und nicht kann: Prozesse, das Repository auf der Platte, das Netz. Der Host hätte die Arbeit ohnehin selbst tun müssen; dieselbe Abwägung wie beim Terminal (M17).
- **Warum nicht gix und russh:** Beide hätten mehrere MB und viele Crates ins Programm gebracht. russh versteht nur einen Teil von `~/.ssh/config` (ProxyJump, Match, Include, Zertifikate, FIDO-Schlüssel) und brächte eigene Kryptografie, deren Sicherheitsupdates Strax ausliefern müsste. Die Programme des Systems kosten null Bytes, lesen die Konfiguration des Nutzers ganz und werden mit dem System aktualisiert.
- **Preis:** `git` bzw. OpenSSH müssen installiert sein. Ohne `git` fehlen die Git-Funktionen still; ohne `sftp` sagt der Tab, dass es fehlt. Unter Windows ist OpenSSH seit Windows 10 1809 meist dabei, Git for Windows nicht.
- **Die Grenzen bleiben:** Vor dem ersten Bild startet kein Prozess und entsteht keine Verbindung; Strax liest nur, was es zeigt, und schreibt nur die Datei, die gespeichert wird. Git bleibt beim Ansehen: kein Commit, kein Zweig, kein Push (Nicht-Ziel IDE).

**Verworfene Alternativen:** Native Plugins (DLL, .so) sind schnell, aber ungeschützt und sechsfach zu bauen. Eine Skriptsprache wie Lua ist klein, legt aber alle Extensions auf eine Sprache fest und bietet weniger Abschottung.

## Must-have-Funktionen für Version 0.1

Diese Funktionen gehören fest in Version 0.1, den ersten Prototyp, mit dem man täglich arbeitet. Der Spike (Phase 0) baut sie nicht, legt den Kern aber so an, dass keine davon einen Umbau erzwingt (siehe „Vorkehrungen im Spike“ am Ende dieses Abschnitts).

Keine dieser Funktionen kostet Startzeit: Was rechnet, läuft erst bei Bedarf, nur über den sichtbaren Ausschnitt oder im Hintergrund. Keine braucht einen Sprachserver; Kontextwissen über das Format kommt aus tree-sitter.

| Funktion | Sichtbar in der Oberfläche | Kosten beim Start |
| --- | --- | --- |
| Unsichtbare Zeichen anzeigen | Symbole im Text, Umschalter | keine |
| Zeilenenden anzeigen und umwandeln | Statusleiste, Kürzel am Zeilenende | keine |
| Zeichensatz erkennen, anzeigen, umwandeln | Statusleiste | nur bei Dateien ohne BOM, die kein gültiges UTF-8 sind |
| Zwei Dateien vergleichen | eigener Vergleichs-Tab | keine, Berechnung im Hintergrund |
| Tabs | Tableiste oben oder Tab-Spalte links/rechts | keine, nur der aktive Tab wird geladen |
| Schrift-Zoom | Statusleiste (nur wenn nicht 100 %) | keine |
| Themes (Farben, Schriften, Cursor) | – | eingebaute keine; eigene Schrift wird gemessen |
| Mehrfachcursor, Kopieren und Einfügen wie VS Code | Statusleiste („3 Auswahlen“) | keine |
| Automatisches Schließen von Klammern, Anführungszeichen und Tags | – | keine |

### Statusleiste

Mehrere Funktionen zeigen ihren Zustand in einer schlanken Statusleiste am unteren Rand. Sie ist neben Menüband und Tableiste die einzige feste Leiste; Maße und Farben stehen in `docs/DESIGN.md`. Links steht der Dateiname, rechts von links nach rechts:

`Zeile 12, Spalte 8` (bei Mehrfachauswahl: `3 Auswahlen`) · Sprache · Einrückung (`Leerzeichen: 4` oder `Tabs`) · Zeichensatz · Zeilenende · Zoom (nur wenn nicht 100 %)

Jedes Feld ist klickbar und öffnet die passende Auswahl (Sprache wählen, Zeichensatz, Zeilenende umwandeln, Zoom zurücksetzen).

### Unsichtbare Zeichen anzeigen

**Umschalter** per Tastenkürzel und Einstellung `show_invisibles = none | selection | trailing | all`, Standard `selection` (nur innerhalb einer Markierung, wie VS Code). Darstellung gedimmt in der Theme-Farbe `invisibles`:

| Zeichen | Darstellung |
| --- | --- |
| Leerzeichen | `·` |
| Tab | `→` über die ganze Tab-Breite |
| Geschütztes Leerzeichen (U+00A0) und andere Sonder-Leerzeichen | `·` in Warnfarbe, Tooltip mit Name |
| Zeilenende | kleines Kürzel `LF`, `CRLF` oder `CR` am Zeilenende, so fallen gemischte Zeilenenden sofort auf |

**Immer sichtbar**, unabhängig vom Umschalter, weil diese Zeichen sonst unbemerkt Ärger machen:

- Steuerzeichen (U+0000–U+001F außer Tab, LF, CR; U+007F; U+0080–U+009F) als Kästchen mit Kürzel: `NUL`, `ESC`, `BEL`, `FF` …
- Unsichtbare Unicode-Zeichen: Nullbreite-Zeichen (U+200B–U+200D, U+2060), BOM mitten im Text (U+FEFF), weiches Trennzeichen (U+00AD) und Bidi-Steuerzeichen (U+202A–U+202E, U+2066–U+2069, Stichwort „Trojan Source“) als schmales Kästchen; Tooltip mit Name und Codepunkt.
- Unicode-Zeilentrenner (U+0085, U+2028, U+2029) und Seitenvorschub (U+000C) sind in Strax **keine** Zeilenumbrüche, sondern erscheinen als Kästchen. Zeilenumbrüche sind nur LF, CR und CRLF, wie in VS Code und Notepad++.

Die Markierungen sind reine Darstellung: Cursorbewegung behandelt jedes Kästchen als ein Zeichen, Kopieren liefert die Originalzeichen. Gezeichnet wird nur im sichtbaren Ausschnitt, im selben Durchgang wie der Text.

Kriterien:

- [ ] Eine Testdatei mit Tab, Leerzeichen, U+00A0, NUL, ESC, U+200B und U+202E zeigt jede Sorte mit eigenem Symbol; Kopieren liefert die Originalbytes.
- [ ] Eine Zeile mit U+2028 bleibt eine Zeile.
- [ ] Mit `all` bleibt das Scrollen in der 100-MB-Datei im Bildzeit-Ziel (unter 16 ms im Software-Renderer).

### Zeilenenden anzeigen und umwandeln

- **Anzeige** in der Statusleiste: `LF`, `CRLF`, `CR` oder `Gemischt`. Bei „Gemischt“ nennt der Tooltip die Anzahl je Sorte, etwa „LF 1204 · CRLF 3“.
- **Umwandeln** per Klick: „In LF / CRLF / CR umwandeln“. Bei gemischten Dateien zusätzlich „Zur ersten abweichenden Zeile“. Die Umwandlung ist ein einziger Undo-Schritt und markiert die Datei als geändert.
- **Neue Zeilen** (Enter) bekommen das vorherrschende Zeilenende der Datei. Neue Dateien bekommen `default_eol` aus den Einstellungen (Standard `auto`: CRLF unter Windows, sonst LF).
- **Einfügen:** Eingefügter Text wird an das Zeilenende des Dokuments angepasst (wie VS Code).
- **Nichts still verändern:** Gemischte Zeilenenden bleiben beim Speichern unverändert, solange niemand umwandelt (Spike-Kriterium Z2).

Kriterien:

- [ ] Eine Datei mit LF und CRLF zeigt „Gemischt“, der Tooltip nennt die richtigen Zahlen.
- [ ] Umwandeln CRLF → LF → CRLF ergibt die Originalbytes; ein Undo stellt den Zustand vor der Umwandlung her.
- [ ] Einfügen von CRLF-Text in eine LF-Datei erzeugt nur LF.
- [ ] Die Umwandlung der 100-MB-Datei dauert unter 1 s.

### Zeichensatz erkennen, anzeigen, umwandeln

**Erkennung** in dieser Reihenfolge, jeweils mit gespeicherter Herkunft:

1. BOM (UTF-8, UTF-16 LE/BE) → sicher
2. Gültiges UTF-8 (reines ASCII zählt dazu) → sicher
3. UTF-16 ohne BOM, erkennbar am Muster der Null-Bytes → wahrscheinlich
4. Sonst Heuristik mit chardetng (die Zeichensatzerkennung von Firefox, passt zu encoding_rs), höchstens über das erste MB → wahrscheinlich

**Anzeige** in der Statusleiste: Name des Zeichensatzes, etwa `UTF-8`, `UTF-8 mit BOM`, `UTF-16 LE`. Ein geratenes Ergebnis ist gekennzeichnet (`Windows-1252 ?`), der Tooltip sagt: „Anhand des Inhalts geraten. Falsch? Mit anderem Zeichensatz neu öffnen.“

**Zwei getrennte Aktionen** per Klick, wie in VS Code, weil sie Verschiedenes tun:

- **Neu öffnen mit …** liest dieselben Bytes mit einem anderen Zeichensatz. Für den Fall, dass die Erkennung falsch lag. Die Datei auf der Platte bleibt unverändert; bei ungespeicherten Änderungen fragt Strax nach.
- **Speichern mit …** wandelt den Text in einen anderen Zeichensatz um, etwa Windows-1252 → UTF-8. Die Datei gilt als geändert, Undo ist möglich.

Die Liste zeigt zuletzt benutzte Zeichensätze oben, darunter alle, die encoding_rs kennt (WHATWG-Encoding-Standard), plus UTF-8 mit BOM und UTF-16 LE/BE.

**Datenverlust verhindern:**

- Passt ein Zeichen nicht in den Ziel-Zeichensatz (etwa „✓“ nach Windows-1252), bricht Strax die Umwandlung ab und zeigt die erste betroffene Stelle. Nichts wird still ersetzt.
- Enthält eine Datei Bytes, die im gewählten Zeichensatz ungültig sind, erscheinen sie als `�`, und eine Hinweisleiste warnt. Speichern verlangt dann eine Bestätigung, weil die Originalbytes verloren gingen.

Umsetzungshinweise (Fallen in encoding_rs):

- encoding_rs ersetzt nicht darstellbare Zeichen beim Kodieren still durch HTML-Zeichenreferenzen (`&#10003;`). Das Rückgabe-Flag für nicht darstellbare Zeichen muss geprüft werden.
- encoding_rs kodiert nicht nach UTF-16 (es gibt dann UTF-8 aus). UTF-16 schreibt Strax selbst, das sind wenige Zeilen.
- Die Binärdatei-Erkennung über Null-Bytes darf UTF-16 ohne BOM nicht als binär einstufen.

Kriterien:

- [ ] Testdateien in UTF-8, UTF-8 mit BOM, UTF-16 LE/BE mit BOM, UTF-16 LE ohne BOM, Windows-1252 (deutscher Text), Windows-1251 (russischer Text) und Shift_JIS (japanischer Text) werden richtig erkannt; „geraten“ erscheint nur bei den letzten vier.
- [ ] „Neu öffnen mit UTF-8“ und zurück mit Windows-1252 ergibt den Ausgangszustand; die Datei auf der Platte bleibt bytegleich.
- [ ] „Speichern mit UTF-16 LE“ erzeugt korrekte Bytes inklusive BOM (Vergleich mit Referenzdatei).
- [ ] Umwandeln von „✓“ nach Windows-1252 wird mit Zeile und Spalte abgelehnt, nichts wird geschrieben.

### Zwei Dateien vergleichen

**Aufruf:**

- `strax --diff a.txt b.txt`
- Befehl „Vergleichen mit …“ (Datei wählen)
- Tab-Kontextmenü „Mit aktivem Tab vergleichen“
- „Mit gespeicherter Fassung vergleichen“ (ungespeicherte Änderungen gegen die Platte)
- „Mit Zwischenablage vergleichen“

**Ansicht:**

- Nebeneinander in einem eigenen Vergleichs-Tab, mit synchronem Scrollen.
- Hinzugefügte, entfernte und geänderte Zeilen farbig; in geänderten Zeilen sind die geänderten Wörter und Zeichen zusätzlich hervorgehoben.
- Fehlende Zeilen erscheinen als Platzhalter, damit beide Seiten auf gleicher Höhe bleiben.
- Übersichtsleiste am rechten Rand mit allen Änderungen; F7 / Umschalt+F7 springt zur nächsten / vorherigen.
- Beide Seiten sind editierbar; der Vergleich aktualisiert sich beim Tippen (im Hintergrund, entprellt).
- Ein Pfeil am Rand übernimmt einen Block von einer Seite auf die andere.

**Optionen:** Leerraum ignorieren (am Zeilenende / überall), Groß- und Kleinschreibung ignorieren.

**Zeilenenden und Zeichensatz** werden nicht als Textunterschied gezählt. Verglichen wird der dekodierte Text; unterscheiden sich die Dateien in Zeilenenden oder Zeichensatz, sagt das eine Hinweiszeile („links CRLF, rechts LF“). Sonst wäre bei LF gegen CRLF jede Zeile „geändert“.

**Algorithmus:** Myers-Diff auf Zeilen, gleiche Anfangs- und Endzeilen vorher abgeschnitten, Zeilen als Hashwerte verglichen. Geänderte Zeilen bekommen einen zweiten Durchgang auf Wort- und Zeichenebene. Eigene Implementierung in `strax-core` (geschätzt 300 Zeilen, testgetrieben), weil die guten Diff-Bibliotheken (imara-diff, similar) nur unter Apache-2.0 stehen (siehe Lizenzen). Läuft in einem Hintergrund-Thread, ist abbrechbar und hat ein Zeitlimit, nach dem eine gröbere Darstellung kommt.

Die Git-Extension (Phase 2) nutzt dieselbe Ansicht für „Diff einer Datei“. Gebaut mit M21 als Ansicht › Vergleichen › „Compare with last commit“.

Kriterien:

- [ ] `strax --diff` zweier 100-KB-Dateien mit 50 Änderungen: erstes Bild so schnell wie ein normaler Start, Unterschiede spätestens 50 ms danach.
- [ ] Zwei 10-MB-Logdateien mit 1000 Änderungen: Ergebnis in unter 1 s, die Oberfläche bleibt währenddessen bedienbar.
- [ ] Gleicher Text, einmal mit LF und einmal mit CRLF: „keine Unterschiede im Text“ plus Hinweis auf die Zeilenenden.
- [ ] Der Diff-Kern ist minimal (gleiche Anzahl Änderungen wie das Myers-Optimum) und rekonstruiert aus Datei A und dem Ergebnis exakt Datei B (Eigenschaftstests mit Zufallstexten).

### Tabs

- Jede Datei öffnet in einem Tab. Ein zweiter Aufruf (Single-Instance) öffnet einen neuen Tab in der laufenden Instanz; ist die Datei schon offen, wechselt Strax nur zu ihrem Tab.
- Der Tab zeigt den Dateinamen, `●` bei ungespeicherten Änderungen und einen Schließen-Knopf. Bei gleichen Namen kommt der unterscheidende Ordner dazu („index.html · src“). Tooltip: voller Pfad.
- Bedienung: Strg+Tab / Strg+Umschalt+Tab (zuletzt benutzte Reihenfolge), Strg+Bild auf/ab (Reihenfolge der Leiste), Strg+W schließt, Strg+Umschalt+T öffnet zuletzt geschlossene wieder, Mittelklick schließt, Ziehen ordnet um, Doppelklick auf die freie Leiste öffnet einen neuen Tab.
- Viele Tabs: Die Leiste scrollt, ein Knopf zeigt die Liste aller Tabs.
- **Position:** `tab_position = "top" | "left" | "right"`, Standard oben, umschaltbar in den Einstellungen ohne Neustart. Links oder rechts werden die Tabs zu einer Spalte, die nur offene Tabs zeigt (keine Dateiliste). Form und Maße: `docs/DESIGN.md`, Abschnitt „Tabs“.
- Kontextmenü: Schließen, Andere schließen, Rechts schließen, Pfad kopieren, Im Dateimanager zeigen, Mit aktivem Tab vergleichen.
- **Sitzung:** Beim Beenden bleiben alle Tabs erhalten, auch ungespeicherte (siehe Absturz-Wiederherstellung). Beim Start lädt Strax **nur den aktiven Tab**, die übrigen erst beim Anklicken. Eine Sitzung mit 50 Tabs startet so schnell wie eine mit einem.

Kriterien:

- [ ] Sitzung mit 50 Tabs: Kaltstart bleibt unter 150 ms.
- [ ] Wechsel zu einem bereits geladenen Tab: neues Bild im nächsten Frame.
- [ ] Ein zweiter Aufruf mit einer bereits offenen Datei öffnet kein Duplikat.
- [ ] Strg+Umschalt+T stellt geschlossene Tabs in umgekehrter Reihenfolge wieder her, mit Cursorposition.

### Schrift-Zoom

- Strg+Plus, Strg+Minus, Strg+0 (zurücksetzen) und Strg+Mausrad; unter macOS Cmd statt Strg.
- Der Zoom gilt für den Editor-Text aller Tabs. Tableiste und Statusleiste bleiben gleich, sie folgen der Skalierung des Betriebssystems.
- Schritte von 10 %, Bereich 50 bis 400 %. Die Statusleiste zeigt den Wert, solange er nicht 100 % ist; Klick setzt zurück.
- Beim Zoomen bleibt die Zeile unter dem Mauszeiger (Mausrad) bzw. die Cursorzeile (Tastatur) an ihrer Stelle auf dem Bildschirm.
- Der Zoom bleibt über einen Neustart erhalten (im Sitzungszustand, nicht in der Einstellungsdatei).

Kriterien:

- [ ] Ein Zoomschritt bis zum neuen Bild dauert unter 16 ms im Software-Renderer (100-KB-Datei).
- [ ] Mausrad-Zoom hält die Zeile unter dem Mauszeiger fest.
- [ ] Text bleibt in jeder Stufe scharf (Glyphen werden in der neuen Größe gerastert, nicht skaliert).

### Themes: Farben, Schriften, Darstellung

Ein Theme ist eine TOML-Datei. Drei Themes sind ins Programm einkompiliert: hell, dunkel, hoher Kontrast (gestaltet mit Claude Design; Farbwerte und Kontrastregeln in `docs/DESIGN.md`, Abschnitt „Farben“). Eigene Themes liegen in `<Konfigordner>/themes/*.toml` und können ein eingebautes erweitern (`extends = "dark"`), sodass man nur die Werte angibt, die man ändern will.

Ein Theme legt fest:

- **Oberfläche:** Hintergrund, Text, Tabs (aktiv/inaktiv), Statusleiste, Ränder
- **Editor:** Hintergrund, Text, Cursor, Auswahl (aktiv/inaktiv), aktuelle Zeile, Zeilennummern, unsichtbare Zeichen, Steuerzeichen-Kästchen, Suchtreffer, passende Klammer
- **Vergleich:** hinzugefügt, entfernt, geändert (Zeile und Zeichen)
- **Syntax:** Farbe, fett, kursiv je tree-sitter-Kategorie (`keyword`, `string`, `comment`, `function`, `type`, `number`, `tag`, `attribute` …)
- **Schriften:** Editor-Schrift mit Ersatzliste, Größe, Zeilenhöhe, Ligaturen an/aus; Oberflächen-Schrift und -Größe
- **Cursor:** Strich, Block oder Unterstrich; Blinken an/aus

Einstellung `theme = "dark"`; wahlweise `theme_light` und `theme_dark`, dann folgt Strax der Hell/Dunkel-Einstellung des Systems. Ein Wechsel wirkt sofort ohne Neustart. Änderungen an der Theme-Datei übernimmt Strax live; die Dateibeobachtung startet erst nach dem ersten Bild. Ist die Theme-Datei fehlerhaft, startet Strax mit dem eingebauten Theme und meldet Zeile und Grund.

Startzeit: Eingebaute Themes kosten nichts. Eine eigene Schrift kostet Ladezeit. Strax lädt nur die eingestellte Familie und durchsucht vor dem ersten Bild nicht alle Systemschriften. Wie teuer die Schriftsuche über das System ist, misst der Spike.

Kriterien:

- [ ] Ein Theme mit `extends` und drei geänderten Farben lädt; alle übrigen Werte kommen vom Basis-Theme.
- [ ] Speichern der Theme-Datei zeigt die neuen Farben ohne Neustart.
- [ ] Eine kaputte Theme-Datei: Start mit eingebautem Theme, die Meldung nennt die Zeile.
- [ ] Das Theme „hoher Kontrast“ erreicht für Text mindestens 7:1 (WCAG AAA).
- [ ] Die Mehrkosten eines Kaltstarts mit eigenem Theme und eigener Schrift sind gemessen und dokumentiert.

### Mehrfachcursor, Kopieren und Einfügen wie in VS Code

Tastenkürzel wie VS Code auf dem jeweiligen System (macOS: Cmd statt Strg, Option statt Alt):

| Aktion | Tastenkürzel |
| --- | --- |
| Kopieren / Ausschneiden / Einfügen | Strg+C / Strg+X / Strg+V |
| Cursor hinzufügen / entfernen | Alt+Klick |
| Cursor darüber / darunter hinzufügen | Strg+Alt+↑ / ↓ (Linux: Umschalt+Alt+↑ / ↓, weil der Desktop Strg+Alt+Pfeil oft selbst belegt) |
| Zeilen nach unten kopieren | Umschalt+Alt+↓ (Linux: Strg+Umschalt+Alt+↓, weil Umschalt+Alt+↓ dort einen Cursor hinzufügt) |
| Nächstes Vorkommen der Auswahl hinzufügen (ohne Auswahl: Wort unter dem Cursor) | Strg+D |
| Letztes Vorkommen überspringen | Strg+K, Strg+D |
| Alle Vorkommen auswählen | Strg+Umschalt+L |
| Cursor an jedes Zeilenende der Auswahl | Umschalt+Alt+I |
| Spaltenauswahl | Umschalt+Alt+Ziehen oder Ziehen mit mittlerer Maustaste |
| Letzten Cursor-Schritt zurücknehmen | Strg+U |
| Zurück zu einem Cursor | Esc |

Ebenfalls wie VS Code: Zeilen löschen Strg+Umschalt+K, Zeile kommentieren Strg+/, Block kommentieren Umschalt+Alt+A (Linux: Strg+Umschalt+A). Das Menüband zeigt in seinen Tooltips die Tasten des laufenden Systems.

Verhalten:

- Jede Eingabe wirkt an jedem Cursor: Tippen, Löschen, Enter mit Einrückung, Pfeile, Pos1/Ende, Wortsprünge, Auswahl erweitern, Einrücken und die automatischen Klammern (nächster Abschnitt).
- Überlappende Cursor und Auswahlen verschmelzen.
- **Kopieren** mehrerer Auswahlen legt die Texte zeilenweise verbunden in die Zwischenablage; Strax merkt sich zusätzlich die Aufteilung.
- **Kopieren oder Ausschneiden ohne Auswahl** nimmt die ganze Zeile. Eine so kopierte Zeile wird beim Einfügen oberhalb der Cursorzeile eingefügt, nicht mitten in die Zeile (wie VS Code).
- **Einfügen:** Stimmt die Zahl der kopierten Teile mit der Zahl der Cursor überein, bekommt jeder Cursor seinen Teil. Das gilt auch für Text aus anderen Programmen, wenn seine Zeilenzahl der Cursorzahl entspricht. Sonst bekommt jeder Cursor den ganzen Text.
- Ein Tastendruck an beliebig vielen Cursorn ist ein einziger Undo-Schritt; Undo stellt auch die Cursor wieder her.

Kriterien:

- [ ] Für jede Zeile der Tabelle gibt es einen Kern-Test (Tastenfolge → erwarteter Text und erwartete Cursor).
- [ ] Drei Auswahlen kopieren, an drei Cursorn einfügen: jeder bekommt seinen Teil. An zwei Cursorn: beide bekommen alles.
- [ ] Drei Zeilen aus einem anderen Programm an drei Cursorn einfügen: verteilt.
- [ ] 10 000 Cursor (Strg+Umschalt+L), ein Zeichen tippen: unter 16 ms bis zum Bild im Software-Renderer.

### Automatisches Schließen von Klammern, Anführungszeichen und Tags

Ziel: Tippen fühlt sich an wie in VS Code. Die Regeln liegen als Daten je Sprache im Kern und sind dort testbar. Den Kontext (Text, String, Kommentar, Tag, eingebettete Sprache) liefert tree-sitter; bis tree-sitter eingebaut ist, eine einfache Analyse der aktuellen Zeile. Abschaltbar per `auto_close` und `auto_close_tags`, je Sprache überschreibbar.

**Für alle Formate:**

- **Paare:** `(` `[` `{` `"` `'` (und `` ` `` wo üblich) fügen das schließende Zeichen ein, der Cursor steht dazwischen: `(|)`.
- **Nur wo es passt:** Ergänzt wird nur, wenn rechts vom Cursor Leerraum, das Zeilenende oder ein schließendes Zeichen steht. Vor einem Wort passiert nichts: `|foo` plus `(` ergibt `(|foo`. Anführungszeichen werden nicht direkt nach Buchstaben oder Ziffern ergänzt (`don't`, `it's`) und nicht in Kommentaren.
- **Überschreiben:** Tippt man das schließende Zeichen und rechts steht genau das automatisch eingefügte, springt der Cursor darüber, statt ein zweites einzufügen. Das gilt nur für automatisch eingefügte Zeichen, damit vorhandener Text nicht überraschend übersprungen wird.
- **Löschen:** Rücktaste in `(|)` löscht beide Zeichen.
- **Umschließen:** Ist Text markiert, umschließen `(` `[` `{` `"` `'` die Markierung, statt sie zu ersetzen.
- **Enter zwischen Klammern:** `{|}` plus Enter setzt die schließende Klammer in eine eigene Zeile, der Cursor steht eingerückt dazwischen.
- **Ein Undo-Schritt:** Undo nimmt das getippte Zeichen und die Ergänzung zusammen zurück.
- **Mehrfachcursor:** Die Regeln gelten an jedem Cursor einzeln.

**XML und HTML** (auch XHTML, SVG, XAML und andere XML-Formate):

- `<` ergibt `<|>`. Tippt man `>`, springt der Cursor hinaus (Überschreiben wie oben).
- **Schließendes Tag:** Wird ein öffnendes Tag mit `>` abgeschlossen, erscheint das schließende direkt dahinter, der Cursor steht dazwischen: `<head>|</head>`. Attribute bleiben erhalten: `<div class="x">|</div>`.
- Kein schließendes Tag bei selbstschließenden Tags (`<br/>`), bei HTML-Elementen ohne Inhalt (`br`, `img`, `input`, `meta`, `link`, `hr`, `area`, `base`, `col`, `embed`, `source`, `track`, `wbr`), bei `<?xml … ?>` und `<!DOCTYPE …>` und wenn das passende schließende Tag schon direkt dahinter steht.
- **`</` vervollständigt** den Namen des nächsten offenen Elements: `</` wird zu `</head>`.
- **Attribute:** `=` nach einem Attributnamen ergänzt `""`, der Cursor steht dazwischen.
- **Enter zwischen Tags:** `<ul>|</ul>` plus Enter setzt das schließende Tag in eine eigene Zeile, der Cursor steht eingerückt dazwischen.
- **Kommentare und CDATA:** `<!--` ergänzt ` -->`, `<![CDATA[` ergänzt `]]>`.
- **Verknüpftes Umbenennen:** Ändert man den Namen im öffnenden Tag, ändert sich der im schließenden mit und umgekehrt (wie „Linked Editing“ in VS Code).
- **Eingebettete Sprachen:** In `<script>` und `<style>` gelten die Regeln von JavaScript bzw. CSS; dort ergibt `a <` kein `>`.

**Weitere Formate** (Startliste; neue Formate brauchen nur Regeldaten, keinen Code):

| Format | Besonderheiten |
| --- | --- |
| JSON | `{}` `[]` `""`, keine einfachen Anführungszeichen |
| Markdown | `` ` `` als Paar; drei Backticks plus Enter schließen den Codeblock; `*` und `_` umschließen markierten Text (ohne Markierung kein Paar); Enter setzt Listen fort (`- `, `1.` → `2.`, `- [ ] `), Enter auf einem leeren Listenpunkt beendet die Liste |
| C-artige Sprachen (C, C++, C#, Java, JavaScript, TypeScript, Rust, Go …) | `/**` plus Enter erzeugt einen Kommentarblock mit ` * ` und ` */`; Rust ergänzt `'` nicht (Lebenszeiten wie `'a`); JavaScript/TypeScript mit `` ` ``; in JSX/TSX gelten zusätzlich die Tag-Regeln |
| Python | `"""` und `'''` ergänzen dreifach; Enter nach `:` rückt ein |
| YAML, TOML, INI | `[]` `{}` `""` `''`; Enter behält die Einrückung |
| Reiner Text und unbekannte Formate | nur `()` `[]` `{}`, keine Anführungszeichen (Apostroph im Fließtext) |

Kriterien (alle als Kern-Tests: Tastenfolge → erwarteter Text und Cursor):

- [ ] XML: `<head>` tippen ergibt `<head>|</head>`; `<a href="x">` ergibt `<a href="x">|</a>`; `<br/>` ergibt kein schließendes Tag.
- [ ] `<b` plus `>` ergibt `<b>|</b>`, nicht `<b>>`.
- [ ] HTML: `<br>` ergibt kein `</br>`; in `<script>` ergibt `a <` kein `>`.
- [ ] `</` vervollständigt das nächste offene Element, auch bei mehreren verschachtelten Ebenen.
- [ ] `don't` tippen ergibt kein zweites `'`; `(` vor einem Wort ergibt kein `)`.
- [ ] Rücktaste in `"|"` löscht beide Zeichen; Undo nach `(` entfernt `()` in einem Schritt.
- [ ] Umbenennen von `<div>…</div>` zu `<span>…</span>` durch Tippen im öffnenden Tag.
- [ ] Alle Regeln funktionieren mit drei Cursorn gleichzeitig.
- [ ] Ein Tastendruck mit Regelauswertung bleibt im Latenzziel (unter 8 ms GPU, unter 16 ms Software).

### Vorkehrungen im Spike

Der Spike baut keine dieser Funktionen, trifft aber diese Entscheidungen von Anfang an, damit Version 0.1 nichts umbauen muss:

1. **Auswahlmodell:** Das Dokument führt eine Liste von Auswahlen (Anker und Cursor), auch wenn der Spike nur einen Cursor benutzt. Bearbeitungen sind Transaktionen über alle Auswahlen; Undo speichert Transaktion und Auswahlen.
2. **Eingabe als Befehle:** Das Widget schickt Befehle an den Kern (`insert_char`, `newline`, `backspace` …) statt den Text selbst zu ändern. So hängen sich Klammerregeln und Mehrfachcursor später im Kern ein und bleiben ohne Fenster testbar.
3. **Zeilenumbrüche:** ropey ohne das Standard-Feature `unicode_lines` einbinden (`default-features = false, features = ["cr_lines", "simd"]`), damit nur LF, CR und CRLF Zeilen trennen. Die Original-Zeilenenden bleiben im Text, das Zeilenende jeder Zeile ist direkt ablesbar.
4. **Zeichensatz mit Herkunft:** Das `Document` speichert neben dem Zeichensatz, woher er kommt (BOM, gültiges UTF-8, geraten, Rückfall).
5. **Binärerkennung:** UTF-16 ohne BOM gilt nicht als binär.
6. **Editor-Widget:** Schriftgröße, Zeilenhöhe und Farben sind Laufzeitwerte aus einer Theme-Struktur, keine Konstanten.

## Funktionsumfang und Roadmap

Version 0.1 ist ein Editor, den Tim selbst jeden Tag statt Notepad++ benutzt. Alles Weitere kommt erst, wenn die Leistungsziele damit erreicht sind.

### Phase 0: Durchstich (Spike)

Ziel: beweisen, dass die Startzeit erreichbar ist, bevor Funktionen gebaut werden.

- Fenster öffnen, Datei laden, Text anzeigen, tippen, speichern
- beide Renderer, Umschaltung per Einstellung
- Startzeit auf allen drei Systemen messen, inklusive VM

### Phase 1: Version 0.1 (täglich nutzbar)

**Must-haves** (Verhalten und Kriterien im Abschnitt „Must-have-Funktionen für Version 0.1“):

- Tabs mit Sitzung (beim Start wird nur der aktive Tab geladen), Single-Instance
- Statusleiste mit Position, Sprache, Einrückung, Zeichensatz, Zeilenende, Zoom
- unsichtbare Zeichen anzeigen: Leerraum, Zeilenenden, Steuer- und Unicode-Sonderzeichen
- Zeilenenden anzeigen und umwandeln
- Zeichensatz erkennen (ohne BOM den wahrscheinlichsten), anzeigen, neu öffnen mit, umwandeln
- zwei Dateien vergleichen: nebeneinander, live, zeilen- und zeichengenau
- Mehrfachcursor, Mehrfachauswahl, Spaltenauswahl, Kopieren und Einfügen wie in VS Code
- automatisches Schließen von Klammern, Anführungszeichen und Tags, passend zum Format
- Schrift-Zoom
- Themes als Dateien (Farben, Schriften, Cursor), drei eingebaut: hell, dunkel, hoher Kontrast

**Außerdem in v0.1:**

- Oberfläche nach `docs/DESIGN.md`: Kopfzeile mit Datei-Menü, Menüband (einklappbar, per Tastatur bedienbar), Tabs oben/links/rechts
- mehrere Fenster
- Syntaxhervorhebung (tree-sitter) für die 20 häufigsten Sprachen und Formate
- Suchen und Ersetzen mit Regex
- Undo/Redo, Wiederherstellung nach Absturz, ungespeicherte Tabs bleiben erhalten
- Ordner öffnen mit Dateibaum, Schnellöffnen per Tastenkürzel
- Einstellungen als eine Textdatei (TOML)
- erste Fassung der README (siehe „README und Auftritt auf GitHub“)

### Phase 2: Version 0.2 (die drei Extensions)

- Extension-API festschreiben (siehe Architektur)
- Git: geänderte Zeilen am Rand, Status im Dateibaum, Diff einer Datei (nutzt die Vergleichsansicht aus v0.1)
- Hex-Ansicht und Hex-Bearbeitung
- SSH/SFTP: entfernte Dateien öffnen und speichern

Gebaut bis zum 9. Dezember 2026 (`GOAL.md`, M18 bis M22): Extension-API 1 mit der Hex-Ansicht als einziger Extension, Hex-Bearbeitung, Git und SSH/SFTP; Git und SSH ohne Extension (siehe „Git und SSH ohne Extension“). Vorgezogen aus Phase 3 kamen die Updates und die Paketquellen dazu, aus keiner Phase das Terminal.

### Phase 3: Version 1.0 (Feinschliff)

- Dateien über 1 GB, sehr lange Zeilen
- Eingabemethoden (IME) für Chinesisch, Japanisch, Koreanisch
- Barrierefreiheit (Screenreader)
- Installer und Paketquellen: winget, Homebrew, Flatpak, AUR
- automatische Updates (abschaltbar)

## Akzeptanzkriterien und Arbeitsweise mit Claude Code

Claude Code arbeitet gegen prüfbare Kriterien, nicht gegen Beschreibungen. Jedes Feature bekommt vor dem Bauen eine kurze Spezifikation mit Kriterien, die ein Test oder eine Messung entscheidet.

### Beispiel: Feature „Datei öffnen“

- [ ] Eine UTF-8-Datei mit 100 KB ist nach Kaltstart in unter 150 ms editierbar (Benchmark in der CI)
- [ ] Eine UTF-16-Datei mit BOM wird korrekt erkannt und so wieder gespeichert
- [ ] Eine Datei mit gemischten Zeilenenden (LF und CRLF) wird nicht stillschweigend verändert
- [ ] Eine Binärdatei öffnet mit Hinweis und Angebot zur Hex-Ansicht, ohne Absturz
- [ ] Eine 1-GB-Datei öffnet, die erste Ansicht erscheint in unter 1 s

### Regeln für das Repository

- **CLAUDE.md** im Repo enthält Vision, Nicht-Ziele und Leistungsziele aus diesem Konzept. So kennt jede Session die Grenzen.
- **Benchmarks** auf Windows, macOS und Linux über den Workflow `Bench`, von Hand gestartet. Automatisch schlägt der Build nur bei zu großem Programm fehl; Startzeiten schwanken auf geteilten CI-Rechnern zu stark für eine harte Grenze.
- **Test-Dateien** als feste Sammlung: Encodings, riesige Dateien, lange Zeilen, Emoji, Rechts-nach-links.
- **Ein Feature pro Session**, mit Spezifikation vorher und Prüfung der Kriterien nachher.
- **Manuelle Prüfung durch Tim** für Gefühl und Optik auf echten Geräten und in einer VM. Das kann kein Test ersetzen.

## README und Auftritt auf GitHub

Strax wird auf GitHub veröffentlicht. Die README ist die Eingangstür und soll wie bei einem professionellen Open-Source-Projekt aussehen.

**Anforderungen an die README:**

- **Sprache:** Englisch, für ein internationales Publikum. Die Dokumente unter `docs/` bleiben deutsch; die README sagt das.
- **Kopf:** Logo, Name, Slogan, Badges für CI-Status, Lizenz, aktuelle Version und Plattformen. Nur Badges mit echten Daten, keine Platzhalter.
- **Bild:** ein Screenshot oder kurzes GIF direkt unter dem Kopf, hell und dunkel.
- **In einem Absatz:** was Strax ist und das Kernversprechen (Doppelklick, nach unter 150 ms tippen).
- **Messwerte:** Tabelle gemessener Werte gegen die Ziele, mit Messmethode, Rechner und Link auf die Rohdaten. Vergleiche mit anderen Editoren nur mit eigener, reproduzierbarer Messung.
- **Funktionen:** kurze Liste mit ehrlichem Stand (vorhanden / geplant).
- **Nicht-Ziele:** offen genannt („What Strax will never be“). Sie schützen das Projekt vor Funktionswünschen, die es zur IDE machen.
- **Installation:** je Plattform (winget, Homebrew, AUR, Flatpak, Archiv), sobald es Pakete gibt; vorher „Build from source“.
- **Build from source:** Voraussetzungen und Befehle. Die CI führt genau diese Befehle aus, damit sie stimmen.
- **Bedienung:** die wichtigsten Tastenkürzel oder ein Link darauf.
- **Roadmap:** kurz, mit Link auf Konzept und GitHub-Milestones.
- **Mitmachen:** Link auf `CONTRIBUTING.md`.
- **Lizenz:** MIT, mit Hinweis auf `THIRD-PARTY-LICENSES` für die Abhängigkeiten.
- **Danksagung:** die tragenden Projekte (iced, ropey, encoding_rs, tree-sitter u. a.).
- **Vor 1.0:** sichtbarer Hinweis auf den frühen Stand.

**Was zum professionellen Auftritt außerdem gehört:**

- `LICENSE` (MIT), `CONTRIBUTING.md` (Regeln aus `CLAUDE.md`: fmt, clippy, Tests, kleine Commits, Nicht-Ziele), `CODE_OF_CONDUCT.md`, `SECURITY.md` (Meldeweg für Sicherheitslücken), `CHANGELOG.md`
- Vorlagen für Issues (Fehler, Funktionswunsch mit Prüffrage gegen die Nicht-Ziele) und Pull Requests
- Releases mit Binaries je Plattform, Prüfsummen und Code-Signierung (siehe Windows-Abschnitt), `THIRD-PARTY-LICENSES.html` liegt bei
- Repository-Beschreibung und Topics auf GitHub gepflegt

Kriterien für die erste Fassung:

- [ ] Jede Zahl in der README stammt aus einer Ergebnisdatei unter `docs/`.
- [ ] Die Befehle aus „Build from source“ laufen in der CI auf allen drei Systemen.
- [ ] Alle Links funktionieren (Linkprüfung in der CI).

## Offene Entscheidungen

- [x] **Name:** Strax (entschieden 3. Dezember 2026; vorher Arbeitstitel „Suni“).
- [x] Lizenz: MIT
- [x] Hosting: GitHub
- [x] Design: Themes, Icons und Logo entstehen mit Claude Design
- [x] **Design-Dokument:** `docs/DESIGN.md` (3. Dezember 2026). Gewählt ist Entwurf D „Fokus + Menüband“: ruhige Optik, Menüband statt Menüleiste, Tabs oben, links oder rechts, keine Dateiliste neben den Tabs.
- [x] **Dateibaum:** eigene Spalte, standardmäßig geschlossen und umschaltbar (entschieden 3. Dezember 2026).
- [x] **Menüband-Kandidaten:** freigegeben sind Zeilen und Kommentare, Text-Werkzeuge und Umwandeln, In Dateien suchen, Makros; Zeilenumbruch und abschaltbare Zeilennummern entfallen (entschieden 3. Dezember 2026, Liste in `docs/DESIGN.md`; den Zeilenumbruch hat Tim am 11. Dezember 2026 doch beauftragt, M27).
- [x] **Terminal:** kein Nicht-Ziel mehr (entschieden 5. Dezember 2026): Für Entwickler ist eine Terminalsicht sinnvoll, und sie darf keine Startzeit kosten. Umgesetzt mit M17 als Terminal je Tab, nativ statt als Wasm-Extension (Begründung in `GOAL.md`, Gestaltung in `docs/DESIGN.md`, „Terminal“).
- [x] **Titelleiste:** eigene Kopfzeile mit Menüband-Reitern als Titelleiste, unter macOS mit der Ampel des Systems (entschieden 4. Dezember 2026; mit M10 zunächst native, Grenzen in `docs/DESIGN.md`, „Eigene Titelleiste“).
- [x] **Lizenzrahmen der Abhängigkeiten:** Strax vollständig MIT, Abhängigkeiten nur freizügig, kein Copyleft, bei Wahlmöglichkeit MIT, geprüft per `cargo-deny` (Details unter „Lizenzen der Abhängigkeiten“). Streng „jede Abhängigkeit nur MIT“ ist mit iced nicht machbar (winit: Apache-2.0, tiny-skia: BSD-3-Clause).
- [x] **Schrift:** JetBrains Mono (OFL-1.1) wird mitgeliefert; vor dem ersten Bild werden keine Systemschriften durchsucht (entschieden 3. Dezember 2026, Begründung in `docs/SPIKE-REPORT.md`).
- [x] crates.io: nicht nötig, Strax ist ein Programm, keine Bibliothek
- [ ] **iced unter Windows und macOS:** Unter Linux trägt iced die 150 ms (Spike; v0.1: 39,5 ms kalt), unter Windows und macOS ist die Startzeit noch nicht gemessen.
- [ ] **GPU-Startzeit unter DirectX 12 und Metal** messen; Vulkan unter Linux ist gemessen (`docs/SPIKE-REPORT.md`).
- [x] **Wasm-Laufzeit für Extensions:** wasmtime mit Winch wie für die Grammatiken, keine zweite Laufzeit (entschieden 5. Dezember 2026 mit M18, siehe „Warum WebAssembly für Extensions“).
- [x] **Git und SSH:** in der App mit den Programmen `git` und `sftp` des Systems statt als Extensions mit gix und russh (entschieden 9. Dezember 2026 mit M21 und M22, siehe „Git und SSH ohne Extension“).
