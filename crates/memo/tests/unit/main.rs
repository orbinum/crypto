//! The unit tests of `orbinum-memo`, one file per source file.
//!
//! ```text
//! layout      the format bytes, the lengths, the offsets and `format_of`
//! kdf         the labels and the SHAKE256 derivation
//! aead        seal and open, and every tampering refused
//! plaintext   the note plaintext's encoding and commitment, and the notes the pool
//!             could not hold
//! channel     the ratchet's steps, indexes, keys and tags
//! tagged      the tagged memo: seal, its tag, open
//! handshake   the handshake: seal, both sides' opening, the recovery block
//! account     the account's channel and outgoing secrets
//! support     fixtures (`../support`)
//! ```

#[path = "../support/mod.rs"]
mod support;

mod account;
mod aead;
mod channel;
mod handshake;
mod kdf;
mod layout;
mod plaintext;
mod tagged;
