//! `tag_block`: a domain tag followed by zeros.

use orbinum_primitives::{Digest, DIGEST_ELEMS as DIGEST, F};
use p3_field::PrimeCharacteristicRing;

pub fn tag_block(tag: u32) -> Digest {
    let mut b = [F::ZERO; DIGEST];
    b[0] = F::from_u32(tag);
    b
}
