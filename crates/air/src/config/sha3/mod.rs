//! SHA3 (FIPS 202), the STARK's commitment and transcript hash (D14).
//! `tiny-keccak` is `no_std`, so the runtime verifier runs the same code.
//!
//! ```text
//! sha3_384   Sha3_384: Merkle leaves and nodes, and its digest width
//! sha3_256   Sha3_256: the Fiat–Shamir transcript
//! ```

mod sha3_256;
mod sha3_384;

pub use sha3_256::Sha3_256;
pub use sha3_384::{Sha3_384, SHA3_384_WORDS};
