//! `nullifier`: the nullifier of a commitment at its leaf `position` under a nullifier key
//! (`nullifier_key`). A position the tree has no leaf at is refused (`OutsideTheTree`).

use orbinum_primitives::merkle::TREE_DEPTH;
use orbinum_primitives::note;

use crate::api::encoding::{digest, hex_digest};
use crate::api::error::{err, Result};
use crate::api::hash::hasher;

pub fn nullifier(commitment: &str, position: u32, nk: &str) -> Result<String> {
    if position >= 1 << TREE_DEPTH {
        return Err(err("position", "OutsideTheTree"));
    }
    Ok(hex_digest(&note::nullifier(
        hasher(),
        &digest(commitment, "commitment")?,
        position,
        &digest(nk, "nk")?,
    )))
}
