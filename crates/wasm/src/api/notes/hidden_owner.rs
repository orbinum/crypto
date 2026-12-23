//! `hidden_owner`: the hidden owner of an owner and a blinding.

use orbinum_primitives::note;

use crate::api::encoding::{digest, hex_digest};
use crate::api::error::Result;
use crate::api::hash::hasher;

pub fn hidden_owner(owner: &str, blinding: &str) -> Result<String> {
    Ok(hex_digest(&note::hidden_owner(
        hasher(),
        &digest(owner, "owner")?,
        &digest(blinding, "blinding")?,
    )))
}
