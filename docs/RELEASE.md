# Releases

Wie aus einem Tag die Pakete für Windows, macOS und Linux werden, wie sie ins AUR und zu winget kommen und wie ein laufendes Strax neue Versionen findet. Die Paketquellen (winget, AUR) und die Updates gehören laut `docs/KONZEPT-LANG.md` zu Phase 3; Tim hat sie am 4. Dezember 2026 vorgezogen.

## Was ein Release enthält

`.github/workflows/release.yml` baut auf GitHub-Runnern und hängt alles an einen **Entwurf** eines GitHub-Releases:

| Datei | System | Inhalt |
| --- | --- | --- |
| `strax-<v>-windows-x86_64.msi` | Windows 10/11 | Installer für alle Benutzer nach `Program Files\Strax`: Startmenü, `PATH`, „Öffnen mit“ und Standard-Apps für Text- und Quelldateien (übernimmt keinen Dateityp). Taugt für winget |
| `strax-<v>-windows-x86_64.zip` | Windows | portabel: `strax.exe`, `grammars\`, Lizenzen |
| `strax-<v>-macos-universal.dmg` | macOS 11+ | `Strax.app` mit einem Programm für Apple silicon und Intel; steht in „Öffnen mit“ für Text- und Quelldateien (übernimmt keinen Dateityp) |
| `strax-<v>-linux-<arch>.AppImage` (+ `.zsync`) | Linux x86_64, aarch64 | läuft ohne Installation; die `.zsync`-Datei erlaubt Updates mit AppImageUpdate oder Gear Lever |
| `strax-<v>-linux-<arch>.tar.xz` | Linux x86_64, aarch64 | portabel; Grundlage für `strax-bin` im AUR |
| `strax_<v>-1_<amd64\|arm64>.deb` | Debian 12, Ubuntu 22.04 und neuer | für `apt`; Programm nach `/usr/bin`, Grammatiken und Extensions nach `/usr/share/strax` |
| `strax-<v>-1.<x86_64\|aarch64>.rpm` | Fedora, openSUSE | wie deb, für `dnf` und `zypper`; am Release unsigniert |
| `SHA256SUMS` | – | Prüfsummen aller Dateien |

Jedes Paket enthält die Grammatiken und `THIRD-PARTY-LICENSES.html` (`cargo about generate about.hbs`). Die Grammatiken sind WebAssembly und auf allen Systemen gleich; der erste Job baut sie einmal unter Linux. Wo das Programm sie findet, legt `grammar_roots` in `crates/strax-app/src/paths.rs` fest:

| Paket | Programm | Grammatiken |
| --- | --- | --- |
| MSI, ZIP | `strax.exe` | `grammars\` daneben |
| DMG | `Strax.app/Contents/MacOS/strax` | `Strax.app/Contents/Resources/grammars` |
| AppImage, tar.xz, deb, rpm, AUR | `bin/strax` bzw. `/usr/bin/strax` | `share/strax/grammars` bzw. `/usr/share/strax/grammars` |

Symbolische Links auf das Programm löst `grammar_roots` auf; ein Link wie `/usr/local/bin/strax` → `/Applications/Strax.app/Contents/MacOS/strax` findet also die Grammatiken im Bundle.

**macOS, Dateien aus dem Finder:** Doppelklick, „Öffnen mit“ und Ablegen auf dem Dock-Symbol übergeben Dateien als Apple Event, nicht als Argument. `crates/strax-app/src/open_documents.rs` nimmt es an, beim Start wie bei laufendem Strax; die Dateien öffnen wie die einer zweiten Instanz. Welche Dateien Strax in „Öffnen mit“ anbietet, steht in `packaging/macos/Info.plist` (`CFBundleDocumentTypes`): die Systemtypen für Text, Quelltext, Skripte, JSON, XML, HTML, YAML, CSV/TSV und Logs, dazu dieselben Endungen wie im MSI. Auf einem echten Mac ist das noch nicht geprüft.

Unter Windows ist das Release-Programm ein GUI-Programm: Aus Startmenü, Explorer oder „Öffnen mit“ gestartet, erscheint kein Konsolenfenster. Im Terminal antworten `strax --help` und `strax --version` trotzdem, aber cmd und PowerShell warten nicht auf GUI-Programme: Die Eingabeaufforderung steht schon da, bevor die Ausgabe erscheint, Enter holt eine neue. Wer warten will, schreibt `start /wait strax --help` (cmd) oder `strax --help | Out-Host` (PowerShell); Git Bash wartet von sich aus. Debug-Builds bleiben Konsolenprogramme.

Linux wird auf Ubuntu 22.04 gebaut und läuft damit ab glibc 2.35. Das Programm lädt X11, Wayland und D-Bus erst zur Laufzeit; gelinkt sind nur glibc und libgcc.

**deb und rpm** baut nFPM aus demselben Ordner wie den Tarball (`packaging/linux/nfpm.yaml`). Die zur Laufzeit geladenen Bibliotheken stehen dort als Abhängigkeiten, weil `ldd` sie nicht zeigt; rpm nennt Bibliotheken statt Pakete, weil Fedora und openSUSE die Pakete verschieden nennen. RHEL 9 und Ableger sind zu alt (glibc 2.34). Nur diese Pakete enthalten `share/strax/package-format` (`deb` oder `rpm`), daran erkennt der Updater sie. Der Workflow prüft sie mit lintian (ausgenommen `no-changelog`) und installiert, startet und entfernt sie mit `packaging/linux/test-install.sh` in Containern: Debian 12, Ubuntu 22.04 und 24.04, Fedora, openSUSE Tumbleweed, je x86_64 und ARM64.

Die Skripte unter `packaging/` bauen je System aus fertigem Programm, Grammatiken und Lizenzdatei die Pakete; sie laufen auch lokal (Aufruf im Kopf jedes Skripts). Den Programmnamen und die Version liest der Workflow aus `crates/strax-app/Cargo.toml`.

## Ablauf eines Releases

1. Version in `Cargo.toml` (`[workspace.package] version`) setzen, `Cargo.lock` mit `cargo check` nachziehen.
2. In `CHANGELOG.md` den Abschnitt `[Unreleased]` in `## [0.1.0] - JJJJ-MM-TT` umbenennen. Er wird zum Text des Releases; darunter hängt der Workflow `packaging/release-notes-footer.md` mit der Übersicht der Downloads.
3. Committen, Tag setzen und pushen:

   ```sh
   git tag v0.1.0
   git push origin main v0.1.0
   ```

   Der Workflow bricht ab, wenn Tag und Version nicht übereinstimmen. Eine Version mit Bindestrich (`0.2.0-rc.1`) wird ein Pre-Release.
4. Den Entwurf unter *Releases* prüfen: Pakete herunterladen und auf Windows und macOS starten.
5. *Publish release*. Das startet `.github/workflows/publish.yml`: AUR, winget und das Paket-Repository, soweit eingerichtet. Pre-Releases gehen in keine dieser Quellen. Danach baut `.github/workflows/pages.yml` die Website neu, die Version und Downloads vom neuesten Release nimmt (`docs/WEBSITE.md`).
6. Installationshinweise prüfen: Stimmen sie noch? Sie stehen auf der Installationsseite (`site/src/components/pages/InstallPage.astro`, beide Sprachen; dort ausführlich), im Fenster „Download“ der Startseite, in `README.md` und in `packaging/release-notes-footer.md`.
   - **winget:** Der Hinweis „kommt noch“ (Installationsseite, README) fällt erst weg, wenn `winget show rellit.Strax` auf einem Windows-PC das Paket findet; dann alle Stellen gemeinsam ändern. Er hängt an der Aufnahme, nicht an einer Version. Auch danach gilt: Smart App Control prüft unsignierte Programme aus winget genauso.
   - **Signatur:** Der Windows-Hinweis bleibt an allen Stellen, bis die Pakete signiert sind.

Läuft der Workflow für einen Tag erneut, ersetzt er die Dateien des Entwurfs; ein veröffentlichtes Release fasst er nicht an.

**Probelauf:** *Actions › Release › Run workflow* baut alle Pakete aus dem gewählten Branch, ohne Release; die Pakete liegen als Artefakte am Lauf. Nach Änderungen unter `packaging/` oder an `release.yml` vor dem nächsten Tag damit prüfen: Bei 0.1.0 scheiterte das MSI erst nach dem Tag, zweimal an der WiX-Prüfung, und der Tag musste zweimal versetzt werden.

## Updates

Strax sucht einmal am Tag nach einer neuen Version und bietet sie in der Kopfzeile an (Gestaltung: `docs/DESIGN.md`, „Updates“). Code: `crates/strax-app/src/update.rs` (ohne Oberfläche, getestet in `crates/strax-app/tests/update.rs`) und `crates/strax-app/src/app/updates.rs`.

**Prüfen.** Frühestens 10 s nach dem ersten Bild, danach 24 h nach der letzten erfolgreichen Prüfung (`update_checked` in der Sitzung), außerdem über Menü › Nach Updates suchen. Nicht bei `--bench-startup` und den Messungen über `STRAX_BENCH_FRAMES`/`STRAX_BENCH_FOLDER`; aus mit `check_for_updates = false`. Gelesen werden zwei Textdateien:

1. `https://github.com/<Repository>/releases/latest/download/SHA256SUMS`. `latest` zeigt nie auf einen Entwurf oder ein Pre-Release. Die Version steht in den Dateinamen (`strax-0.2.0-linux-x86_64.tar.xz`), die Prüfsummen prüfen später den Download.
2. `https://raw.githubusercontent.com/<Repository>/v<Version>/CHANGELOG.md`. Daraus kommen die Abschnitte aller Versionen nach der laufenden. Fehlt die Datei, gilt die Version trotzdem, nur ohne Liste der Änderungen.

Das Repository steht einmal in `Cargo.toml` (`[workspace.package] repository`). Geladen wird mit dem `curl` des Systems (Windows 10 ab 1803 und 11, macOS, die meisten Linux-Systeme), sonst mit `wget`; Strax enthält keinen eigenen HTTP- oder TLS-Code (`docs/DEPENDENCIES.md`, „Updates“). Gesendet wird nur die Anfrage selbst mit `User-Agent: strax/<Version>`. Nur HTTPS, auch nach Weiterleitungen.

**Was das Release dafür braucht:** `SHA256SUMS` und die Dateinamen nach dem Muster `<Programm>-<Version>-<System>-<Architektur>.<Endung>` (wie oben), und einen Abschnitt `## [<Version>] - <Datum>` in `CHANGELOG.md` zum Tag. Wer Namen ändert, ändert auch `crates/strax-app/src/update/install.rs`.

**Installieren** – auf dem Weg, auf dem Strax installiert wurde:

| Installation | erkannt an | „Update“ tut |
| --- | --- | --- |
| MSI (auch über winget) | Programm liegt unter `%ProgramFiles%` | lädt das MSI nach `%TEMP%\strax-update`, prüft die Summe, beendet Strax und startet `msiexec /i` mit den üblichen Dialogen (Rechte fragt das Installationsprogramm selbst an) |
| DMG | Programm liegt in `<Name>.app/Contents/MacOS` | lädt das Disk-Image in den temporären Ordner, prüft es, beendet Strax und öffnet es; Strax wie beim ersten Mal nach „Programme“ ziehen |
| AppImage | Umgebungsvariable `APPIMAGE` | lädt die neue AppImage in denselben Ordner, prüft sie, macht sie ausführbar und legt sie an die Stelle der alten: Trägt die alte noch ihren Release-Namen, ersetzt die neue sie unter neuem Namen, sonst unter dem alten (Starter, die auf eine umbenannte Datei zeigen, bleiben gültig). Danach „Restart now“ |
| AUR (`strax`, `strax-bin`) | `/usr/bin/strax` gehört laut `/var/lib/pacman/local` einem Paket `strax…` | öffnet ein Terminal mit `paru -S <Paket>` (sonst yay, pikaur, trizen). Terminal: `$TERMINAL`, dann `xdg-terminal-exec`, gnome-terminal, konsole, xfce4-terminal, kitty, alacritty, foot, wezterm, xterm. Ohne Helfer oder Terminal nennt der Dialog den Befehl |
| deb, rpm | `share/strax/package-format` neben dem Programm enthält `deb` oder `rpm` | der Dialog verweist auf die Paketverwaltung; der Knopf öffnet die Release-Seite, für alle, die das Paket von Hand installiert haben |
| ZIP, tar.xz, aus den Quellen | alles andere | öffnet die Release-Seite im Browser |

Fehlt im Release die erwartete Datei, wird es ebenfalls die Release-Seite. Eine falsche Prüfsumme bricht ab, bevor etwas ersetzt oder gestartet wird; die halbe Datei (`.<Name>.part`) wird gelöscht. MSI und Disk-Image starten erst, wenn die Sitzung geschrieben und die Instanzdatei entfernt ist; ebenso die neue AppImage, die so als einzige Instanz startet.

**Testen ohne GitHub:** Debug-Builds lesen `STRAX_UPDATE_SOURCE`, einen Server mit derselben Aufteilung (`<Basis>/releases/latest/download/SHA256SUMS`, `<Basis>/releases/download/v<Version>/<Datei>`, `<Basis>/raw/v<Version>/CHANGELOG.md`), etwa `python3 -m http.server`. Mit `APPIMAGE=<Pfad>` lässt sich so der ganze Weg der AppImage unter Linux durchspielen; auf Xvfb geprüft am 4. Dezember 2026: Knopf nach 10 s, Dialog mit Changelog, Download, Ersetzen, Neustart, falsche Prüfsumme, Überspringen, keine Verbindung, „up to date“. Release-Builds kennen die Variable nicht.

**Nicht geprüft:** MSI, Disk-Image und AUR-Terminal auf echten Systemen; dafür Prüfschritt 16 in `docs/DESIGN.md`. Die erste Version, die sich selbst aktualisieren kann, ist die nach 0.1.0; 0.1.0 selbst sucht nicht.

## AUR

Zwei Pakete, beide aus `packaging/aur/`:

- `strax` baut den Tag aus den Quellen (Rust, clang, lld), samt Grammatiken und den Tests von `strax-core`.
- `strax-bin` nimmt das `tar.xz` des Releases, für x86_64 und aarch64.

`packaging/aur/publish.sh` setzt `pkgver`, `pkgrel` und die Prüfsummen, baut das Paket zur Probe in einem Arch-Linux-Container, prüft es mit namcap, schreibt `.SRCINFO` und pusht ins AUR. Ein Paket, das es im AUR noch nicht gibt, legt der erste Push an. Ändert sich nur das PKGBUILD einer schon veröffentlichten Version, erhöht das Skript `pkgrel`. Klonen und Pushen versucht es bis zu viermal, mit 30, 60 und 90 s Pause: Bei 0.4.0 brach das AUR die SSH-Verbindung von `strax-bin` ab („Connection closed by … port 22“), während `strax` zehn Minuten später mit demselben Schlüssel durchging. Änderungen am Paket gehören in `packaging/aur/`, nicht ins AUR-Repository; *Actions › Publish › Run workflow* mit dem Tag veröffentlicht sie mit den Dateien des gewählten Branches.

Einmalig einrichten:

1. Prüfen, dass die Namen `strax` und `strax-bin` im AUR frei sind: <https://aur.archlinux.org/packages?K=strax>.
2. AUR-Konto anlegen und einen eigenen Schlüssel nur für die CI erzeugen:

   ```sh
   ssh-keygen -t ed25519 -N '' -C 'strax release workflow' -f aur-strax
   ```

   `aur-strax.pub` im AUR-Konto unter *My Account › SSH Public Key* eintragen.
3. Im GitHub-Repository unter *Settings › Secrets and variables › Actions*:
   - Secret `AUR_SSH_PRIVATE_KEY`: Inhalt von `aur-strax`
   - Secrets `AUR_USERNAME` und `AUR_EMAIL`: Autor der AUR-Commits (ohne sie `github-actions[bot]`)
   - Variable `AUR_PUBLISH`: `true`

   Die drei Secrets heißen wie im AUR-Workflow von mdnotes; dieselben Werte und derselbe Schlüssel gehen auch hier, solange beide Pakete zum selben AUR-Konto gehören.

Lokal ohne Push prüfen (Arch Linux): `packaging/aur/publish.sh strax-bin 0.1.0 --dry-run`.

Den Host-Schlüssel des AUR hält `publish.sh` fest; sein Fingerabdruck ist mit dem auf <https://aur.archlinux.org> veröffentlichten verglichen (4. Dezember 2026). Ändert das AUR ihn, schlägt der Push fehl, bis der neue Schlüssel eingetragen ist.

## Paket-Repository (apt, dnf, zypper)

`rellit/packages` hält ein signiertes Repository für Strax und Franko. Es holt sich deb und rpm der neuesten Releases selbst; Aufbau, Schlüssel und Einrichtung stehen in dessen README. Der Job `packages` in `publish.yml` stößt es nach einem Release an (`repository_dispatch`, Ereignis `release`).

Einrichten, sobald `rellit/packages` läuft:

1. Secret `PACKAGES_TOKEN`: feingranulares Token nur für `rellit/packages` mit *Contents: Read and write*. Es läuft ab; das Datum notieren.
2. Variable `PACKAGES_PUBLISH`: `true`.
3. Hilfe einschalten, wenn die Installation aus dem Repository klappt: Adresse und Fingerabdruck in `site/src/data/packages.ts` eintragen. Ohne Fingerabdruck zeigt die Installationsseite den Abschnitt nicht. Danach die Linux-Zeile in `README.md` ergänzen.

## winget

winget nimmt Pakete nur über einen Pull Request an `microsoft/winget-pkgs` auf. Den öffnet `packaging/winget/submit.sh` nach jedem veröffentlichten Release, für ein neues Paket genauso wie für eine neue Version; dasselbe Skript wie bei Franko.

Die Manifeste stehen als Vorlagen in `packaging/winget/` (Kennung `rellit.Strax`, Texte der ersten Einreichung). Das Skript setzt Version und Tag der Veröffentlichung ein, die Prüfsumme des MSI aus `SHA256SUMS` und die Dateitypen aus `FileTypes` in `packaging/windows/strax.wxs`. Den `ProductCode` lässt es weg: WiX vergibt ihn bei jedem Bau neu, die Vorlage nennt nur den festen `UpgradeCode`. Die Manifeste schreibt es als einen Commit auf einen Branch `rellit.Strax-<Version>` im Fork `rellit/winget-pkgs` (legt den Fork bei Bedarf an) und öffnet den Pull Request.

Offene Pull Requests des Kontos für das Paket gleicht es vorher ab: Einen für dieselbe Version aktualisiert es, statt einen zweiten zu öffnen. Ältere schließt es danach mit „Superseded by #…“ und löscht ihre Branches im Fork, sonst stapelt sich je Release ein weiterer, solange winget keinen übernommen hat. Ist schon einer für eine neuere Version offen, reicht es nichts ein. Die Version liest es aus dem Branch-Namen, auch aus dem von Komac (`rellit.Strax-0.2.0-<GUID>`).

Bis 0.4.0 lief hier die Action `vedantmgoyal9/winget-releaser`. Sie reicht nur neue Versionen von Paketen ein, die winget schon hat, und scheiterte bei 0.3.0 und 0.4.0 mit „rellit.Strax does not exist“: Die erste Einreichung (0.2.0, von Hand mit Komac, microsoft/winget-pkgs#501791) war seit dem 11. Dezember 2026 geprüft und wartete auf einen Moderator.

Einrichten:

1. Einen klassischen Personal Access Token des Kontos `rellit` mit den Scopes `public_repo` und `workflow` anlegen (feingranulare Tokens gehen nicht für Pull Requests an fremde Repositories) und als Secret `WINGET_TOKEN` speichern.
2. Variable `WINGET_IDENTIFIER` auf `rellit.Strax` setzen; zu ihr gehören die Vorlagen `packaging/winget/rellit.Strax*.yaml`.

Lokal ohne Änderung prüfen (mit angemeldetem `gh`): `packaging/winget/submit.sh rellit.Strax 0.4.0 --dry-run` zeigt die gefüllten Manifeste, den Text des Pull Requests und welche Pull Requests es schließen würde.

Das MSI ist dafür gebaut: fester `UpgradeCode` in `packaging/windows/strax.wxs` (nie ändern), neuer `ProductCode` je Version, stille Installation mit `msiexec /i … /qn`. Ein neues MSI ersetzt das alte, auch bei gleicher Zahl (`0.2.0` nach `0.2.0-rc.1`).

## Signieren

Ohne Signatur warnen Windows (SmartScreen) und macOS (Gatekeeper) beim ersten Start; die Installationsseite der Website erklärt, warum und was man tun kann; Release-Text, README und Startseite verweisen darauf. Laut Konzept ist Code-Signierung vor 1.0 zu klären.

**macOS** (optional, schon vorbereitet): Mit einem Apple-Developer-Konto (99 USD im Jahr) signiert der Workflow mit einer Developer ID und lässt das Abbild notarisieren. Secrets:

| Secret | Inhalt |
| --- | --- |
| `MACOS_CERTIFICATE` | Zertifikat „Developer ID Application“ samt privatem Schlüssel als `.p12`, Base64 (`base64 -i cert.p12`) |
| `MACOS_CERTIFICATE_PASSWORD` | Passwort der `.p12` |
| `APPLE_ID`, `APPLE_TEAM_ID` | Apple-ID und Team-ID des Kontos |
| `APPLE_APP_PASSWORD` | app-spezifisches Passwort der Apple-ID |

Ohne diese Secrets bekommt die App eine Ad-hoc-Signatur; ohne sie liefe sie auf Apple silicon gar nicht. Signiert wird mit Hardened Runtime und den Berechtigungen aus `packaging/macos/entitlements.plist` (wasmtime übersetzt die Grammatiken zur Laufzeit in Maschinencode). Ob die App so auf einem Mac startet und färbt, ist noch nicht geprüft.

**Windows:** noch nicht eingerichtet. Kandidaten: SignPath Foundation (kostenlos für Open Source) und Azure Trusted Signing. Signiert werden müssten `strax.exe` vor dem Packen und das MSI.

## Werkzeuge im Workflow

| Werkzeug | Version | Warum diese |
| --- | --- | --- |
| WiX Toolset mit `WixToolset.UI.wixext` | 5.0.2 | baut das MSI. Ab Version 6 verlangt WiX die Zustimmung zur EULA der „Open Source Maintenance Fee“; Version 5 steht nur unter MS-RL |
| appimagetool | 1.9.1 | baut die AppImage, fest mit SHA-256 in `packaging/linux/package.sh` |
| AppImage-Laufzeit (type2-runtime) | 20251108 | der ausführbare Kopf jeder AppImage, ebenfalls fest mit SHA-256 |
| nFPM | 2.44.1 | baut deb und rpm, fest mit SHA-256 in `packaging/linux/package.sh` |
| cargo-about | 0.9.3 | `THIRD-PARTY-LICENSES.html`, wie lokal |

Neue Versionen von appimagetool, Laufzeit und nFPM: URL und Prüfsumme in `packaging/linux/package.sh` ändern; GitHub zeigt die SHA-256 jeder Release-Datei an.

## Offen

- **Windows-Konsole von Hand prüfen:** Das Release-Programm ist unter Windows ein GUI-Programm (`windows_subsystem` in `crates/strax-app/src/main.rs`) und öffnet kein Konsolenfenster mehr. Ausgaben fürs Terminal (`--help`, `--version`, Aufruffehler, `--verbose`, `--bench-startup`) bindet `crates/strax-app/src/console.rs` an die Konsole des aufrufenden Terminals; in eine Datei oder Pipe umgeleitete Ausgaben bleiben dort. Die CI prüft nur die Pipe (`$(strax.exe --version)` im Job „Windows“). Start aus dem Startmenü, per Doppelklick, über „Öffnen mit“ und die Ausgabe in cmd und PowerShell mit dem MSI von 0.1.0 auf einem Windows-Rechner prüfen; ebenso, dass Deinstallieren den Startmenü-Eintrag, den `PATH`-Eintrag und „Öffnen mit“ wieder entfernt.
- **AppImage-Aufschlag:** Laut Konzept zu messen und zu dokumentieren (FUSE-Mount beim Start); noch nicht gemessen.
- **Weitere Pakete:** Windows auf ARM64 (wasmtime und Winch dort ungeprüft), Flatpak und Homebrew. Für die offiziellen Homebrew-Casks braucht die App eine Notarisierung.
