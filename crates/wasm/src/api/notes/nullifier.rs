//! `nullifier`: the nullifier of a commitment under a spending key.

use orbinum_primitives::{note, Hasher};

use crate::api::encoding::{digest, hex_digest};
use crate::api::error::Result;

pub fn nullifier(commitment: &str, sk: &str) -> Result<String> {
    Ok(hex_digest(&note::nullifier(
        &Hasher::new(),
        &digest(commitment, "commitment")?,
        &digest(sk, "sk")?,
    )))
}
