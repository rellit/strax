//! Proof of work in the format of ALTCHA's second protocol version, which the
//! widget 3.x solves, through the official `altcha` library: PBKDF2/SHA-256
//! challenges, signed with HMAC-SHA-256.
//!
//! The challenges are deterministic: the server picks a counter, derives the
//! key for it and hands out the first half of the key. The browser has to try
//! counters until one gives that prefix, which takes on average as many
//! derivations as the counter is large. The full key is signed separately, so
//! checking a solution costs one HMAC instead of a derivation.

use std::collections::HashMap;
use std::fmt;

use altcha::{
    Challenge, CreateChallengeOptions, Payload, VerifySolutionOptions, create_challenge,
    verify_solution,
};
use base64::Engine;

use crate::random;

/// The only key derivation this server hands out.
const ALGORITHM: &str = "PBKDF2/SHA-256";

/// How much work a challenge asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Difficulty {
    /// PBKDF2 iterations per tried counter.
    pub cost: u32,
    /// Smallest counter the server picks.
    pub counter_min: u32,
    /// Largest counter the server picks.
    pub counter_max: u32,
}

/// Creates challenges and checks solutions. The signing secrets are random
/// and live only as long as the process: after a restart, open challenges are
/// invalid, so a solution can never be used again after the record of used
/// challenges is gone.
pub struct Altcha {
    signature_secret: String,
    key_signature_secret: String,
    difficulty: Difficulty,
    lifetime_seconds: u64,
}

/// A solution the server accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Accepted {
    /// Identifies the challenge, to refuse a second use.
    pub nonce: String,
    /// Unix time in seconds after which the challenge is invalid anyway.
    pub expires_at: u64,
}

/// Why a solution was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rejection {
    /// The payload is not what the widget sends.
    Malformed,
    /// The challenge has run out.
    Expired,
    /// The challenge was not signed by this process, or was changed.
    InvalidSignature,
    /// The key does not belong to the challenge.
    InvalidSolution,
}

impl fmt::Display for Rejection {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::Malformed => "malformed payload",
            Self::Expired => "challenge expired",
            Self::InvalidSignature => "invalid challenge signature",
            Self::InvalidSolution => "invalid solution",
        };
        formatter.write_str(text)
    }
}

impl std::error::Error for Rejection {}

/// Why no challenge could be made.
#[derive(Debug)]
pub enum ChallengeError {
    /// The operating system gave no random numbers.
    Random(getrandom::Error),
    /// The library refused the parameters.
    Library(altcha::Error),
}

impl fmt::Display for ChallengeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Random(cause) => write!(formatter, "no random numbers: {cause}"),
            Self::Library(cause) => write!(formatter, "cannot create a challenge: {cause}"),
        }
    }
}

impl std::error::Error for ChallengeError {}

impl Altcha {
    /// Creates challenges of the given difficulty that stay valid for
    /// `lifetime_seconds`.
    pub fn new(difficulty: Difficulty, lifetime_seconds: u64) -> Result<Self, getrandom::Error> {
        Ok(Self {
            signature_secret: random_secret()?,
            key_signature_secret: random_secret()?,
            difficulty,
            lifetime_seconds,
        })
    }

    /// Returns a new signed challenge, as the widget expects it, that runs
    /// out `lifetime_seconds` after `now` (Unix time in seconds).
    pub fn challenge(&self, now: u64) -> Result<Challenge, ChallengeError> {
        let counter = random::in_range(self.difficulty.counter_min, self.difficulty.counter_max)
            .map_err(ChallengeError::Random)?;
        let expires_at =
            i64::try_from(now.saturating_add(self.lifetime_seconds)).unwrap_or(i64::MAX);
        create_challenge(CreateChallengeOptions {
            algorithm: ALGORITHM.to_owned(),
            cost: self.difficulty.cost,
            counter: Some(counter),
            expires_at: Some(expires_at),
            hmac_signature_secret: Some(self.signature_secret.clone()),
            hmac_key_signature_secret: Some(self.key_signature_secret.clone()),
            ..CreateChallengeOptions::default()
        })
        .map_err(ChallengeError::Library)
    }

    /// Checks the base64 payload the widget hands out after solving. The
    /// library compares the expiry with the system clock.
    pub fn verify(&self, payload: &str) -> Result<Accepted, Rejection> {
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(payload.trim())
            .map_err(|_| Rejection::Malformed)?;
        let payload: Payload = serde_json::from_slice(&bytes).map_err(|_| Rejection::Malformed)?;
        let parameters = &payload.challenge.parameters;
        // Challenges of this server always run out; one without an expiry
        // was not made here.
        let expires_at = parameters
            .expires_at
            .and_then(|seconds| u64::try_from(seconds).ok())
            .filter(|&seconds| seconds > 0)
            .ok_or(Rejection::InvalidSignature)?;
        let result = verify_solution(VerifySolutionOptions {
            hmac_key_signature_secret: Some(self.key_signature_secret.clone()),
            ..VerifySolutionOptions::new(
                &payload.challenge,
                &payload.solution,
                &self.signature_secret,
            )
        })
        // The library fails only on parameters it cannot read, and the
        // signature check runs before any of them is used.
        .map_err(|_| Rejection::InvalidSignature)?;
        if result.verified {
            Ok(Accepted {
                nonce: parameters.nonce.clone(),
                expires_at,
            })
        } else if result.expired {
            Err(Rejection::Expired)
        } else if result.invalid_signature == Some(true) {
            Err(Rejection::InvalidSignature)
        } else {
            Err(Rejection::InvalidSolution)
        }
    }
}

/// Remembers the challenges that were used until they run out, so that one
/// solution sends one message.
#[derive(Default)]
pub struct UsedChallenges {
    expiry_by_nonce: HashMap<String, u64>,
}

impl UsedChallenges {
    /// Records the challenge and returns `false` if it was used before.
    pub fn first_use(&mut self, accepted: &Accepted, now: u64) -> bool {
        self.expiry_by_nonce
            .retain(|_, expires_at| *expires_at >= now);
        self.expiry_by_nonce
            .insert(accepted.nonce.clone(), accepted.expires_at)
            .is_none()
    }
}

/// 32 random bytes as hex; the library takes its secrets as text.
fn random_secret() -> Result<String, getrandom::Error> {
    let bytes: [u8; 32] = random::bytes()?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use altcha::{ChallengeParameters, Solution, SolveChallengeOptions, solve_challenge};

    use super::*;

    const EASY: Difficulty = Difficulty {
        cost: 10,
        counter_min: 3,
        counter_max: 20,
    };

    fn now() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs())
            .unwrap_or_default()
    }

    /// Solves a challenge the way the widget does and returns the payload it
    /// would hand out.
    fn solve(challenge: &Challenge) -> String {
        let solution = solve_challenge(SolveChallengeOptions::new(challenge))
            .unwrap()
            .unwrap();
        payload(challenge, &solution)
    }

    fn payload(challenge: &Challenge, solution: &Solution) -> String {
        let json = serde_json::json!({ "challenge": challenge, "solution": solution });
        base64::engine::general_purpose::STANDARD.encode(json.to_string())
    }

    #[test]
    fn a_solved_challenge_is_accepted() {
        let altcha = Altcha::new(EASY, 600).unwrap();
        let start = now();
        let challenge = altcha.challenge(start).unwrap();
        let accepted = altcha.verify(&solve(&challenge)).unwrap();
        assert_eq!(accepted.nonce, challenge.parameters.nonce);
        assert_eq!(accepted.expires_at, start + 600);
    }

    #[test]
    fn the_challenge_has_the_fields_the_widget_reads() {
        let altcha = Altcha::new(EASY, 600).unwrap();
        let challenge = serde_json::to_value(altcha.challenge(now()).unwrap()).unwrap();
        let parameters = challenge["parameters"].as_object().unwrap();
        let mut keys: Vec<&str> = parameters.keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            [
                "algorithm",
                "cost",
                "expiresAt",
                "keyLength",
                "keyPrefix",
                "keySignature",
                "nonce",
                "salt"
            ]
        );
        assert_eq!(parameters["algorithm"], "PBKDF2/SHA-256");
        assert_eq!(parameters["keyPrefix"].as_str().unwrap().len(), 32);
        assert_eq!(challenge["signature"].as_str().unwrap().len(), 64);
    }

    #[test]
    fn the_library_derives_keys_like_altcha_lib() {
        // Computed with altcha-lib 2.10.0, the JavaScript reference: deriveKey
        // for PBKDF2/SHA-256, cost 10, key length 32, nonce 00..0f, salt
        // 10..1f, counter 7 (uint32). The widget derives the same way.
        let key = "c8bae86133d35fe3cc305d510626b255dcb328b93073f7e8826f8f1f806458a6";
        let hex = |range: std::ops::Range<u8>| -> String {
            range.map(|byte| format!("{byte:02x}")).collect()
        };
        let challenge = Challenge {
            parameters: ChallengeParameters {
                algorithm: ALGORITHM.to_owned(),
                cost: 10,
                data: None,
                expires_at: None,
                key_length: 32,
                key_prefix: key[..32].to_owned(),
                key_signature: None,
                memory_cost: None,
                nonce: hex(0..16),
                parallelism: None,
                salt: hex(16..32),
            },
            signature: None,
        };
        let solution = solve_challenge(SolveChallengeOptions::new(&challenge))
            .unwrap()
            .unwrap();
        assert_eq!((solution.counter, solution.derived_key.as_str()), (7, key));
    }

    #[test]
    fn an_expired_challenge_is_refused() {
        let altcha = Altcha::new(EASY, 600).unwrap();
        let challenge = altcha.challenge(now() - 601).unwrap();
        assert_eq!(altcha.verify(&solve(&challenge)), Err(Rejection::Expired));
    }

    #[test]
    fn a_changed_challenge_is_refused() {
        let altcha = Altcha::new(EASY, 600).unwrap();
        let mut challenge = altcha.challenge(now()).unwrap();
        challenge.parameters.expires_at = challenge.parameters.expires_at.map(|at| at + 100_000);
        assert_eq!(
            altcha.verify(&solve(&challenge)),
            Err(Rejection::InvalidSignature)
        );
    }

    #[test]
    fn a_challenge_from_another_process_is_refused() {
        let altcha = Altcha::new(EASY, 600).unwrap();
        let other = Altcha::new(EASY, 600).unwrap();
        let challenge = other.challenge(now()).unwrap();
        assert_eq!(
            altcha.verify(&solve(&challenge)),
            Err(Rejection::InvalidSignature)
        );
    }

    #[test]
    fn a_guessed_key_is_refused() {
        let altcha = Altcha::new(EASY, 600).unwrap();
        let challenge = altcha.challenge(now()).unwrap();
        let guess = Solution {
            counter: 5,
            derived_key: format!("{}{}", challenge.parameters.key_prefix, "0".repeat(32)),
            time: None,
        };
        assert_eq!(
            altcha.verify(&payload(&challenge, &guess)),
            Err(Rejection::InvalidSolution)
        );
    }

    #[test]
    fn something_that_is_not_a_payload_is_refused() {
        let altcha = Altcha::new(EASY, 600).unwrap();
        assert_eq!(altcha.verify("not base64!"), Err(Rejection::Malformed));
        let json = base64::engine::general_purpose::STANDARD.encode("{}");
        assert_eq!(altcha.verify(&json), Err(Rejection::Malformed));
    }

    #[test]
    fn a_challenge_counts_only_once() {
        let mut used = UsedChallenges::default();
        let accepted = Accepted {
            nonce: "abc".into(),
            expires_at: 1_000 + 60,
        };
        assert!(used.first_use(&accepted, 1_000));
        assert!(!used.first_use(&accepted, 1_000 + 30));
    }

    #[test]
    fn used_challenges_are_forgotten_once_they_run_out() {
        let mut used = UsedChallenges::default();
        let first = Accepted {
            nonce: "abc".into(),
            expires_at: 1_000 + 60,
        };
        used.first_use(&first, 1_000);
        let later = Accepted {
            nonce: "def".into(),
            expires_at: 1_000 + 200,
        };
        used.first_use(&later, 1_000 + 100);
        assert_eq!(used.expiry_by_nonce.len(), 1);
    }
}
