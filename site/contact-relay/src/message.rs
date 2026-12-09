//! What the contact form sends, and the checks it has to pass.

use lettre::Address;
use serde::Deserialize;

/// Longest name accepted, in characters.
pub const NAME_MAX: usize = 100;
/// Longest message accepted, in characters.
pub const TEXT_MAX: usize = 5000;
/// Longest e-mail address accepted (RFC 5321 path limit).
const EMAIL_MAX: usize = 254;

/// The form as the browser posts it.
#[derive(Debug, Deserialize)]
pub struct Submission {
    /// Optional name of the sender.
    #[serde(default)]
    pub name: String,
    /// Address to answer to.
    pub email: String,
    /// The message itself.
    pub message: String,
    /// The ALTCHA payload from the widget's hidden field.
    pub altcha: String,
}

/// A submission that passed the checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContactMessage {
    /// Name of the sender, if given.
    pub name: Option<String>,
    /// Address to answer to.
    pub email: Address,
    /// The message, with line breaks as `\n`.
    pub text: String,
}

/// The field that failed its check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidField {
    /// Too long or with control characters.
    Name,
    /// Not an e-mail address.
    Email,
    /// Empty, too long or with control characters.
    Message,
    /// Fewer words than the configured minimum.
    TooFewWords,
}

impl InvalidField {
    /// The error code the form shows a message for.
    pub fn code(self) -> &'static str {
        match self {
            Self::Name => "invalid_name",
            Self::Email => "invalid_email",
            Self::Message => "invalid_message",
            Self::TooFewWords => "too_few_words",
        }
    }
}

impl Submission {
    /// Checks the fields and returns them cleaned up. The message needs at
    /// least `min_words` words.
    pub fn validate(&self, min_words: usize) -> Result<ContactMessage, InvalidField> {
        let name = self.name.trim();
        if name.chars().count() > NAME_MAX || name.chars().any(char::is_control) {
            return Err(InvalidField::Name);
        }
        let email = self.email.trim();
        if email.len() > EMAIL_MAX || email.chars().any(char::is_control) {
            return Err(InvalidField::Email);
        }
        let email: Address = email.parse().map_err(|_| InvalidField::Email)?;
        let text = self.message.replace("\r\n", "\n").replace('\r', "\n");
        let text = text.trim();
        let allowed = |character: char| !character.is_control() || matches!(character, '\n' | '\t');
        if text.is_empty() || text.chars().count() > TEXT_MAX || !text.chars().all(allowed) {
            return Err(InvalidField::Message);
        }
        if word_count(text) < min_words {
            return Err(InvalidField::TooFewWords);
        }
        Ok(ContactMessage {
            name: (!name.is_empty()).then(|| name.to_owned()),
            email,
            text: text.to_owned(),
        })
    }
}

/// Counts the words of `text`: runs between whitespace that hold at least
/// one letter or digit, so that punctuation alone does not count.
fn word_count(text: &str) -> usize {
    text.split_whitespace()
        .filter(|word| word.chars().any(char::is_alphanumeric))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// For the checks that have nothing to do with the word minimum.
    const NO_MINIMUM: usize = 0;

    fn submission(name: &str, email: &str, message: &str) -> Submission {
        Submission {
            name: name.into(),
            email: email.into(),
            message: message.into(),
            altcha: String::new(),
        }
    }

    #[test]
    fn a_complete_form_is_accepted_and_trimmed() {
        let message = submission(" Ada ", " ada@example.org ", "\n Hello\r\nthere \n")
            .validate(NO_MINIMUM)
            .unwrap();
        assert_eq!(message.name.as_deref(), Some("Ada"));
        assert_eq!(message.email.to_string(), "ada@example.org");
        assert_eq!(message.text, "Hello\nthere");
    }

    #[test]
    fn the_name_may_be_left_out() {
        let message = submission("  ", "ada@example.org", "Hi")
            .validate(NO_MINIMUM)
            .unwrap();
        assert_eq!(message.name, None);
    }

    #[test]
    fn an_address_without_at_sign_is_refused() {
        assert_eq!(
            submission("", "ada.example.org", "Hi").validate(NO_MINIMUM),
            Err(InvalidField::Email)
        );
    }

    #[test]
    fn a_line_break_in_the_address_is_refused() {
        assert_eq!(
            submission("", "ada@example.org\nBcc: eve@example.org", "Hi").validate(NO_MINIMUM),
            Err(InvalidField::Email)
        );
    }

    #[test]
    fn a_line_break_in_the_name_is_refused() {
        assert_eq!(
            submission("Ada\nBcc: eve@example.org", "ada@example.org", "Hi").validate(NO_MINIMUM),
            Err(InvalidField::Name)
        );
    }

    #[test]
    fn an_empty_message_is_refused() {
        assert_eq!(
            submission("", "ada@example.org", " \n ").validate(NO_MINIMUM),
            Err(InvalidField::Message)
        );
    }

    #[test]
    fn a_message_over_the_limit_is_refused() {
        let long = "a".repeat(TEXT_MAX + 1);
        assert_eq!(
            submission("", "ada@example.org", &long).validate(NO_MINIMUM),
            Err(InvalidField::Message)
        );
    }

    #[test]
    fn a_message_with_control_characters_is_refused() {
        assert_eq!(
            submission("", "ada@example.org", "Hi\u{1b}[31m").validate(NO_MINIMUM),
            Err(InvalidField::Message)
        );
    }

    #[test]
    fn tabs_and_non_latin_text_stay() {
        let message = submission("Zoë", "ada@example.org", "日本語\tgut")
            .validate(NO_MINIMUM)
            .unwrap();
        assert_eq!(message.text, "日本語\tgut");
    }

    #[test]
    fn a_single_random_word_is_too_few() {
        assert_eq!(
            submission("", "ada@example.org", "kkzgwAMcelCTgwfuDrfhH").validate(5),
            Err(InvalidField::TooFewWords)
        );
    }

    #[test]
    fn a_short_question_of_five_words_is_enough() {
        assert!(
            submission("", "ada@example.org", "Gibt es Strax für Linux?")
                .validate(5)
                .is_ok()
        );
    }

    #[test]
    fn punctuation_alone_is_no_word() {
        assert_eq!(
            submission("", "ada@example.org", "Hallo ! ? … –").validate(2),
            Err(InvalidField::TooFewWords)
        );
    }

    #[test]
    fn line_breaks_and_tabs_separate_words() {
        assert!(
            submission("", "ada@example.org", "eins\nzwei\tdrei")
                .validate(3)
                .is_ok()
        );
    }
}
