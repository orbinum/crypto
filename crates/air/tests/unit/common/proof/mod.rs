//! Unit tests of `common::proof`, on toy proofs (`support/unit`).
//!
//! ```text
//! wire/    the bytes of any value: fixed-width integers, LEB128 lengths
//! encode   a proof's bytes
//! decode   the size, encoding and height checks, in that order
//! ```

mod decode;
mod encode;
mod wire;
