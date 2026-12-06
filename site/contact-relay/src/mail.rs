//! Turns a contact message into a mail and sends it.

use std::fmt;
use std::time::Duration;

use lettre::message::Mailbox;
use lettre::message::header::ContentType;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{
    AsyncFileTransport, AsyncSendmailTransport, AsyncSmtpTransport, AsyncTransport, Message,
    Tokio1Executor,
};

use crate::config::{Site, SmtpSecurity, Transport};
use crate::message::ContactMessage;

/// Give up on the SMTP server after this long.
const SMTP_TIMEOUT: Duration = Duration::from_secs(20);

/// Sends mails the configured way.
pub enum Mailer {
    /// Through an SMTP server.
    Smtp(AsyncSmtpTransport<Tokio1Executor>),
    /// Through the local `sendmail` command.
    Sendmail(AsyncSendmailTransport<Tokio1Executor>),
    /// Into `.eml` files.
    File(AsyncFileTransport<Tokio1Executor>),
}

/// Why a mail could not be built or sent.
#[derive(Debug)]
pub struct MailError(String);

impl fmt::Display for MailError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for MailError {}

fn mail_error(error: impl fmt::Display) -> MailError {
    MailError(error.to_string())
}

impl Mailer {
    /// Prepares the transport. An SMTP login needs `smtp_password`.
    pub fn new(transport: &Transport, smtp_password: Option<String>) -> Result<Self, MailError> {
        match transport {
            Transport::Smtp {
                host,
                port,
                security,
                user,
            } => {
                let builder = match security {
                    SmtpSecurity::Tls => {
                        AsyncSmtpTransport::<Tokio1Executor>::relay(host).map_err(mail_error)?
                    }
                    SmtpSecurity::Starttls => {
                        AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(host)
                            .map_err(mail_error)?
                    }
                    // The configuration allows this only for localhost.
                    SmtpSecurity::None => {
                        AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(host)
                    }
                };
                let builder = match port {
                    Some(port) => builder.port(*port),
                    None => builder,
                };
                let builder = match user {
                    Some(user) => {
                        let password = smtp_password.ok_or_else(|| {
                            MailError(
                                "an SMTP login needs the password in CONTACT_RELAY_SMTP_PASSWORD"
                                    .into(),
                            )
                        })?;
                        builder.credentials(Credentials::new(user.clone(), password))
                    }
                    None => builder,
                };
                Ok(Self::Smtp(builder.timeout(Some(SMTP_TIMEOUT)).build()))
            }
            Transport::Sendmail { command } => Ok(Self::Sendmail(match command {
                Some(command) => {
                    AsyncSendmailTransport::<Tokio1Executor>::new_with_command(command.as_os_str())
                }
                None => AsyncSendmailTransport::<Tokio1Executor>::new(),
            })),
            Transport::File { directory } => Ok(Self::File(
                AsyncFileTransport::<Tokio1Executor>::new(directory),
            )),
        }
    }

    /// Sends one mail.
    pub async fn send(&self, mail: Message) -> Result<(), MailError> {
        match self {
            Self::Smtp(transport) => transport.send(mail).await.map(drop).map_err(mail_error),
            Self::Sendmail(transport) => transport.send(mail).await.map_err(mail_error),
            Self::File(transport) => transport.send(mail).await.map(drop).map_err(mail_error),
        }
    }
}

/// Builds the mail from the site's sender to its recipient. Answering it
/// goes straight to the visitor; their IP address is not part of it.
pub fn compose(site: &Site, message: &ContactMessage) -> Result<Message, MailError> {
    let reply_to = Mailbox::new(message.name.clone(), message.email.clone());
    let who = message.name.as_deref().unwrap_or("jemandem ohne Namen");
    let subject = format!("{} Nachricht von {who}", site.subject_prefix)
        .trim()
        .to_owned();
    let name_line = message.name.as_deref().unwrap_or("(nicht angegeben)");
    let body = format!(
        "Über das Kontaktformular von {site}:\n\n\
         Name: {name_line}\n\
         E-Mail: {email}\n\n\
         {text}\n\n\
         -- \n\
         Eine Antwort auf diese Mail geht an {email}.\n",
        site = site.name,
        email = message.email,
        text = message.text,
    );
    Message::builder()
        .from(site.from.clone())
        .reply_to(reply_to)
        .to(site.to.clone())
        .subject(subject)
        .header(ContentType::TEXT_PLAIN)
        .body(body)
        .map_err(mail_error)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site() -> Site {
        Site {
            name: "strax-edit.dev".into(),
            origins: vec!["https://strax-edit.dev".into()],
            from: "Kontakt <kontakt@example.org>".parse().unwrap(),
            to: "Tim <tim@example.org>".parse().unwrap(),
            subject_prefix: "[Strax]".into(),
        }
    }

    fn message(name: Option<&str>) -> ContactMessage {
        ContactMessage {
            name: name.map(str::to_owned),
            email: "ada@example.org".parse().unwrap(),
            text: "Hallo\nzusammen".into(),
        }
    }

    fn formatted(mail: &Message) -> String {
        String::from_utf8(mail.formatted()).unwrap()
    }

    #[test]
    fn an_answer_goes_to_the_sender() {
        let mail = formatted(&compose(&site(), &message(Some("Ada"))).unwrap());
        assert!(mail.contains("Reply-To: Ada <ada@example.org>"), "{mail}");
        assert!(
            mail.contains("From: Kontakt <kontakt@example.org>"),
            "{mail}"
        );
        assert!(mail.contains("To: Tim <tim@example.org>"), "{mail}");
    }

    #[test]
    fn the_subject_names_the_site_and_the_sender() {
        let mail = formatted(&compose(&site(), &message(Some("Ada"))).unwrap());
        assert!(
            mail.contains("Subject: [Strax] Nachricht von Ada"),
            "{mail}"
        );
    }

    #[test]
    fn a_message_without_name_still_has_a_subject() {
        let mail = compose(&site(), &message(None)).unwrap();
        let headers = mail.headers().to_string();
        assert!(
            headers.contains("[Strax] Nachricht von jemandem ohne Namen"),
            "{headers}"
        );
    }
}
