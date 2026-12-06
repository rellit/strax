//! Limits how often one sender may ask for challenges and send messages.
//!
//! Senders are told apart by a keyed hash of their IP address (IPv6 by its
//! /64 network, which usually belongs to one connection). The key is random
//! per process, so the hashes cannot be turned back into addresses, and they
//! are only kept in memory for as long as a time window needs them.

use std::collections::{HashMap, VecDeque};
use std::net::IpAddr;
use std::time::{Duration, Instant};

use hmac::{Hmac, Mac};
use sha2::Sha256;

use crate::random;

/// A sender as the rate limits see it: no address, only a pseudonym.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Sender([u8; 16]);

impl Sender {
    /// Stands for all senders together, for limits on the whole service.
    pub const EVERYONE: Self = Self([0; 16]);
}

/// Turns IP addresses into pseudonyms.
pub struct Pseudonymizer {
    key: [u8; 32],
}

impl Pseudonymizer {
    /// Creates a pseudonymizer with a fresh random key.
    pub fn new() -> Result<Self, getrandom::Error> {
        Ok(Self {
            key: random::bytes()?,
        })
    }

    /// Returns the pseudonym of the sender at `address`.
    pub fn sender(&self, address: IpAddr) -> Sender {
        let network: Vec<u8> = match address {
            IpAddr::V4(v4) => v4.octets().to_vec(),
            IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
                Some(v4) => v4.octets().to_vec(),
                None => v6.octets()[..8].to_vec(),
            },
        };
        // HMAC takes keys of any length, so this cannot fail.
        let mut mac =
            <Hmac<Sha256> as Mac>::new_from_slice(&self.key).expect("HMAC accepts any key length");
        mac.update(&network);
        let digest = mac.finalize().into_bytes();
        let mut pseudonym = [0; 16];
        pseudonym.copy_from_slice(&digest[..16]);
        Sender(pseudonym)
    }
}

/// At most `limit` events within `window`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rule {
    /// Events allowed within the window.
    pub limit: usize,
    /// Length of the sliding window.
    pub window: Duration,
}

/// Why an event was refused: the rule that keeps the sender waiting longest,
/// and how long.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refusal {
    /// The rule that is full.
    pub rule: Rule,
    /// Until the rule allows the next event.
    pub wait: Duration,
}

/// Several rules that all have to allow an event, each with a sliding window
/// per sender.
pub struct RateLimit {
    rules: Vec<Rule>,
    events: HashMap<Sender, Vec<VecDeque<Instant>>>,
}

impl RateLimit {
    /// Creates a limit that checks all `rules`.
    pub fn new(rules: Vec<Rule>) -> Self {
        Self {
            rules,
            events: HashMap::new(),
        }
    }

    /// Records an event for `sender` if every rule allows it. Otherwise
    /// says which rule refuses and how long the sender has to wait.
    pub fn try_acquire(&mut self, sender: Sender, now: Instant) -> Result<(), Refusal> {
        self.check(sender, now)?;
        let rules = &self.rules;
        let windows = self
            .events
            .entry(sender)
            .or_insert_with(|| vec![VecDeque::new(); rules.len()]);
        for events in windows.iter_mut() {
            events.push_back(now);
        }
        Ok(())
    }

    /// Like `try_acquire`, but without recording the event: for refusing a
    /// request early that is counted only once it has passed every other
    /// check.
    pub fn check(&mut self, sender: Sender, now: Instant) -> Result<(), Refusal> {
        let Some(windows) = self.events.get_mut(&sender) else {
            return match self.rules.iter().find(|rule| rule.limit == 0) {
                Some(rule) => Err(Refusal {
                    rule: *rule,
                    wait: rule.window,
                }),
                None => Ok(()),
            };
        };
        let mut refusal: Option<Refusal> = None;
        for (rule, events) in self.rules.iter().zip(windows.iter_mut()) {
            while events
                .front()
                .is_some_and(|event| now.duration_since(*event) >= rule.window)
            {
                events.pop_front();
            }
            if events.len() >= rule.limit {
                let oldest = events.front().copied().unwrap_or(now);
                let wait = rule.window.saturating_sub(now.duration_since(oldest));
                if refusal.is_none_or(|longest| wait > longest.wait) {
                    refusal = Some(Refusal { rule: *rule, wait });
                }
            }
        }
        refusal.map_or(Ok(()), Err)
    }

    /// Forgets senders whose events have all left their windows.
    pub fn forget_idle(&mut self, now: Instant) {
        let rules = &self.rules;
        self.events.retain(|_, windows| {
            rules.iter().zip(windows.iter()).any(|(rule, events)| {
                events
                    .back()
                    .is_some_and(|event| now.duration_since(*event) < rule.window)
            })
        });
    }

    /// Number of senders currently remembered.
    pub fn remembered_senders(&self) -> usize {
        self.events.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: Duration = Duration::from_secs(60);

    fn sender(byte: u8) -> Sender {
        Sender([byte; 16])
    }

    #[test]
    fn events_within_the_limit_pass() {
        let mut limit = RateLimit::new(vec![Rule {
            limit: 2,
            window: MINUTE,
        }]);
        let now = Instant::now();
        assert!(limit.try_acquire(sender(1), now).is_ok());
        assert!(limit.try_acquire(sender(1), now).is_ok());
    }

    #[test]
    fn the_event_over_the_limit_waits_until_the_oldest_leaves_the_window() {
        let mut limit = RateLimit::new(vec![Rule {
            limit: 2,
            window: MINUTE,
        }]);
        let start = Instant::now();
        limit.try_acquire(sender(1), start).unwrap();
        limit
            .try_acquire(sender(1), start + Duration::from_secs(20))
            .unwrap();
        assert_eq!(
            limit
                .try_acquire(sender(1), start + Duration::from_secs(30))
                .map_err(|refusal| refusal.wait),
            Err(Duration::from_secs(30))
        );
        assert!(limit.try_acquire(sender(1), start + MINUTE).is_ok());
    }

    #[test]
    fn senders_have_separate_limits() {
        let mut limit = RateLimit::new(vec![Rule {
            limit: 1,
            window: MINUTE,
        }]);
        let now = Instant::now();
        limit.try_acquire(sender(1), now).unwrap();
        assert!(limit.try_acquire(sender(2), now).is_ok());
    }

    #[test]
    fn the_strictest_rule_decides() {
        let mut limit = RateLimit::new(vec![
            Rule {
                limit: 5,
                window: MINUTE,
            },
            Rule {
                limit: 1,
                window: MINUTE * 60,
            },
        ]);
        let now = Instant::now();
        limit.try_acquire(sender(1), now).unwrap();
        assert_eq!(
            limit.try_acquire(sender(1), now),
            Err(Refusal {
                rule: Rule {
                    limit: 1,
                    window: MINUTE * 60
                },
                wait: MINUTE * 60
            })
        );
    }

    #[test]
    fn a_check_does_not_count_the_event() {
        let mut limit = RateLimit::new(vec![Rule {
            limit: 1,
            window: MINUTE,
        }]);
        let now = Instant::now();
        assert!(limit.check(sender(1), now).is_ok());
        assert!(limit.check(sender(1), now).is_ok());
        limit.try_acquire(sender(1), now).unwrap();
        assert!(limit.check(sender(1), now).is_err());
    }

    #[test]
    fn a_refused_event_is_not_counted() {
        let mut limit = RateLimit::new(vec![
            Rule {
                limit: 2,
                window: MINUTE,
            },
            Rule {
                limit: 1,
                window: Duration::from_secs(10),
            },
        ]);
        let start = Instant::now();
        limit.try_acquire(sender(1), start).unwrap();
        assert!(limit.try_acquire(sender(1), start).is_err());
        assert!(
            limit
                .try_acquire(sender(1), start + Duration::from_secs(10))
                .is_ok()
        );
    }

    #[test]
    fn a_limit_of_zero_refuses_everything() {
        let mut limit = RateLimit::new(vec![Rule {
            limit: 0,
            window: MINUTE,
        }]);
        assert!(limit.try_acquire(sender(1), Instant::now()).is_err());
    }

    #[test]
    fn idle_senders_are_forgotten() {
        let mut limit = RateLimit::new(vec![Rule {
            limit: 3,
            window: MINUTE,
        }]);
        let start = Instant::now();
        limit.try_acquire(sender(1), start).unwrap();
        limit
            .try_acquire(sender(2), start + Duration::from_secs(50))
            .unwrap();
        limit.forget_idle(start + Duration::from_secs(70));
        assert_eq!(limit.remembered_senders(), 1);
    }

    #[test]
    fn addresses_in_one_ipv6_network_are_one_sender() {
        let pseudonymizer = Pseudonymizer::new().unwrap();
        let first = pseudonymizer.sender("2001:db8:1:2::1".parse().unwrap());
        let second = pseudonymizer.sender("2001:db8:1:2:ffff::9".parse().unwrap());
        let other = pseudonymizer.sender("2001:db8:1:3::1".parse().unwrap());
        assert_eq!(first, second);
        assert_ne!(first, other);
    }

    #[test]
    fn an_ipv4_address_is_the_same_sender_when_mapped_to_ipv6() {
        let pseudonymizer = Pseudonymizer::new().unwrap();
        assert_eq!(
            pseudonymizer.sender("192.0.2.7".parse().unwrap()),
            pseudonymizer.sender("::ffff:192.0.2.7".parse().unwrap())
        );
    }
}
