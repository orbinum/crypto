//! `owner`: the owner of a spending key, both digests in hex.

use orbinum_primitives::{note, Hasher};

use crate::api::encoding::{digest, hex_digest};
use crate::api::error::Result;

pub fn owner(sk: &str) -> Result<String> {
    Ok(hex_digest(&note::owner(&Hasher::new(), &digest(sk, "sk")?)))
}
