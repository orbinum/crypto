//! `tag_block`: a block holding only a domain tag, `[tag, 0…]`, the left input of
//! every compression that is keyed by a tag alone (owner, nullifier, view key).

use p3_field::PrimeCharacteristicRing;

use crate::digest::{Digest, DIGEST_ELEMS};
use crate::field::F;

pub(crate) fn tag_block(tag: u32) -> Digest {
    let mut b = [F::ZERO; DIGEST_ELEMS];
    b[0] = F::from_u32(tag);
    b
}
