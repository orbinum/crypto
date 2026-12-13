//! `concat`: two halves, the permutation input of one compression.

use orbinum_primitives::{Digest, DIGEST_ELEMS as DIGEST, F};
use p3_field::PrimeCharacteristicRing;

use crate::common::permutation::WIDTH;

pub fn concat(l: &Digest, r: &Digest) -> [F; WIDTH] {
    let mut s = [F::ZERO; WIDTH];
    s[..DIGEST].copy_from_slice(l);
    s[DIGEST..].copy_from_slice(r);
    s
}
