//! The configuration file, and its checks.

use std::fmt;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;

use lettre::message::Mailbox;
use serde::Deserialize;

use crate::altcha::Difficulty;
use crate::rate_limit::Rule;

/// Everything the service needs to run, checked.
#[derive(Debug, Clone)]
pub struct Settings {
    /// Address the HTTP server listens on, normally a loopback address
    /// behind the web server.
    pub listen: SocketAddr,
    /// Whether the client address is taken from the last entry of
    /// `X-Forwarded-For` when the request comes from a loopback address.
    pub trust_forwarded_for: bool,
    /// Work per challenge.
    pub difficulty: Difficulty,
    /// How long a challenge stays valid.
    pub challenge_lifetime: Duration,
    /// Limits per sender for fetching challenges.
    pub challenge_rules: Vec<Rule>,
    /// Limits per sender for sending messages.
    pub message_rules: Vec<Rule>,
    /// Limit on challenges for all senders together, against floods from
    /// many addresses.
    pub total_challenge_rules: Vec<Rule>,
    /// Limit on messages from all senders together.
    pub total_rules: Vec<Rule>,
    /// Fewest words a message needs.
    pub min_words: usize,
    /// How mails leave the server.
    pub transport: Transport,
    /// The websites whose forms may post here.
    pub sites: Vec<Site>,
}

/// A website with a contact form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    /// Name used in the mail, such as `strax-edit.dev`.
    pub name: String,
    /// Origins (`https://host`) whose pages may use the form.
    pub origins: Vec<String>,
    /// Sender of the forwarded mails, an address of the site's own domain.
    pub from: Mailbox,
    /// Who receives the messages.
    pub to: Mailbox,
    /// Put in front of the subject, such as `[Strax]`.
    pub subject_prefix: String,
}

/// How mails leave the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Transport {
    /// Through an SMTP server.
    Smtp {
        /// Host name of the server.
        host: String,
        /// Port, if not the usual one for `security`.
        port: Option<u16>,
        /// How the connection is encrypted.
        security: SmtpSecurity,
        /// Login name, if the server wants one; the password comes from
        /// `CONTACT_RELAY_SMTP_PASSWORD`.
        user: Option<String>,
    },
    /// Through the local mail server's `sendmail` command.
    Sendmail {
        /// Path of the command, if not `sendmail` on the `PATH`.
        command: Option<PathBuf>,
    },
    /// Into `.eml` files, for trying the service out.
    File {
        /// Folder for the files.
        directory: PathBuf,
    },
}

/// Encryption of the SMTP connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SmtpSecurity {
    /// TLS from the start, usually port 465.
    Tls,
    /// Plain connection upgraded with STARTTLS, usually port 587.
    Starttls,
    /// No encryption, usually port 25. Only for the mail server on the same
    /// machine, where nothing leaves the loopback interface.
    None,
}

/// Why the configuration cannot be used.
#[derive(Debug)]
pub enum ConfigError {
    /// The file could not be read.
    Read(PathBuf, std::io::Error),
    /// The file is not valid TOML or has unknown or missing keys.
    Parse(String),
    /// A value is not usable.
    Invalid(String),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(path, error) => write!(formatter, "cannot read {}: {error}", path.display()),
            Self::Parse(message) => write!(formatter, "configuration: {message}"),
            Self::Invalid(message) => write!(formatter, "configuration: {message}"),
        }
    }
}

impl std::error::Error for ConfigError {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    listen: SocketAddr,
    #[serde(default)]
    trust_forwarded_for: bool,
    #[serde(default)]
    altcha: AltchaSection,
    #[serde(default)]
    limits: LimitSection,
    #[serde(default)]
    message: MessageSection,
    mail: MailSection,
    #[serde(default, rename = "site")]
    sites: Vec<SiteSection>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, default)]
struct AltchaSection {
    cost: u32,
    counter_min: u32,
    counter_max: u32,
    expires_after_minutes: u64,
}

impl Default for AltchaSection {
    fn default() -> Self {
        // About one second of work for the widget: 0.8 to 1.4 s per
        // challenge, twelve runs in headless Chromium 158 on four cores
        // (docs/KONTAKT.md). Phones take longer.
        Self {
            cost: 1_000,
            counter_min: 5_000,
            counter_max: 10_000,
            // The form fetches the challenge when it is sent, so it is
            // solved within seconds; minutes leave room for slow phones.
            expires_after_minutes: 5,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, default)]
struct LimitSection {
    challenges_per_minute: usize,
    challenges_per_hour: usize,
    messages_per_hour: usize,
    messages_per_day: usize,
    challenges_per_minute_all_senders: usize,
    messages_per_day_all_senders: usize,
}

impl Default for LimitSection {
    fn default() -> Self {
        // ALTCHA is the spam check; these limits only cap what one network
        // or a flood from many can do. Per sender they leave room for a few
        // tries and for several people behind one address (carrier NAT).
        Self {
            challenges_per_minute: 10,
            challenges_per_hour: 60,
            messages_per_hour: 5,
            messages_per_day: 20,
            // A challenge costs one key derivation (cost iterations); this
            // keeps a flood from many addresses to a fraction of one core.
            challenges_per_minute_all_senders: 300,
            messages_per_day_all_senders: 1_000,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, default)]
struct MessageSection {
    min_words: usize,
}

impl Default for MessageSection {
    fn default() -> Self {
        // The form is for real requests. Bots that solve the proof of work
        // in a real browser send a single random word (docs/KONTAKT.md);
        // "Gibt es Strax für Linux?" already has five.
        Self { min_words: 5 }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MailSection {
    smtp: Option<SmtpSection>,
    sendmail: Option<SendmailSection>,
    file: Option<FileSection>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SmtpSection {
    host: String,
    port: Option<u16>,
    security: SmtpSecurity,
    user: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SendmailSection {
    command: Option<PathBuf>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileSection {
    directory: PathBuf,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SiteSection {
    name: String,
    origins: Vec<String>,
    from: String,
    to: String,
    subject_prefix: String,
}

const MINUTE: Duration = Duration::from_secs(60);
const HOUR: Duration = Duration::from_secs(60 * 60);
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

impl Settings {
    /// Reads and checks the configuration file at `path`.
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| ConfigError::Read(path.to_owned(), error))?;
        Self::parse(&text)
    }

    /// Checks a configuration given as TOML text.
    pub fn parse(text: &str) -> Result<Self, ConfigError> {
        let file: File =
            toml::from_str(text).map_err(|error| ConfigError::Parse(error.to_string()))?;
        let altcha = file.altcha;
        if altcha.cost == 0 || altcha.counter_min > altcha.counter_max {
            return Err(invalid(
                "altcha needs cost > 0 and counter_min <= counter_max",
            ));
        }
        if altcha.expires_after_minutes == 0 {
            return Err(invalid("altcha.expires_after_minutes must be above 0"));
        }
        if file.sites.is_empty() {
            return Err(invalid("at least one [[site]] is needed"));
        }
        let limits = file.limits;
        Ok(Self {
            listen: file.listen,
            trust_forwarded_for: file.trust_forwarded_for,
            difficulty: Difficulty {
                cost: altcha.cost,
                counter_min: altcha.counter_min,
                counter_max: altcha.counter_max,
            },
            challenge_lifetime: MINUTE
                * u32::try_from(altcha.expires_after_minutes)
                    .map_err(|_| invalid("altcha.expires_after_minutes is too large"))?,
            challenge_rules: vec![
                rule(limits.challenges_per_minute, MINUTE),
                rule(limits.challenges_per_hour, HOUR),
            ],
            message_rules: vec![
                rule(limits.messages_per_hour, HOUR),
                rule(limits.messages_per_day, DAY),
            ],
            total_challenge_rules: vec![rule(limits.challenges_per_minute_all_senders, MINUTE)],
            total_rules: vec![rule(limits.messages_per_day_all_senders, DAY)],
            min_words: file.message.min_words,
            transport: transport(file.mail)?,
            sites: file.sites.into_iter().map(site).collect::<Result<_, _>>()?,
        })
    }
}

fn rule(limit: usize, window: Duration) -> Rule {
    Rule { limit, window }
}

fn invalid(message: &str) -> ConfigError {
    ConfigError::Invalid(message.to_owned())
}

fn mailbox(key: &str, value: &str) -> Result<Mailbox, ConfigError> {
    value
        .parse()
        .map_err(|error| ConfigError::Invalid(format!("{key}: {error}")))
}

fn transport(mail: MailSection) -> Result<Transport, ConfigError> {
    match (mail.smtp, mail.sendmail, mail.file) {
        (Some(smtp), None, None) => {
            if smtp.security == SmtpSecurity::None && !is_loopback(&smtp.host) {
                return Err(invalid(
                    "mail.smtp.security = \"none\" is only allowed for localhost",
                ));
            }
            Ok(Transport::Smtp {
                host: smtp.host,
                port: smtp.port,
                security: smtp.security,
                user: smtp.user,
            })
        }
        (None, Some(sendmail), None) => Ok(Transport::Sendmail {
            command: sendmail.command,
        }),
        (None, None, Some(file)) => Ok(Transport::File {
            directory: file.directory,
        }),
        _ => Err(invalid(
            "exactly one of [mail.smtp], [mail.sendmail] and [mail.file] is needed",
        )),
    }
}

/// Whether `host` names this machine, so that a connection to it never
/// leaves the loopback interface.
fn is_loopback(host: &str) -> bool {
    host == "localhost"
        || host
            .trim_start_matches('[')
            .trim_end_matches(']')
            .parse::<std::net::IpAddr>()
            .is_ok_and(|address| address.is_loopback())
}

fn site(section: SiteSection) -> Result<Site, ConfigError> {
    if section.origins.is_empty() {
        return Err(ConfigError::Invalid(format!(
            "site {} needs at least one origin",
            section.name
        )));
    }
    for origin in &section.origins {
        let well_formed = (origin.starts_with("https://") || origin.starts_with("http://"))
            && !origin.ends_with('/')
            && origin
                .split("://")
                .nth(1)
                .is_some_and(|host| !host.contains('/'));
        if !well_formed {
            return Err(ConfigError::Invalid(format!(
                "origin {origin} must look like https://host, without path or slash"
            )));
        }
    }
    Ok(Site {
        from: mailbox(&format!("site {} from", section.name), &section.from)?,
        to: mailbox(&format!("site {} to", section.name), &section.to)?,
        name: section.name,
        origins: section.origins,
        subject_prefix: section.subject_prefix,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMAL: &str = r#"
        listen = "127.0.0.1:8787"

        [mail.file]
        directory = "/tmp/mails"

        [[site]]
        name = "strax-edit.dev"
        origins = ["https://strax-edit.dev"]
        from = "Kontaktformular <contactform@example.org>"
        to = "Tim <tim@example.org>"
        subject_prefix = "[Strax]"
    "#;

    #[test]
    fn a_minimal_configuration_gets_the_defaults() {
        let settings = Settings::parse(MINIMAL).unwrap();
        assert_eq!(settings.difficulty.cost, 1_000);
        assert_eq!(settings.challenge_lifetime, MINUTE * 5);
        assert_eq!(settings.message_rules, [rule(5, HOUR), rule(20, DAY)]);
        assert_eq!(settings.total_rules, [rule(1_000, DAY)]);
        assert_eq!(settings.total_challenge_rules, [rule(300, MINUTE)]);
        assert_eq!(settings.min_words, 5);
        assert_eq!(settings.sites[0].to.email.to_string(), "tim@example.org");
        assert_eq!(
            settings.sites[0].from.email.to_string(),
            "contactform@example.org"
        );
        assert!(!settings.trust_forwarded_for);
    }

    #[test]
    fn the_word_minimum_can_be_set() {
        let text = MINIMAL.replace(
            "[mail.file]",
            "[message]\n        min_words = 3\n\n        [mail.file]",
        );
        assert_eq!(Settings::parse(&text).unwrap().min_words, 3);
    }

    #[test]
    fn two_transports_are_refused() {
        let text = MINIMAL.replace("[mail.file]", "[mail.sendmail]\n[mail.file]");
        assert!(matches!(
            Settings::parse(&text),
            Err(ConfigError::Invalid(_))
        ));
    }

    #[test]
    fn an_origin_with_a_path_is_refused() {
        let text = MINIMAL.replace("https://strax-edit.dev\"", "https://strax-edit.dev/\"");
        assert!(matches!(
            Settings::parse(&text),
            Err(ConfigError::Invalid(_))
        ));
    }

    #[test]
    fn an_unknown_key_is_refused() {
        let text = MINIMAL.replace("listen =", "listn = 1\nlisten =");
        assert!(matches!(Settings::parse(&text), Err(ConfigError::Parse(_))));
    }

    #[test]
    fn a_configuration_without_sites_is_refused() {
        let text = MINIMAL.split("[[site]]").next().unwrap();
        assert!(matches!(
            Settings::parse(text),
            Err(ConfigError::Invalid(_))
        ));
    }

    fn with_smtp(host: &str, security: &str) -> String {
        MINIMAL.replace(
            "[mail.file]\n        directory = \"/tmp/mails\"",
            &format!("[mail.smtp]\n        host = \"{host}\"\n        security = \"{security}\""),
        )
    }

    #[test]
    fn smtp_without_encryption_and_login_works_for_localhost() {
        let settings = Settings::parse(&with_smtp("localhost", "none")).unwrap();
        assert_eq!(
            settings.transport,
            Transport::Smtp {
                host: "localhost".into(),
                port: None,
                security: SmtpSecurity::None,
                user: None,
            }
        );
        assert!(Settings::parse(&with_smtp("127.0.0.1", "none")).is_ok());
        assert!(Settings::parse(&with_smtp("[::1]", "none")).is_ok());
    }

    #[test]
    fn smtp_without_encryption_to_another_host_is_refused() {
        assert!(matches!(
            Settings::parse(&with_smtp("server1.example.org", "none")),
            Err(ConfigError::Invalid(_))
        ));
    }

    #[test]
    fn a_site_without_sender_is_refused() {
        let text = MINIMAL.replace("from = \"Kontaktformular <contactform@example.org>\"", "");
        assert!(matches!(Settings::parse(&text), Err(ConfigError::Parse(_))));
    }

    #[test]
    fn the_example_file_is_valid() {
        let text = include_str!("../deploy/contact-relay.toml");
        let settings = Settings::parse(text).unwrap();
        assert!(settings.trust_forwarded_for);
        assert!(matches!(
            settings.transport,
            Transport::Smtp {
                security: SmtpSecurity::None,
                user: None,
                ..
            }
        ));
        assert_eq!(settings.sites.len(), 3);
    }
}
