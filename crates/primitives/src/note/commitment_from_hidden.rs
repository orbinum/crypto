//! `commitment_from_hidden`: `cm = C(header, hidden)`. Value and asset sit in the
//! outer layer so the pool can compute it on `shield` from the hidden owner alone.

use super::header::header;
use crate::digest::Digest;
use crate::error::Error;
use crate::hasher::Hasher;

pub fn commitment_from_hidden(
    h: &Hasher,
    value: u128,
    asset: u32,
    hidden: &Digest,
) -> Result<Digest, Error> {
    Ok(h.compress(&header(value, asset)?, hidden))
}
