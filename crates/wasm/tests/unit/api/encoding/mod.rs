//! Unit tests of `encoding`, which is crate-private: each is seen through the functions
//! that decode or encode with it.
//!
//! ```text
//! bytes        `0x` or not, the length, and hex refused
//! bytes32      32 bytes, `0x` or not, and any other length refused
//! digest       a canonical digest accepted, a word at p or above refused
//! hex_digest   the 48 bytes of a digest in lowercase hex
//! u128_of      every u128 in decimal, and anything else refused
//! json         JSON refused, and fields the shape does not have
//! entropy      exactly 64 bytes
//! randomness   exactly 32 bytes
//! ```

mod bytes;
mod bytes32;
mod digest;
mod entropy;
mod hex_digest;
mod json;
mod randomness;
mod u128_of;
