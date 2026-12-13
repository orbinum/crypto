//! `from_limbs` inverts `limbs`, and weighs limb `i` by 2^(26 i).

use orbinum_primitives::value::{from_limbs, limbs, LIMB_BITS};
use orbinum_primitives::F;
use p3_field::PrimeCharacteristicRing;

use crate::support::Rng;

#[test]
fn limbs_round_trip() {
    let mut rng = Rng(2);
    for v in [0, 1, (1 << 26) - 1, 1 << 26, u128::MAX, rng.u128()] {
        assert_eq!(from_limbs(&limbs(v)), v);
    }
}

#[test]
fn limb_i_weighs_two_to_the_26_i() {
    let l = [
        F::from_u32(1),
        F::from_u32(2),
        F::from_u32(3),
        F::from_u32(4),
        F::from_u32(5),
    ];
    let expected: u128 = (1..=5u128)
        .map(|k| k << (LIMB_BITS as u128 * (k - 1)))
        .sum();
    assert_eq!(from_limbs(&l), expected);
}
