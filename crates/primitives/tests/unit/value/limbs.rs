//! `limbs` splits a u128 least significant first into four 26-bit limbs and a 24-bit
//! top one, every limb in range.

use orbinum_primitives::value::{limbs, LIMBS, LIMB_BITS, TOP_LIMB_BITS};
use orbinum_primitives::F;
use p3_field::{PrimeCharacteristicRing, PrimeField32};

use crate::support::Rng;

#[test]
fn the_layout_covers_128_bits() {
    assert_eq!(LIMBS, 5);
    assert_eq!(LIMB_BITS, 26);
    assert_eq!(TOP_LIMB_BITS, 24);
    assert_eq!(LIMB_BITS * (LIMBS - 1) + TOP_LIMB_BITS, 128);
}

#[test]
fn zero_and_one() {
    assert_eq!(limbs(0), [F::ZERO; LIMBS]);
    assert_eq!(limbs(1), [F::ONE, F::ZERO, F::ZERO, F::ZERO, F::ZERO]);
}

#[test]
fn a_limb_boundary_carries_into_the_next_limb() {
    assert_eq!(
        limbs(1 << LIMB_BITS),
        [F::ZERO, F::ONE, F::ZERO, F::ZERO, F::ZERO]
    );
    assert_eq!(
        limbs(1u128 << (LIMB_BITS * (LIMBS - 1))),
        [F::ZERO, F::ZERO, F::ZERO, F::ZERO, F::ONE]
    );
}

#[test]
fn the_maximum_fills_every_limb() {
    let full = F::from_u32((1 << LIMB_BITS) - 1);
    let top = F::from_u32((1 << TOP_LIMB_BITS) - 1);
    assert_eq!(limbs(u128::MAX), [full, full, full, full, top]);
}

#[test]
fn every_limb_is_in_range() {
    let mut rng = Rng(300);
    for _ in 0..32 {
        let l = limbs(rng.u128());
        for x in &l[..LIMBS - 1] {
            assert!(x.as_canonical_u32() < 1 << LIMB_BITS);
        }
        assert!(l[LIMBS - 1].as_canonical_u32() < 1 << TOP_LIMB_BITS);
    }
}
