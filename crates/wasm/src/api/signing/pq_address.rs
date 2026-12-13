//! `pq_address`: the EVM address of an ML-DSA-44 public key, in hex.

use super::public_key::public_key;
use crate::api::error::Result;

pub fn pq_address(public_key_hex: &str) -> Result<String> {
    Ok(hex::encode(public_key(public_key_hex)?.address()))
}
