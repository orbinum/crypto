//! `@orbinum/crypto`: the wallet's view of orbinum/crypto.
//!
//! Every value crosses the boundary in one fixed form:
//!
//! - a digest (key, owner, commitment, nullifier, root, blinding) is 48 bytes as 96
//!   hex characters: 12 field elements as little-endian `u32` words. The node uses
//!   the same encoding, and non-canonical words are refused;
//! - a u128 (value, amount, fee) is a decimal string, because JS numbers stop
//!   at 2^53;
//! - witnesses and statements are JSON with camelCase keys.
//!
//! The prover's 64 bytes of entropy come from the caller
//! (`crypto.getRandomValues`): the module itself has no randomness source.
//!
//! ```text
//! api        the logic, in plain Rust so it is tested natively
//! bindings   the `#[wasm_bindgen]` exports, which only convert errors
//! ```

pub mod api;
mod bindings;

pub use bindings::*;
