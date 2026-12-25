//! The end-to-end tests of `orbinum-keys`: whole flows across layers.
//!
//! ```text
//! xwing_draft11     the X-Wing draft-11 vectors still hold
//! ml_dsa_kat        ML-DSA-44 against the NIST ACVP and Wycheproof vectors
//! address_vectors   `vectors/address.json` still holds: every implementation's addresses
//! account_vectors   `vectors/account.json` still holds: account keys and signatures
//! bound_vectors     `vectors/bound.json` still holds: the notes minted for actions
//! handshake         a handshake between two wallets, from their roots
//! subaddress_vectors `vectors/subaddress.json` still holds: an account's addresses
//! round_trip        root → account → bundle → address → text → verify
//! support           fixtures (`../support`)
//! ```

#[path = "../support/mod.rs"]
mod support;

mod account_vectors;
mod address_vectors;
mod bound_vectors;
mod handshake;
mod ml_dsa_kat;
mod round_trip;
mod subaddress_vectors;
mod xwing_draft11;
