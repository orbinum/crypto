//! `limbs`: a u128 value as its five limbs, least significant first: four of 26
//! bits and the top one of 24.

use p3_field::PrimeCharacteristicRing;

use super::layout::{LIMBS, LIMB_BITS, TOP_LIMB_BITS};
use crate::field::F;

pub fn limbs(v: u128) -> [F; LIMBS] {
    core::array::from_fn(|i| {
        let bits = if i == LIMBS - 1 {
            TOP_LIMB_BITS
        } else {
            LIMB_BITS
        };
        F::from_u32(((v >> (LIMB_BITS * i)) & ((1u128 << bits) - 1)) as u32)
    })
}
