//! `nullifier_key`: the nullifier key of a spending key, both digests in hex. It
//! computes the nullifiers of the key's notes, and cannot spend them.

use orbinum_primitives::note;

use crate::api::encoding::{digest, hex_digest};
use crate::api::error::Result;
use crate::api::hash::hasher;

pub fn nullifier_key(sk: &str) -> Result<String> {
    Ok(hex_digest(&note::nullifier_key(
        hasher(),
        &digest(sk, "sk")?,
    )))
}
