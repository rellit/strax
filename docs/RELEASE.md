# Releases

Wie aus einem Tag die Pakete für Windows, macOS und Linux werden und wie sie ins AUR und zu winget kommen. Die Paketquellen (winget, AUR) gehören laut `docs/KONZEPT-LANG.md` zu Phase 3; Tim hat sie am 4. Dezember 2026 vorgezogen.

## Was ein Release enthält

`.github/workflows/release.yml` baut auf GitHub-Runnern und hängt alles an einen **Entwurf** eines GitHub-Releases:

| Datei | System | Inhalt |
| --- | --- | --- |
| `strax-<v>-windows-x86_64.msi` | Windows 10/11 | Installer für alle Benutzer nach `Program Files\Strax`: Startmenü, `PATH`, „Öffnen mit“ und Standard-Apps für Text- und Quelldateien (übernimmt keinen Dateityp). Taugt für winget |
| `strax-<v>-windows-x86_64.zip` | Windows | portabel: `strax.exe`, `grammars\`, Lizenzen |
| `strax-<v>-macos-universal.dmg` | macOS 11+ | `Strax.app` mit einem Programm für Apple silicon und Intel; steht in „Öffnen mit“ für Text- und Quelldateien (übernimmt keinen Dateityp) |
| `strax-<v>-linux-<arch>.AppImage` (+ `.zsync`) | Linux x86_64, aarch64 | läuft ohne Installation; die `.zsync`-Datei erlaubt Updates mit AppImageUpdate oder Gear Lever |
| `strax-<v>-linux-<arch>.tar.xz` | Linux x86_64, aarch64 | portabel; Grundlage für `strax-bin` im AUR |
| `SHA256SUMS` | – | Prüfsummen aller Dateien |

Jedes Paket enthält die Grammatiken und `THIRD-PARTY-LICENSES.html` (`cargo about generate about.hbs`). Die Grammatiken sind WebAssembly und auf allen Systemen gleich; der erste Job baut sie einmal unter Linux. Wo das Programm sie findet, legt `grammar_roots` in `crates/strax-app/src/paths.rs` fest:

| Paket | Programm | Grammatiken |
| --- | --- | --- |
| MSI, ZIP | `strax.exe` | `grammars\` daneben |
| DMG | `Strax.app/Contents/MacOS/strax` | `Strax.app/Contents/Resources/grammars` |
| AppImage, tar.xz, AUR | `bin/strax` bzw. `/usr/bin/strax` | `share/strax/grammars` bzw. `/usr/share/strax/grammars` |

Symbolische Links auf das Programm löst `grammar_roots` auf; ein Link wie `/usr/local/bin/strax` → `/Applications/Strax.app/Contents/MacOS/strax` findet also die Grammatiken im Bundle.

**macOS, Dateien aus dem Finder:** Doppelklick, „Öffnen mit“ und Ablegen auf dem Dock-Symbol übergeben Dateien als Apple Event, nicht als Argument. `crates/strax-app/src/open_documents.rs` nimmt es an, beim Start wie bei laufendem Strax; die Dateien öffnen wie die einer zweiten Instanz. Welche Dateien Strax in „Öffnen mit“ anbietet, steht in `packaging/macos/Info.plist` (`CFBundleDocumentTypes`): die Systemtypen für Text, Quelltext, Skripte, JSON, XML, HTML, YAML, CSV/TSV und Logs, dazu dieselben Endungen wie im MSI. Auf einem echten Mac ist das noch nicht geprüft.

Unter Windows ist das Release-Programm ein GUI-Programm: Aus Startmenü, Explorer oder „Öffnen mit“ gestartet, erscheint kein Konsolenfenster. Im Terminal antworten `strax --help` und `strax --version` trotzdem, aber cmd und PowerShell warten nicht auf GUI-Programme: Die Eingabeaufforderung steht schon da, bevor die Ausgabe erscheint, Enter holt eine neue. Wer warten will, schreibt `start /wait strax --help` (cmd) oder `strax --help | Out-Host` (PowerShell); Git Bash wartet von sich aus. Debug-Builds bleiben Konsolenprogramme.

Linux wird auf Ubuntu 22.04 gebaut und läuft damit ab glibc 2.35. Das Programm lädt X11, Wayland und D-Bus erst zur Laufzeit; gelinkt sind nur glibc und libgcc.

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
5. *Publish release*. Das startet `.github/workflows/publish.yml`: AUR und winget, soweit eingerichtet. Pre-Releases gehen nicht ins AUR und nicht zu winget.

Läuft der Workflow für einen Tag erneut, ersetzt er die Dateien des Entwurfs; ein veröffentlichtes Release fasst er nicht an.

**Probelauf:** *Actions › Release › Run workflow* baut alle Pakete aus dem gewählten Branch, ohne Release; die Pakete liegen als Artefakte am Lauf. Nach Änderungen unter `packaging/` oder an `release.yml` vor dem nächsten Tag damit prüfen: Bei 0.1.0 scheiterte das MSI erst nach dem Tag, zweimal an der WiX-Prüfung, und der Tag musste zweimal versetzt werden.

## AUR

Zwei Pakete, beide aus `packaging/aur/`:

- `strax` baut den Tag aus den Quellen (Rust, clang, lld), samt Grammatiken und den Tests von `strax-core`.
- `strax-bin` nimmt das `tar.xz` des Releases, für x86_64 und aarch64.

`packaging/aur/publish.sh` setzt `pkgver`, `pkgrel` und die Prüfsummen, baut das Paket zur Probe in einem Arch-Linux-Container, prüft es mit namcap, schreibt `.SRCINFO` und pusht ins AUR. Ein Paket, das es im AUR noch nicht gibt, legt der erste Push an. Ändert sich nur das PKGBUILD einer schon veröffentlichten Version, erhöht das Skript `pkgrel`. Änderungen am Paket gehören in `packaging/aur/`, nicht ins AUR-Repository; *Actions › Publish › Run workflow* mit dem Tag veröffentlicht sie mit den Dateien des gewählten Branches.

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

## winget

winget nimmt neue Pakete nur über einen Pull Request an `microsoft/winget-pkgs` auf. Die erste Version reicht Tim von Hand ein, danach übernimmt `publish.yml`:

1. Nach dem ersten veröffentlichten Release das Manifest erzeugen und einreichen, z. B. mit `wingetcreate new <URL des MSI>` oder `komac new`. Vorschlag für die Kennung: `rellit.Strax` (Herausgeber im MSI ist „rellit“).
2. Nach der Aufnahme `microsoft/winget-pkgs` unter dem Konto `rellit` forken.
3. Einen klassischen Personal Access Token mit den Scopes `public_repo` und `workflow` anlegen (feingranulare Tokens kann die Action nicht) und als Secret `WINGET_TOKEN` speichern.
4. Variable `WINGET_IDENTIFIER` auf die Kennung setzen.

Ab dann öffnet jedes veröffentlichte Release einen Pull Request mit der neuen Version (Action `vedantmgoyal9/winget-releaser`, die Komac benutzt).

Das MSI ist dafür gebaut: fester `UpgradeCode` in `packaging/windows/strax.wxs` (nie ändern), neuer `ProductCode` je Version, stille Installation mit `msiexec /i … /qn`. Ein neues MSI ersetzt das alte, auch bei gleicher Zahl (`0.2.0` nach `0.2.0-rc.1`).

## Signieren

Ohne Signatur warnen Windows (SmartScreen) und macOS (Gatekeeper) beim ersten Start; der Text des Releases sagt, wie man trotzdem startet. Laut Konzept ist Code-Signierung vor 1.0 zu klären.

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
| cargo-about | 0.9.3 | `THIRD-PARTY-LICENSES.html`, wie lokal |

Neue Versionen von appimagetool und Laufzeit: URL und Prüfsumme in `packaging/linux/package.sh` ändern; GitHub zeigt die SHA-256 jeder Release-Datei an.

## Offen

- **Windows-Konsole von Hand prüfen:** Das Release-Programm ist unter Windows ein GUI-Programm (`windows_subsystem` in `crates/strax-app/src/main.rs`) und öffnet kein Konsolenfenster mehr. Ausgaben fürs Terminal (`--help`, `--version`, Aufruffehler, `--verbose`, `--bench-startup`) bindet `crates/strax-app/src/console.rs` an die Konsole des aufrufenden Terminals; in eine Datei oder Pipe umgeleitete Ausgaben bleiben dort. Die CI prüft nur die Pipe (`$(strax.exe --version)` im Job „Windows“). Start aus dem Startmenü, per Doppelklick, über „Öffnen mit“ und die Ausgabe in cmd und PowerShell mit dem MSI von 0.1.0 auf einem Windows-Rechner prüfen; ebenso, dass Deinstallieren den Startmenü-Eintrag, den `PATH`-Eintrag und „Öffnen mit“ wieder entfernt.
- **AppImage-Aufschlag:** Laut Konzept zu messen und zu dokumentieren (FUSE-Mount beim Start); noch nicht gemessen.
- **Weitere Pakete:** Windows auf ARM64 (wasmtime und Winch dort ungeprüft), `.deb` und `.rpm` (laut Konzept der Hauptweg unter Linux), Flatpak und Homebrew. Für die offiziellen Homebrew-Casks braucht die App eine Notarisierung.
