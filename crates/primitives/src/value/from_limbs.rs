//! `from_limbs`: the inverse of `limbs`, for limbs that pass the range checks.

use p3_field::PrimeField32;

use super::layout::{LIMBS, LIMB_BITS};
use crate::field::F;

pub fn from_limbs(l: &[F; LIMBS]) -> u128 {
    l.iter()
        .enumerate()
        .map(|(i, x)| (x.as_canonical_u32() as u128) << (LIMB_BITS * i))
        .sum()
}
