//! `from_limbs`: the inverse of `limbs`. `None` for limbs the range checks refuse: one at
//! or above 2^LIMB_BITS, or a top limb at or above 2^TOP_LIMB_BITS, which no u128 has.

use p3_field::PrimeField32;

use super::layout::{LIMBS, LIMB_BITS, TOP_LIMB_BITS};
use crate::field::F;

pub fn from_limbs(l: &[F; LIMBS]) -> Option<u128> {
    let mut value = 0u128;
    for (i, x) in l.iter().enumerate() {
        let bits = if i + 1 == LIMBS {
            TOP_LIMB_BITS
        } else {
            LIMB_BITS
        };
        let limb = x.as_canonical_u32();
        if limb >> bits != 0 {
            return None;
        }
        value |= u128::from(limb) << (LIMB_BITS * i);
    }
    Some(value)
}
