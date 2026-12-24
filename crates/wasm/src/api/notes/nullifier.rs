//! `nullifier`: the nullifier of a commitment under a nullifier key (`nullifier_key`).

use orbinum_primitives::note;

use crate::api::encoding::{digest, hex_digest};
use crate::api::error::Result;
use crate::api::hash::hasher;

pub fn nullifier(commitment: &str, nk: &str) -> Result<String> {
    Ok(hex_digest(&note::nullifier(
        hasher(),
        &digest(commitment, "commitment")?,
        &digest(nk, "nk")?,
    )))
}
