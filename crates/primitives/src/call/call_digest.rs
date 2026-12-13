//! `call_digest = C(view, call_block(index))`: the public value of a call spend.
//! The chain keeps it next to its account, so a later call from that account must
//! present the same 48 bytes, not only the 20 the address shows.

use super::call_block::call_block;
use crate::digest::Digest;
use crate::error::Error;
use crate::hasher::Hasher;

pub fn call_digest(h: &Hasher, view: &Digest, index: u32) -> Result<Digest, Error> {
    Ok(h.compress(view, &call_block(index)?))
}
