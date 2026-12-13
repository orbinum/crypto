//! `bytes32`: 32 bytes from hex, with or without `0x`.

use super::bytes::bytes;
use crate::api::error::Result;

pub fn bytes32(s: &str, what: &str) -> Result<[u8; 32]> {
    bytes(s, what)
}
