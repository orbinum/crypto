//! `commitment_from_hidden`: a note's commitment from its hidden owner: what the pool
//! computes on `shield`, where the depositor sends only `hidden`.

use orbinum_primitives::{note, Hasher};

use crate::api::encoding::{digest, hex_digest, u128_of};
use crate::api::error::{err, Result};

pub fn commitment_from_hidden(value: &str, asset: u32, hidden: &str) -> Result<String> {
    let cm = note::commitment_from_hidden(
        &Hasher::new(),
        u128_of(value, "value")?,
        asset,
        &digest(hidden, "hidden")?,
    )
    .map_err(|e| err("commitment", e))?;
    Ok(hex_digest(&cm))
}
