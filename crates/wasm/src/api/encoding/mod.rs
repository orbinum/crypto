//! How values cross the boundary. `bytes` and `bytes32` take hex with or without
//! `0x`; `digest` takes the 48 bytes of a digest and refuses non-canonical words;
//! `u128_of` takes a decimal string.
//!
//! ```text
//! bytes        N bytes from hex
//! bytes32      32 bytes from hex
//! digest       a digest from the hex of its 48 bytes
//! hex_digest   a digest as the hex of its 48 bytes
//! u128_of      a u128 from a decimal string
//! json         a value from JSON
//! entropy      the prover's entropy
//! randomness   a signature's randomness
//! ```

mod bytes;
mod bytes32;
mod digest;
mod entropy;
mod hex_digest;
mod json;
mod randomness;
mod u128_of;

pub use bytes::bytes;
pub use bytes32::bytes32;
pub use digest::digest;
pub use entropy::entropy;
pub use hex_digest::hex_digest;
pub use json::json;
pub use randomness::randomness;
pub use u128_of::u128_of;
