//! `digest`: a canonical digest that depends only on `seed`.

use orbinum_primitives::{Digest, F};
use p3_field::PrimeCharacteristicRing;

pub fn digest(seed: u32) -> Digest {
    core::array::from_fn(|i| {
        F::from_u32(seed.wrapping_mul(0x9E37_79B9).wrapping_add(i as u32) % (1 << 30))
    })
}
