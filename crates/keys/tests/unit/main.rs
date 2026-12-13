//! The unit tests of `orbinum-keys`, one file per source file.
//!
//! ```text
//! xwing     the seed expansion, the combiner, the secret and the public key
//! signing   account keys: the account, signing and verification
//! derive    every key the wallet root derives
//! address   the bundle and the address
//! support   fixtures (`../support`)
//! ```

#[path = "../support/mod.rs"]
mod support;

mod address;
mod derive;
mod signing;
mod xwing;
