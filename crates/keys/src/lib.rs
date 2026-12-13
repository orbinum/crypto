//! Orbinum post-quantum keys.
//!
//! ```text
//! xwing     the KEM of handshakes and channels (D6, D10)
//! signing   the ML-DSA-44 key that signs an account's extrinsics
//! derive    every private key from the wallet root, with hashes only (D9)
//! address   `orbpq1` addresses and the bundles they commit to (D10)
//! ```

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod address;
pub mod derive;
pub mod signing;
pub mod xwing;
