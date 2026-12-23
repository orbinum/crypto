//! `note_commitment`: the commitment of a note of `value` of `asset` to `owner`.

use orbinum_primitives::note;

use crate::api::encoding::{digest, hex_digest, u128_of};
use crate::api::error::{err, Result};
use crate::api::hash::hasher;

pub fn note_commitment(value: &str, asset: u32, owner: &str, blinding: &str) -> Result<String> {
    let cm = note::commitment(
        hasher(),
        u128_of(value, "value")?,
        asset,
        &digest(owner, "owner")?,
        &digest(blinding, "blinding")?,
    )
    .map_err(|e| err("commitment", e))?;
    Ok(hex_digest(&cm))
}
