# Kontaktformular

Das Impressum braucht neben der E-Mail-Adresse eine zweite elektronische Kontaktmöglichkeit. Dafür haben vier Seiten ein Kontaktformular: strax-edit.dev (`/contact/`, deutsch `/de/kontakt/`), franko-mail.org (`/kontakt/`, englisch `/en/kontakt/`, Repository rellit/franko), timhaller.de und rellit.de. GitHub Pages kann keine Formulare annehmen, und auch die beiden anderen Seiten sind statisch. Dahinter läuft deshalb ein kleiner Dienst auf Tims Server (server1.timhaller.de, dort liegen timhaller.de und rellit.de): das Kontakt-Relay in `site/contact-relay/`. Es prüft den Spamschutz und die Grenzen und stellt die Nachricht zu. Es speichert nichts.

Das Relay ist ein eigenes Cargo-Projekt, kein Mitglied des Strax-Workspace, und hat mit dem Editor nichts zu tun. Die Rechtstexte stehen auf jeder Seite unter Impressum und Datenschutz.

| Seite | Formular schickt an | Absender der Nachricht | Empfänger |
| --- | --- | --- | --- |
| timhaller.de | `https://timhaller.de/api/contact` (eigene Domain) | contactform@timhaller.de | mail@timhaller.de |
| rellit.de | `https://rellit.de/api/contact` (eigene Domain) | contactform@rellit.de | info@rellit.de |
| strax-edit.dev | `https://rellit.de/api/contact` (fremde Domain, CORS) | contactform@strax-edit.dev | info@rellit.de |
| franko-mail.org | `https://rellit.de/api/contact` (fremde Domain, CORS) | contactform@franko-mail.org | info@rellit.de |

rellit.de ist auf dem Server eine Alias-Domain von timhaller.de; alle Nachrichten landen im Postfach mail@timhaller.de. Sie verlassen den Server nie. Die Seiten nennen neben dem Formular die E-Mail-Adresse aus der Tabelle; dass das Formular intern als Mail zustellt, schreiben sie nicht dazu.

## Ablauf

1. Beim Absenden holt das Skript der Seite (`site/src/scripts/contact-form.ts`, auf den anderen Seiten eine wörtliche Kopie) `GET <endpoint>/challenge`. Bis dahin spricht die Seite nicht mit dem Relay.
2. Es löst die Aufgabe in Web Workern mit dem Löser von ALTCHA (`altcha/lib`, Proof of Work, etwa eine Sekunde).
3. Es schickt `POST <endpoint>/message` mit JSON: `name` (optional), `email`, `message` und `altcha` (Base64 aus Aufgabe und Lösung, wie das ALTCHA-Widget es sendet).
4. Das Relay prüft der Reihe nach: Herkunft (`Origin`), ob der Absender noch Nachrichten frei hat, Felder, Lösung, ob die Lösung schon benutzt wurde, die Tagesgrenze für alle Absender. Erst dann zählt die Nachricht gegen die Grenzen; ein Tippfehler verbraucht also keine. Danach stellt es die Nachricht per SMTP an den Postfix auf demselben Server zu, mit der Adresse des Absenders als `Reply-To`. Die IP-Adresse steht nicht darin.
5. Antwort `204` bei Erfolg, sonst ein Fehlercode als JSON (`{"error": "…"}`), den die Seite als Satz anzeigt.

| Code | Status | Bedeutung |
| --- | --- | --- |
| `unknown_origin` | 403 | Seite steht nicht unter `origins`; Nachrichten ohne `Origin` werden immer abgewiesen |
| `rate_limited` | 429 | Absender über einer Grenze |
| `busy` | 503 | Grenze für alle Absender erreicht (Aufgaben je Minute oder Nachrichten je Tag) |
| `invalid_request` | 400 | kein gültiges JSON |
| `invalid_name`, `invalid_email`, `invalid_message` | 400 | Feld zu lang, leer oder mit Steuerzeichen |
| `too_few_words` | 400 | Nachricht mit weniger als `min_words` Wörtern; die Antwort nennt `min_words` |
| `altcha_expired`, `altcha_invalid`, `altcha_used` | 403 | Lösung abgelaufen, falsch oder schon benutzt |
| `mail_failed` | 502 | Mailserver hat die Nachricht nicht angenommen |

Bei `rate_limited` und `busy` enthält die Antwort außerdem `retry_after` (Sekunden bis zum nächsten Versuch, auch im Kopf `Retry-After`), `limit` und `window` (die Grenze: so viele Ereignisse je so viele Sekunden). Die Seite zeigt daraus, welche Grenze es war und ab wann es wieder geht („… You can send again at 14:32 (in 23 minutes).“), in einem gelben Hinweis unter dem Knopf, und sperrt den Knopf bis dahin.

Aufgaben gibt das Relay auch ohne `Origin` heraus, weil Browser keinen mitschicken, wenn eine Seite bei ihrer eigenen Domain anfragt (timhaller.de, rellit.de). Nachrichten brauchen immer einen bekannten `Origin`; den schicken Browser bei `POST` auch an die eigene Domain mit. CORS-Kopfzeilen bekommt nur eine bekannte fremde Seite.

### ALTCHA

Browser und Relay sprechen das Protokoll v2 von ALTCHA mit PBKDF2/SHA-256, beide mit den offiziellen Bibliotheken des Herstellers (MIT):

- **Relay:** Crate `altcha` 1.1 (`altcha-org/altcha-lib-rs`), eingebunden in `src/altcha.rs`. Bis zum 6. Dezember 2026 war das eine eigene Umsetzung; die Bibliothek gab es da schon, sie war bei der ersten Fassung übersehen worden.
- **Browser:** npm `altcha` 3.8.0, davon nur `solveChallengeWorkers` aus `altcha/lib` und der Worker `altcha/workers/pbkdf2`. Das sichtbare Widget (mit Svelte) wird nicht gebraucht: Das Skript holt die Aufgabe selbst und kann so jede Abweisung genau anzeigen.

Wie es funktioniert:

- Der Server zieht einen Zähler aus `counter_min..=counter_max` und leitet daraus einen Schlüssel ab: PBKDF2 über 16 Byte Nonce plus Zähler (u32, Big Endian), 16 Byte Salz, `cost` Iterationen, 32 Byte. Der Browser bekommt die ersten 16 Byte des Schlüssels als `keyPrefix` und sucht den Zähler.
- Zur Prüfung braucht das Relay keinen Zustand: Die Parameter tragen eine HMAC-Signatur, der Schlüssel eine zweite (`keySignature`). Beide Geheimnisse sind zufällig und leben nur im Speicher; ein Neustart macht offene Aufgaben ungültig.
- Damit eine Lösung nur einmal zählt, merkt sich das Relay die Nonce bis zum Ablauf der Aufgabe.
- Es werden keine Maus- und Tastenereignisse gesammelt und keine Cookies gesetzt.
- Ein Test (`the_library_derives_keys_like_altcha_lib`) prüft, dass die Rust-Bibliothek denselben Schlüssel ableitet wie die JavaScript-Referenz altcha-lib 2.10.0.

**Aufwand:** mit den Vorgaben (`cost = 1000`, Zähler 5000 bis 10000) am 5. Dezember 2026 0,8 bis 1,4 s je Aufgabe (zwölf Läufe, Chromium 158 ohne Fenster, vier Kerne); am 6. Dezember 2026 gegen den Server 0,96 und 1,37 s (zwei Läufe, Node.js mit demselben Löser auf einem Kern). Auf Telefonen dauert es länger.

### Mindestzahl an Wörtern

Am 8. und 9. Dezember 2026 kamen drei Nachrichten über timhaller.de, jede ein einziges Wort aus Zufallsbuchstaben („kkzgwAMcelCTgwfuDrfhH“), dazu ein Name aus Zufallsbuchstaben und eine Gmail-Adresse mit vielen Punkten. Die Logs zeigen einen Bot, der einen echten Chrome steuert: Er lädt Startseite und Kontaktseite, das Skript der Seite holt die Aufgabe und löst sie, nach drei bis vier Sekunden ist die Nachricht abgeschickt. Jeder Versuch kam von einem anderen Tor-Ausgang, die Grenzen je Absender greifen deshalb nicht. ALTCHA hat dabei richtig gearbeitet: Rechenarbeit macht Masse teuer, gegen wenige Nachrichten aus einem Browser hilft sie nicht.

Seitdem braucht eine Nachricht mindestens `min_words` Wörter (Vorgabe 5, Abschnitt `[message]`). Ein Wort ist, was zwischen Leerraum steht und mindestens einen Buchstaben oder eine Ziffer enthält; Satzzeichen allein zählen nicht. „Gibt es Strax für Linux?“ hat fünf. Das Formular ist für echte Anfragen da; wer zu kurz schreibt, liest auf der Seite, wie viele Wörter es braucht. Die Prüfung läuft mit den übrigen Feldern vor der Lösung und verbraucht keine Nachricht.

Passt sich der Bot an, wäre die nächste Stufe eine Zeitsperre: Der Bot schickt in derselben Sekunde ab, in der die Seite geladen ist. Tor-Ausgänge zu sperren hieße, auch Menschen auszusperren, die bewusst anonym schreiben.

### Grenzen

ALTCHA ist der Spamschutz. Die Grenzen begrenzen nur, was ein Netz oder eine Flut aus vielen Netzen anrichten kann, und sind so gewählt, dass ein Mensch sie praktisch nie trifft – auch nicht, wenn mehrere Leute hinter einer IPv4-Adresse sitzen (Carrier-NAT im Mobilfunk).

| Grenze | Wert | Wozu |
| --- | --- | --- |
| Aufgaben je Absender | 10 je Minute, 60 je Stunde | ein einzelnes Netz kann das Relay nicht beschäftigen |
| Nachrichten je Absender | 5 je Stunde, 20 je Tag | ein Netz kann das Postfach nicht fluten, auch wenn es die Rechenaufgaben löst |
| Aufgaben aller Absender | 300 je Minute | eine Aufgabe kostet eine Schlüsselableitung (1000 Iterationen); so bleibt eine Flut aus vielen Netzen bei einem Bruchteil eines Kerns |
| Nachrichten aller Absender | 1000 je Tag | eine verteilte Spamwelle kann das Postfach nicht fluten |

Ein Absender ist eine IPv4-Adresse oder ein IPv6-/64-Netz, gespeichert nur als HMAC mit einem zufälligen Schlüssel je Prozess und nur im Speicher. Alle Grenzen gelten für alle vier Seiten gemeinsam. Alle zehn Minuten fallen Absender weg, deren Ereignisse aus allen Fenstern heraus sind.

Hinter Apache kommt jede Anfrage von `127.0.0.1`. Mit `trust_forwarded_for = true` nimmt das Relay dann den letzten Eintrag aus `X-Forwarded-For`, den Apache selbst anhängt; Einträge davor kann der Browser fälschen und zählen nicht. Kommt eine Anfrage nicht von Loopback, gilt ihre eigene Adresse.

## Auf dem Server (eingerichtet am 6. Dezember 2026)

Server: server1.timhaller.de, Ubuntu 24.04, ISPConfig 3.3, Apache 2.4 mit `proxy_http`, Postfix und Dovecot.

1. **Programm:** statisch mit musl gebaut, unter `/usr/local/bin/contact-relay`. Lokal unter Linux geht das ohne musl-gcc, weil der C-Teil von ring mit dem normalen gcc baut:

   ```sh
   rustup target add x86_64-unknown-linux-musl
   CC_x86_64_unknown_linux_musl=gcc AR_x86_64_unknown_linux_musl=ar \
     cargo build --locked --release --target x86_64-unknown-linux-musl
   ```

   Alternativ das Artefakt `contact-relay-x86_64-linux` aus der CI (*Actions › Contact relay*).

2. **Konfiguration:** `deploy/contact-relay.toml` als `/etc/contact-relay/contact-relay.toml`. Die Mails gehen an `localhost:25` ohne Verschlüsselung und ohne Anmeldung: Postfix nimmt von `127.0.0.0/8` an (`mynetworks`), die Verbindung verlässt den Rechner nicht, und kein Passwort liegt irgendwo. `security = "none"` erlaubt das Relay nur für `localhost`, `127.0.0.1` und `::1`. Eine Datei `contact-relay.env` gibt es deshalb nicht; sie wäre nur für einen SMTP-Zugang mit Anmeldung nötig (`contact-relay.env.example`).

3. **Dienst:** `deploy/contact-relay.service` als `/etc/systemd/system/contact-relay.service`, aktiviert mit `systemctl enable --now contact-relay`. Er läuft als wechselnder Benutzer ohne Rechte (`DynamicUser`), darf nur mit Loopback sprechen (`IPAddressDeny=any`, `IPAddressAllow=localhost`) und ist auch sonst eng eingesperrt (`systemd-analyze security`: 1,2).

4. **Apache:** Der Block aus `deploy/apache-contact-relay.conf` steht im Feld „Apache-Direktiven“ der Websites timhaller.de und rellit.de in ISPConfig (*Sites › Website › Optionen*), angehängt an das, was dort schon stand. ISPConfig schreibt ihn bei jeder Erzeugung des Vhosts selbst wieder hinein; von Hand in `/etc/apache2/sites-available/*.vhost` geschrieben, wäre er beim nächsten Speichern im Panel weg. Eingetragen wurde er nicht über das Panel, sondern mit einem kleinen PHP-Skript als root, das dasselbe tut wie das Speichern im Panel (`$app->db->datalogUpdate('web_domain', …)` aus ISPConfigs eigener Bibliothek); den Vhost schreibt dann `server.sh` innerhalb einer Minute. Kopien der Vhosts von vorher: `/root/timhaller.de.vhost.before-contact-relay`, `/root/rellit.de.vhost.before-contact-relay`.

5. **Prüfen:**

   ```sh
   systemctl status contact-relay                      # "listening on 127.0.0.1:8787"
   curl https://timhaller.de/api/contact/health        # ok
   curl https://rellit.de/api/contact/health           # ok
   curl -H 'Origin: https://strax-edit.dev' -D - -o /dev/null https://rellit.de/api/contact/challenge
                                                       # 200, access-control-allow-origin
   curl -H 'Origin: https://franko-mail.org' -D - -o /dev/null https://rellit.de/api/contact/challenge
                                                       # ebenso
   ```

   Am 6. Dezember 2026 kamen zwei Testnachrichten (von strax-edit.dev über rellit.de und von timhaller.de) laut `/var/log/mail.log` im Posteingang von mail@timhaller.de an, nicht im Spam-Ordner.

### Weitere Seiten

Das Relay kann Formulare weiterer Seiten annehmen: je Seite ein `[[site]]`-Block mit eigenen `origins`, Absender, Empfänger und Betreff-Präfix. Liegt die Seite auf demselben Server, bekommt sie den Apache-Block in ihre Apache-Direktiven und schickt an ihre eigene Domain; sonst schickt sie an rellit.de wie strax-edit.dev und franko-mail.org. `https://rellit.github.io` steht für Strax drin, solange die Seite auch dort erreichbar ist.

franko-mail.org kam am 17. Dezember 2026 dazu: nur der `[[site]]`-Block und `systemctl restart contact-relay`, dazu die neue Beschreibung der Unit und `systemctl daemon-reload`. Einen Apache-Block braucht die Seite nicht, sie liegt wie Strax bei GitHub Pages. Die Dateien von vorher: `/etc/contact-relay/contact-relay.toml.before-franko`, `/root/contact-relay.service.before-franko`.

### Pflege

- **Logs:** `journalctl -u contact-relay`. Das Relay schreibt keine IP-Adressen und keine Inhalte, nur „forwarded a message for …“, Fehler des Mailservers und „daily limit for all senders reached“. Die Zustellung steht in `/var/log/mail.log` (Absender `contactform@…`).
- **Grenzen und Aufwand:** in `/etc/contact-relay/contact-relay.toml`, danach `systemctl restart contact-relay`. Ändern sich die Grenzen grundsätzlich, die Datenschutzerklärungen der vier Seiten prüfen; Zahlen nennen sie bewusst nicht.
- **Updates:** neues Programm installieren und den Dienst neu starten. Offene Aufgaben werden dabei ungültig; wer gerade absendet, sieht „The spam check did not pass“ und schickt noch einmal.
- **Abhängigkeiten:** `docs/DEPENDENCIES.md`, Abschnitt „Kontakt-Relay“. Die CI prüft Lizenzen und Sicherheitsmeldungen (`.github/workflows/contact-relay.yml`).
- **Logfiles von Apache:** ISPConfig hebt sie für timhaller.de und rellit.de 10 Tage auf (Feld `log_retention`); so steht es in den Datenschutzerklärungen.
- **Alias-Domains:** tim-haller.de und timherbst.de (je mit `www`) leiten seit dem 9. Dezember 2026 per 301 auf `https://timhaller.de/` weiter, mit Pfad und Abfrage. Eingestellt in ISPConfig an den Alias-Domains (Weiterleitungstyp `R=301,L`, Ziel `https://timhaller.de/`). Vorher zeigten sie die ganze Seite, und das Relay wies das Formular dort ab, weil es diese Herkunft nicht kennt.
- **Zertifikate (ISPConfig und acme.sh):** acme.sh hat sich am 7. Dezember 2026 selbst auf 3.1.8 aktualisiert und lehnt seitdem `--keylength ec-256` ohne `--force` ab. ISPConfig 3.3.0p3 fordert für ECDSA genau das an; scheitert die Ausstellung, schaltet ISPConfig Let's Encrypt für die Website ab und schreibt den Vhost ohne HTTPS. So geschehen am 9. Dezember 2026 für timhaller.de (15:45 bis etwa 15:47 UTC, behoben mit dem gesicherten Vhost). Seitdem steht der Signaturtyp für Let's Encrypt in der Server-Konfiguration auf RSA (`le_signature_type=RSA`, Reiter Web); acme.sh nimmt `--keylength 4096` an. Das Zertifikat von timhaller.de ist seitdem RSA 4096. rellit.de und darttraining.online haben noch ECDSA-Zertifikate; acme.sh verlängert sie Ende Dezember von selbst und stellt dabei auf ec-384 um, beim nächsten Speichern im Panel bekommen sie RSA. Die Server-Konfiguration nie über ISPConfigs `ini_parser` zurückschreiben: Er hängt fremde Abschnitte an und lässt leere Werte weg.

## Lokal ausprobieren

Mit `[mail.file]` statt SMTP landen die Mails als `.eml` in einem Ordner:

```toml
listen = "127.0.0.1:8788"

[mail.file]
directory = "/tmp/mails"

[[site]]
name = "strax-edit.dev"
origins = ["http://localhost:4321"]
from = "Kontaktformular <contactform@example.org>"
to = "Tim <tim@example.org>"
subject_prefix = "[Strax]"
```

```sh
cd site/contact-relay && cargo run -- /pfad/zu/test.toml
cd site && PUBLIC_CONTACT_ENDPOINT=http://localhost:8788 npm run build && npm run preview
```

`http://localhost` gilt im Browser als sichere Umgebung; WebCrypto und Worker arbeiten dort wie unter HTTPS. Mit `messages_per_hour = 1` unter `[limits]` lässt sich die Anzeige einer Grenze mit der zweiten Nachricht ausprobieren.

Tests: `cargo test` in `site/contact-relay` (Einheitentests und HTTP-Tests mit Mails in Dateien).

## Was nur Tim prüfen kann

- Absenden auf einem Telefon: wie lange die Prüfung dort dauert.
- Die beiden Testnachrichten vom 6. Dezember 2026 („Einrichtungstest“) im Posteingang löschen.
- Ob die Datenschutzerklärungen zu den tatsächlichen Einstellungen passen, und der Vertrag mit ispOne nach Art. 28 DSGVO.
