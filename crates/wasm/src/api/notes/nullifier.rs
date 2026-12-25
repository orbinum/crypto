//! `nullifier`: the nullifier of a commitment at leaf `position` of the pool's tree `tree`
//! under a nullifier key (`nullifier_key`). A position a tree has no leaf at is refused
//! (`OutsideTheTree`). A wallet splits a pool-wide leaf index by the chain's leaves per tree.

use orbinum_primitives::merkle::TREE_DEPTH;
use orbinum_primitives::note;

use crate::api::encoding::{digest, hex_digest};
use crate::api::error::{err, Result};
use crate::api::hash::hasher;

pub fn nullifier(commitment: &str, tree: u32, position: u32, nk: &str) -> Result<String> {
    if position >= 1 << TREE_DEPTH {
        return Err(err("position", "OutsideTheTree"));
    }
    Ok(hex_digest(&note::nullifier(
        hasher(),
        &digest(commitment, "commitment")?,
        tree,
        position,
        &digest(nk, "nk")?,
    )))
}
