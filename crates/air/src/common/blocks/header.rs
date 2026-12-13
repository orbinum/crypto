//! `header`: `[NOTE, v0..v4, asset, 0]`, from field-form limbs.

use orbinum_primitives::value::LIMBS;
use orbinum_primitives::{tags, Digest, DIGEST_ELEMS as DIGEST, F};
use p3_field::PrimeCharacteristicRing;

pub fn header(limbs: &[F; LIMBS], asset: F) -> Digest {
    let mut h = [F::ZERO; DIGEST];
    h[..7].copy_from_slice(&[
        F::from_u32(tags::NOTE),
        limbs[0],
        limbs[1],
        limbs[2],
        limbs[3],
        limbs[4],
        asset,
    ]);
    h
}
