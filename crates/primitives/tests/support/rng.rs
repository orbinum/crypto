//! `Rng`: SplitMix64, a fixed, documented generator, so other languages can rebuild
//! the inputs of `vectors/primitives.json`.
//!
//! `next`: the next 64-bit output. `element`: a field element, the output mod p.
//! `digest`: 12 elements. `u128`: two outputs, the first one high.

use orbinum_primitives::{Digest, F};
use p3_field::{PrimeCharacteristicRing, PrimeField32};

pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn element(&mut self) -> F {
        F::from_u32((self.next() % F::ORDER_U32 as u64) as u32)
    }

    pub fn digest(&mut self) -> Digest {
        core::array::from_fn(|_| self.element())
    }

    pub fn u128(&mut self) -> u128 {
        ((self.next() as u128) << 64) | self.next() as u128
    }
}
