//! Unit tests of `config::sha3`.
//!
//! ```text
//! sha3_384   the commitment hash: FIPS 202 vectors, and buffering that does not show
//! sha3_256   the transcript hash: slices hash as their concatenation
//! ```

mod sha3_256;
mod sha3_384;
