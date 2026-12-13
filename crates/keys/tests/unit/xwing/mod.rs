//! Unit tests of `xwing`.
//!
//! ```text
//! expand       the public key is the seed's expanded ML-KEM key, then its X25519 key
//! combine      the secret is SHA3-256 of both secrets, the X25519 parts and the label
//! secret_key   decapsulation: the draft's keys, the round trip, implicit rejection
//! public_key   the FIPS 203 check, and encapsulation from its seed
//! ```

mod combine;
mod expand;
mod public_key;
mod secret_key;
