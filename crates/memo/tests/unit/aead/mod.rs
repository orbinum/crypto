//! Unit tests of `aead`.
//!
//! ```text
//! seal   ChaCha20-Poly1305 under the zero nonce, ciphertext then MAC
//! open   the round trip, and every changed byte, key, aad or length refused
//! ```

mod open;
mod seal;
