//! Unpredictable numbers without a dependency, for names of recovery copies
//! and the single-instance token.
//!
//! The standard library seeds the keys of its hash maps from the operating
//! system's random source (getrandom on Linux, `ProcessPrng` on Windows,
//! `CCRandomGenerateBytes` on macOS). Hashing a counter with fresh keys gives
//! numbers nobody can predict without those keys. That is enough here: the
//! token only has to keep other local users from guessing it, and the file
//! holding it is readable by its owner only.

use std::hash::{BuildHasher, Hasher, RandomState};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// A number nobody can predict.
pub fn random_u64() -> u64 {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let mut hasher = RandomState::new().build_hasher();
    hasher.write_u64(COUNTER.fetch_add(1, Ordering::Relaxed));
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    hasher.write_u128(nanos);
    hasher.write_u32(std::process::id());
    hasher.finish()
}

/// `count` random bytes as lowercase hexadecimal (2 × `count` characters).
pub fn random_hex(count: usize) -> String {
    let mut text = String::with_capacity(count * 2);
    while text.len() < count * 2 {
        let missing = count * 2 - text.len();
        let hex = format!("{:016x}", random_u64());
        text.push_str(&hex[..missing.min(16)]);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_has_the_asked_length_and_differs_each_time() {
        let first = random_hex(16);
        assert_eq!(first.len(), 32);
        assert!(first.bytes().all(|byte| byte.is_ascii_hexdigit()));
        assert_ne!(first, random_hex(16));
        assert_eq!(random_hex(3).len(), 6);
    }
}
