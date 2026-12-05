//! Receives the contact forms of Tim Haller's websites (first strax-edit.dev),
//! checks an ALTCHA proof of work and rate limits, and forwards each message
//! as a mail. Nothing is stored: a message exists only in that mail.

pub mod altcha;
pub mod config;
pub mod mail;
pub mod message;
mod random;
pub mod rate_limit;
pub mod server;
