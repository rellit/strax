# Kontaktformular

Das Impressum braucht neben der E-Mail-Adresse eine zweite elektronische Kontaktmöglichkeit. Dafür hat die Website ein Kontaktformular unter `/contact/`. GitHub Pages kann keine Formulare annehmen, deshalb läuft dahinter ein kleiner Dienst auf Tims Server unter `timhaller.de`: das Kontakt-Relay in `site/contact-relay/`. Es prüft den Spamschutz und die Mengenbegrenzung und schickt die Nachricht als Mail weiter. Es speichert nichts.

Das Relay ist ein eigenes Cargo-Projekt, kein Mitglied des Strax-Workspace, und hat mit dem Editor nichts zu tun. Die Rechtstexte dazu stehen auf der Website unter `/impressum/` und `/datenschutz/`.

## Ablauf

1. Die Seite `/contact/` lädt das ALTCHA-Widget von strax-edit.dev selbst, ohne Anfrage an Dritte. Bis zum Absenden spricht sie nicht mit timhaller.de.
2. Beim Absenden holt das Widget `GET https://timhaller.de/api/contact/challenge` und löst die Aufgabe (Proof of Work, etwa eine Sekunde).
3. Das Skript der Seite (`site/src/scripts/contact-form.ts`) schickt `POST /api/contact/message` mit JSON: `name` (optional), `email`, `message` und `altcha` (die Lösung).
4. Das Relay prüft der Reihe nach: Herkunft (`Origin`), Mengenbegrenzung des Absenders, Felder, Lösung, ob die Lösung schon benutzt wurde, und die Tagesgrenze für alle Absender. Danach schickt es die Mail an Tim, mit der Adresse des Absenders als `Reply-To`. Die IP-Adresse steht nicht in der Mail.
5. Antwort `204` bei Erfolg, sonst ein Fehlercode als JSON (`{"error": "…"}`), den die Seite als Satz anzeigt.

| Code | Status | Bedeutung |
| --- | --- | --- |
| `unknown_origin` | 403 | Seite steht nicht unter `origins` in der Konfiguration |
| `rate_limited` | 429 | Absender über seiner Grenze; Wartezeit in `Retry-After` und `retry_after` |
| `invalid_request` | 400 | kein gültiges JSON |
| `invalid_name`, `invalid_email`, `invalid_message` | 400 | Feld zu lang, leer oder mit Steuerzeichen |
| `altcha_expired`, `altcha_invalid`, `altcha_used` | 403 | Lösung abgelaufen, falsch oder schon benutzt |
| `busy` | 503 | Tagesgrenze für alle Absender erreicht |
| `mail_failed` | 502 | Mailserver hat die Nachricht nicht angenommen |

### ALTCHA

Das Widget (npm `altcha` 3.8.0, MIT) und das Relay sprechen das Protokoll v2 von ALTCHA mit PBKDF2/SHA-256. Das Relay ist eine eigene Implementierung in Rust (`src/altcha.rs`), geprüft gegen einen Schlüssel, den die Referenzbibliothek `altcha-lib` 2.10.0 berechnet hat:

- Der Server zieht einen Zähler aus `counter_min..=counter_max` und leitet daraus einen Schlüssel ab: PBKDF2 über 16 Byte Nonce plus Zähler (u32, Big Endian), 16 Byte Salz, `cost` Iterationen, 32 Byte. Der Browser bekommt die ersten 16 Byte des Schlüssels als `keyPrefix` und sucht den Zähler.
- Zur Prüfung braucht das Relay keinen Zustand: Die Parameter tragen eine HMAC-Signatur, der Schlüssel eine zweite (`keySignature`). Beide Schlüssel sind zufällig und leben nur im Speicher; ein Neustart macht offene Aufgaben ungültig.
- Damit eine Lösung nur einmal zählt, merkt sich das Relay die Nonce bis zum Ablauf der Aufgabe.
- Das Widget sammelt keine Maus- und Tastenereignisse (`humanInteractionSignature: false`) und setzt kein Cookie.

**Aufwand, gemessen am 5. Dezember 2026:** mit den Vorgaben (`cost = 1000`, Zähler 5000 bis 10000) 0,8 bis 1,4 s je Aufgabe, zwölf Läufe in zwei Durchgängen in Chromium 158 ohne Fenster (Playwright) auf einem Cloud-Container mit vier Kernen; das ganze Absenden vom Klick bis zur Antwort 1,1 bis 1,5 s. Auf Telefonen dauert es länger.

### Mengenbegrenzung

Gleitende Fenster je Absender. Ein Absender ist eine IPv4-Adresse oder ein IPv6-/64-Netz, gespeichert nur als HMAC mit einem zufälligen Schlüssel je Prozess und nur im Speicher. Alle zehn Minuten fallen Absender weg, deren Ereignisse aus allen Fenstern heraus sind.

| Grenze | Vorgabe |
| --- | --- |
| Aufgaben je Absender | 10 je Minute, 60 je Stunde |
| Nachrichten je Absender | 3 je Stunde, 10 je Tag |
| Nachrichten aller Absender | 100 je Tag |

Hinter Apache kommt jede Anfrage von `127.0.0.1`. Mit `trust_forwarded_for = true` nimmt das Relay dann den letzten Eintrag aus `X-Forwarded-For`, den Apache selbst anhängt; Einträge davor kann der Browser fälschen und zählen nicht. Kommt eine Anfrage nicht von Loopback, gilt ihre eigene Adresse.

## Auf timhaller.de einrichten

Die Schritte kann nur Tim erledigen. Annahmen: Linux mit systemd und Apache 2.4, die Seite timhaller.de läuft dort schon mit HTTPS.

1. **Programm bauen.** Entweder auf dem Server mit Rust (`cargo build --release --locked` in `site/contact-relay`, Ergebnis in `target/release/contact-relay`), oder das statische Programm aus der CI nehmen: *Actions › Contact relay*, Artefakt `contact-relay-x86_64-linux` (läuft auf jedem x86_64-Linux, unabhängig von der glibc).

   ```sh
   sudo install -m 0755 contact-relay /usr/local/bin/contact-relay
   ```

2. **Mail-Zugang.** Ein SMTP-Postfach zum Versenden anlegen, etwa `kontakt@timhaller.de` beim Mail-Anbieter von timhaller.de. Läuft auf dem Server schon ein Mailserver (Postfix), geht stattdessen `[mail.sendmail]`; dann in der systemd-Unit `NoNewPrivileges` und `RestrictSUIDSGID` prüfen, weil `sendmail` von Postfix setgid läuft. Damit die Mails nicht im Spam landen: Der Absender (`from`) muss zur Domain des SMTP-Zugangs passen, SPF und DKIM der Domain müssen den Server des Anbieters erlauben.

3. **Konfiguration.** `site/contact-relay/deploy/contact-relay.toml` nach `/etc/contact-relay/contact-relay.toml` kopieren und `[mail.smtp]` mit Host, Port, Verschlüsselung und Benutzer füllen (`smtp.example.org` ist ein Platzhalter). Das Passwort gehört nicht in diese Datei:

   ```sh
   sudo install -d -m 0755 /etc/contact-relay
   sudo install -m 0644 contact-relay.toml /etc/contact-relay/
   sudo install -m 0600 contact-relay.env.example /etc/contact-relay/contact-relay.env
   sudoedit /etc/contact-relay/contact-relay.env   # CONTACT_RELAY_SMTP_PASSWORD=…
   ```

4. **Dienst.** `deploy/contact-relay.service` nach `/etc/systemd/system/` kopieren, dann:

   ```sh
   sudo systemctl daemon-reload
   sudo systemctl enable --now contact-relay
   systemctl status contact-relay        # "listening on 127.0.0.1:8787"
   curl http://127.0.0.1:8787/health     # ok
   ```

   Die Unit lässt das Programm als wechselnden Benutzer ohne Rechte laufen (`DynamicUser`) und sperrt fast alles andere (`systemd-analyze security`: 1,4).

5. **Apache.** Den Block aus `deploy/apache-contact-relay.conf` in den `<VirtualHost *:443>` von timhaller.de setzen. Er leitet `/api/contact/` an `127.0.0.1:8787` weiter. Rewrite-Regeln der Seite dürfen diesen Pfad nicht umschreiben, und `Access-Control-*`-Header setzt nur das Relay.

   ```sh
   sudo a2enmod proxy proxy_http
   sudo apachectl configtest && sudo systemctl reload apache2
   curl https://timhaller.de/api/contact/health   # ok
   ```

6. **Ausprobieren.** Auf strax-edit.dev/contact/ eine Nachricht schicken; sie kommt mit dem Betreff „[Strax] Nachricht von …“ an. Eine Antwort auf die Mail geht an den Absender.

### Andere Seiten

Das Relay kann Formulare mehrerer Seiten annehmen: je Seite ein `[[site]]`-Block mit eigenen `origins`, Empfänger und Betreff-Präfix. Erlaubt sind nur die aufgezählten Origins; `https://rellit.github.io` steht drin, solange die Seite auch dort erreichbar ist.

### Pflege

- **Logs:** `journalctl -u contact-relay`. Das Relay schreibt keine IP-Adressen und keine Inhalte, nur „forwarded a message for …“, Fehler des Mailservers und „daily limit for all senders reached“.
- **Grenzen und Aufwand:** in `/etc/contact-relay/contact-relay.toml`, danach `systemctl restart contact-relay`.
- **Updates:** neues Programm installieren und den Dienst neu starten. Offene Aufgaben werden dabei ungültig; wer gerade absendet, sieht „The spam check did not pass“ und schickt noch einmal.
- **Abhängigkeiten:** `docs/DEPENDENCIES.md`, Abschnitt „Kontakt-Relay“. Die CI prüft Lizenzen und Sicherheitsmeldungen (`.github/workflows/contact-relay.yml`).

## Lokal ausprobieren

Mit `[mail.file]` statt SMTP landen die Mails als `.eml` in einem Ordner:

```toml
listen = "127.0.0.1:8787"

[mail]
from = "Kontaktformular <kontakt@example.org>"

[mail.file]
directory = "/tmp/mails"

[[site]]
name = "strax-edit.dev"
origins = ["http://localhost:4321"]
to = "Tim <tim@example.org>"
subject_prefix = "[Strax]"
```

```sh
cd site/contact-relay && cargo run -- /pfad/zu/test.toml
cd site && PUBLIC_CONTACT_ENDPOINT=http://localhost:8787 npm run build && npm run preview
```

`http://localhost` gilt im Browser als sichere Umgebung, das Widget arbeitet dort wie unter HTTPS.

Tests: `cargo test` in `site/contact-relay` (Einheitentests und HTTP-Tests mit Mails in Dateien).

## Was nur Tim prüfen kann

- Einrichtung auf dem Server nach den Schritten oben, besonders Apache-Weiterleitung, SMTP-Zugang und ob die Mails ankommen und nicht im Spam landen.
- Absenden auf einem Telefon: wie lange die Prüfung dort dauert.
- Ob die Datenschutzerklärung zu den tatsächlichen Einstellungen passt: Löschfrist der Apache-Logs (7 Tage), Mail-Anbieter des Postfachs (falls nicht auf dem eigenen Server, gehört er in Ziffer 5 als Empfänger), Vertrag mit ispOne nach Art. 28 DSGVO.
