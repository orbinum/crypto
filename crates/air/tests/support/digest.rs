//! `digest`: a canonical digest that depends only on `seed`, the fixture every AIR
//! test builds its keys, blindings and siblings from.

use orbinum_primitives::{Digest, F};
use p3_field::{PrimeCharacteristicRing, PrimeField32};

pub fn digest(seed: u32) -> Digest {
    core::array::from_fn(|i| {
        F::from_u32(seed.wrapping_mul(2_654_435_761).wrapping_add(i as u32) % F::ORDER_U32)
    })
}
