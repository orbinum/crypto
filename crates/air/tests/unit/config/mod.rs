//! Unit tests of `config`.
//!
//! ```text
//! params     the pinned settings, Plonky3's form of them, the ZK trace height
//! security   the soundness of an AIR under some settings
//! sha3       SHA3-384 and SHA3-256 as FIPS 202 defines them
//! stark      the configuration built from the prover's seeds, and the seeds
//! ```

mod params;
mod security;
mod sha3;
mod stark;
