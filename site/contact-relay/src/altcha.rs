//! Proof of work in the format of ALTCHA's second protocol version, which the
//! widget 3.x solves: PBKDF2/SHA-256 challenges, signed with HMAC-SHA-256.
//!
//! The challenge is deterministic (as `createChallenge` in altcha-lib 2 with a
//! `counter`): the server picks a counter, derives the key for it and hands out
//! the first half of the key. The browser has to try counters until one gives
//! that prefix, which takes on average as many derivations as the counter is
//! large. The full key is signed separately, so checking a solution costs one
//! HMAC instead of a derivation.

use std::collections::{BTreeMap, HashMap};
use std::fmt;

use base64::Engine;
use hmac::{Hmac, KeyInit, Mac};
use serde::Deserialize;
use serde_json::Value;
use sha2::Sha256;

use crate::random;

/// The only key derivation this server hands out and accepts.
const ALGORITHM: &str = "PBKDF2/SHA-256";
const KEY_LENGTH: usize = 32;
/// Bytes of the derived key the browser has to match; altcha-lib uses half
/// the key.
const KEY_PREFIX_LENGTH: usize = KEY_LENGTH / 2;
const NONCE_LENGTH: usize = 16;
const SALT_LENGTH: usize = 16;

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

/// Creates challenges and checks solutions. The signing keys are random and
/// live only as long as the process: after a restart, open challenges are
/// invalid, so a solution can never be used again after the record of used
/// challenges is gone.
pub struct Altcha {
    signature_key: [u8; 32],
    key_signature_key: [u8; 32],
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

#[derive(Deserialize)]
struct Payload {
    challenge: SignedChallenge,
    solution: Solution,
}

#[derive(Deserialize)]
struct SignedChallenge {
    parameters: serde_json::Map<String, Value>,
    signature: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Solution {
    counter: u64,
    derived_key: String,
}

impl Altcha {
    /// Creates challenges of the given difficulty that stay valid for
    /// `lifetime_seconds`.
    pub fn new(difficulty: Difficulty, lifetime_seconds: u64) -> Result<Self, getrandom::Error> {
        Ok(Self {
            signature_key: random::bytes()?,
            key_signature_key: random::bytes()?,
            difficulty,
            lifetime_seconds,
        })
    }

    /// Returns a new signed challenge as the JSON the widget expects.
    pub fn challenge(&self, now: u64) -> Result<Value, getrandom::Error> {
        let nonce: [u8; NONCE_LENGTH] = random::bytes()?;
        let salt: [u8; SALT_LENGTH] = random::bytes()?;
        let counter = random::in_range(self.difficulty.counter_min, self.difficulty.counter_max)?;
        let key = derive_key(&nonce, &salt, counter, self.difficulty.cost);
        let mut parameters = BTreeMap::new();
        parameters.insert("algorithm", Value::from(ALGORITHM));
        parameters.insert("cost", Value::from(self.difficulty.cost));
        parameters.insert("expiresAt", Value::from(now + self.lifetime_seconds));
        parameters.insert("keyLength", Value::from(KEY_LENGTH));
        parameters.insert("keyPrefix", Value::from(hex(&key[..KEY_PREFIX_LENGTH])));
        parameters.insert(
            "keySignature",
            Value::from(hex(&hmac(&self.key_signature_key, &key))),
        );
        parameters.insert("nonce", Value::from(hex(&nonce)));
        parameters.insert("salt", Value::from(hex(&salt)));
        let parameters = Value::from_iter(parameters);
        let signature = hex(&hmac(
            &self.signature_key,
            canonical_json(&parameters).as_bytes(),
        ));
        Ok(serde_json::json!({ "parameters": parameters, "signature": signature }))
    }

    /// Checks the base64 payload the widget puts into its form field.
    pub fn verify(&self, payload: &str, now: u64) -> Result<Accepted, Rejection> {
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(payload.trim())
            .map_err(|_| Rejection::Malformed)?;
        let payload: Payload = serde_json::from_slice(&bytes).map_err(|_| Rejection::Malformed)?;
        let parameters = &payload.challenge.parameters;
        let expires_at = parameters
            .get("expiresAt")
            .and_then(Value::as_u64)
            .ok_or(Rejection::Malformed)?;
        if expires_at < now {
            return Err(Rejection::Expired);
        }
        let signature = unhex(&payload.challenge.signature).ok_or(Rejection::InvalidSignature)?;
        let canonical = canonical_json(&Value::Object(parameters.clone()));
        mac(&self.signature_key)
            .chain_update(canonical.as_bytes())
            .verify_slice(&signature)
            .map_err(|_| Rejection::InvalidSignature)?;
        // Signed by this process, so every field below is one it wrote.
        if parameters.get("algorithm").and_then(Value::as_str) != Some(ALGORITHM) {
            return Err(Rejection::InvalidSignature);
        }
        let key_signature = parameters
            .get("keySignature")
            .and_then(Value::as_str)
            .and_then(unhex)
            .ok_or(Rejection::InvalidSignature)?;
        let nonce = parameters
            .get("nonce")
            .and_then(Value::as_str)
            .ok_or(Rejection::InvalidSignature)?;
        let solution = &payload.solution;
        let derived_key = lowercase_unhex(&solution.derived_key)
            .filter(|key| key.len() == KEY_LENGTH)
            .ok_or(Rejection::InvalidSolution)?;
        if u32::try_from(solution.counter).is_err() {
            return Err(Rejection::InvalidSolution);
        }
        mac(&self.key_signature_key)
            .chain_update(&derived_key)
            .verify_slice(&key_signature)
            .map_err(|_| Rejection::InvalidSolution)?;
        Ok(Accepted {
            nonce: nonce.to_owned(),
            expires_at,
        })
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

/// PBKDF2/SHA-256 over the nonce followed by the counter as a big-endian
/// 32-bit number, as the widget's `uint32` counter mode does.
fn derive_key(nonce: &[u8], salt: &[u8], counter: u32, cost: u32) -> [u8; KEY_LENGTH] {
    let mut password = Vec::with_capacity(nonce.len() + 4);
    password.extend_from_slice(nonce);
    password.extend_from_slice(&counter.to_be_bytes());
    let mut key = [0; KEY_LENGTH];
    pbkdf2::pbkdf2_hmac::<Sha256>(&password, salt, cost, &mut key);
    key
}

fn mac(key: &[u8]) -> Hmac<Sha256> {
    // HMAC takes keys of any length, so this cannot fail.
    <Hmac<Sha256> as KeyInit>::new_from_slice(key).expect("HMAC accepts any key length")
}

fn hmac(key: &[u8], data: &[u8]) -> Vec<u8> {
    mac(key).chain_update(data).finalize().into_bytes().to_vec()
}

/// JSON with object keys sorted and no spaces, as `JSON.stringify` of
/// altcha-lib's `sortKeys` writes it. The signature covers these bytes.
fn canonical_json(value: &Value) -> String {
    let mut out = String::new();
    write_canonical(value, &mut out);
    out
}

fn write_canonical(value: &Value, out: &mut String) {
    match value {
        Value::Object(map) => {
            let sorted: BTreeMap<&String, &Value> = map.iter().collect();
            out.push('{');
            for (index, (key, item)) in sorted.into_iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                out.push_str(&Value::from(key.as_str()).to_string());
                out.push(':');
                write_canonical(item, out);
            }
            out.push('}');
        }
        Value::Array(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_canonical(item, out);
            }
            out.push(']');
        }
        other => out.push_str(&other.to_string()),
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || !text.is_ascii() {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&text[index..index + 2], 16).ok())
        .collect()
}

/// Like `unhex`, but only lowercase, as every solver writes keys.
fn lowercase_unhex(text: &str) -> Option<Vec<u8>> {
    if text.bytes().any(|byte| byte.is_ascii_uppercase()) {
        return None;
    }
    unhex(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EASY: Difficulty = Difficulty {
        cost: 10,
        counter_min: 3,
        counter_max: 20,
    };
    const NOW: u64 = 1_800_000_000;

    /// Solves a challenge the way the widget does: counters from zero until
    /// the key starts with the prefix. Returns the payload it would submit.
    fn solve(challenge: &Value) -> String {
        let parameters = &challenge["parameters"];
        let nonce = unhex(parameters["nonce"].as_str().unwrap()).unwrap();
        let salt = unhex(parameters["salt"].as_str().unwrap()).unwrap();
        let cost = parameters["cost"].as_u64().unwrap() as u32;
        let prefix = parameters["keyPrefix"].as_str().unwrap();
        let (counter, key) = (0..)
            .map(|counter| (counter, derive_key(&nonce, &salt, counter, cost)))
            .find(|(_, key)| hex(key).starts_with(prefix))
            .unwrap();
        payload(challenge, counter, &hex(&key))
    }

    fn payload(challenge: &Value, counter: u32, derived_key: &str) -> String {
        let json = serde_json::json!({
            "challenge": challenge,
            "solution": { "counter": counter, "derivedKey": derived_key, "time": 12.5 },
        });
        base64::engine::general_purpose::STANDARD.encode(json.to_string())
    }

    #[test]
    fn a_solved_challenge_is_accepted() {
        let altcha = Altcha::new(EASY, 600).unwrap();
        let challenge = altcha.challenge(NOW).unwrap();
        let accepted = altcha.verify(&solve(&challenge), NOW + 10).unwrap();
        assert_eq!(accepted.nonce, challenge["parameters"]["nonce"]);
        assert_eq!(accepted.expires_at, NOW + 600);
    }

    #[test]
    fn the_challenge_has_the_fields_the_widget_reads() {
        let altcha = Altcha::new(EASY, 600).unwrap();
        let challenge = altcha.challenge(NOW).unwrap();
        let parameters = challenge["parameters"].as_object().unwrap();
        let keys: Vec<&str> = parameters.keys().map(String::as_str).collect();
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
    fn the_signature_covers_the_parameters_with_sorted_keys() {
        let value: Value = serde_json::from_str(
            r#"{"salt":"ab","cost":5,"algorithm":"SHA-256","data":{"b":1,"a":[2,"x"]}}"#,
        )
        .unwrap();
        assert_eq!(
            canonical_json(&value),
            r#"{"algorithm":"SHA-256","cost":5,"data":{"a":[2,"x"],"b":1},"salt":"ab"}"#
        );
    }

    #[test]
    fn a_key_derivation_matches_altcha_lib() {
        // Computed with altcha-lib 2.10.0: deriveKey for PBKDF2/SHA-256, cost
        // 10, key length 32, nonce 00..0f, salt 10..1f, counter 7 (uint32).
        let nonce: Vec<u8> = (0..16).collect();
        let salt: Vec<u8> = (16..32).collect();
        assert_eq!(
            hex(&derive_key(&nonce, &salt, 7, 10)),
            "c8bae86133d35fe3cc305d510626b255dcb328b93073f7e8826f8f1f806458a6"
        );
    }

    #[test]
    fn an_expired_challenge_is_refused() {
        let altcha = Altcha::new(EASY, 600).unwrap();
        let challenge = altcha.challenge(NOW).unwrap();
        assert_eq!(
            altcha.verify(&solve(&challenge), NOW + 601),
            Err(Rejection::Expired)
        );
    }

    #[test]
    fn a_changed_challenge_is_refused() {
        let altcha = Altcha::new(EASY, 600).unwrap();
        let mut challenge = altcha.challenge(NOW).unwrap();
        challenge["parameters"]["expiresAt"] = Value::from(NOW + 100_000);
        assert_eq!(
            altcha.verify(&solve(&challenge), NOW + 10),
            Err(Rejection::InvalidSignature)
        );
    }

    #[test]
    fn a_challenge_from_another_process_is_refused() {
        let altcha = Altcha::new(EASY, 600).unwrap();
        let other = Altcha::new(EASY, 600).unwrap();
        let challenge = other.challenge(NOW).unwrap();
        assert_eq!(
            altcha.verify(&solve(&challenge), NOW + 10),
            Err(Rejection::InvalidSignature)
        );
    }

    #[test]
    fn a_guessed_key_is_refused() {
        let altcha = Altcha::new(EASY, 600).unwrap();
        let challenge = altcha.challenge(NOW).unwrap();
        let prefix = challenge["parameters"]["keyPrefix"].as_str().unwrap();
        let guess = format!("{prefix}{}", "0".repeat(32));
        assert_eq!(
            altcha.verify(&payload(&challenge, 5, &guess), NOW + 10),
            Err(Rejection::InvalidSolution)
        );
    }

    #[test]
    fn something_that_is_not_a_payload_is_refused() {
        let altcha = Altcha::new(EASY, 600).unwrap();
        assert_eq!(altcha.verify("not base64!", NOW), Err(Rejection::Malformed));
        let json = base64::engine::general_purpose::STANDARD.encode("{}");
        assert_eq!(altcha.verify(&json, NOW), Err(Rejection::Malformed));
    }

    #[test]
    fn a_challenge_counts_only_once() {
        let mut used = UsedChallenges::default();
        let accepted = Accepted {
            nonce: "abc".into(),
            expires_at: NOW + 60,
        };
        assert!(used.first_use(&accepted, NOW));
        assert!(!used.first_use(&accepted, NOW + 30));
    }

    #[test]
    fn used_challenges_are_forgotten_once_they_run_out() {
        let mut used = UsedChallenges::default();
        let first = Accepted {
            nonce: "abc".into(),
            expires_at: NOW + 60,
        };
        used.first_use(&first, NOW);
        let later = Accepted {
            nonce: "def".into(),
            expires_at: NOW + 200,
        };
        used.first_use(&later, NOW + 100);
        assert_eq!(used.expiry_by_nonce.len(), 1);
    }
}
