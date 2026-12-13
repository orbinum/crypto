//! `commitment`: `cm = C(header, C(owner, blinding))`, the commitment built from the
//! owner and the blinding, as the wallet builds it; the same digest
//! `commitment_from_hidden` gives for the hidden owner.

use super::commitment_from_hidden::commitment_from_hidden;
use super::hidden_owner::hidden_owner;
use crate::digest::Digest;
use crate::error::Error;
use crate::hasher::Hasher;

pub fn commitment(
    h: &Hasher,
    value: u128,
    asset: u32,
    owner: &Digest,
    blinding: &Digest,
) -> Result<Digest, Error> {
    commitment_from_hidden(h, value, asset, &hidden_owner(h, owner, blinding))
}
