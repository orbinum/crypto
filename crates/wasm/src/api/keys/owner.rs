//! `owner`: the owner of a spending key, both digests in hex.

use orbinum_primitives::note;

use crate::api::encoding::{digest, hex_digest};
use crate::api::error::Result;
use crate::api::hash::hasher;

pub fn owner(sk: &str) -> Result<String> {
    Ok(hex_digest(&note::owner(hasher(), &digest(sk, "sk")?)))
}
