//! `from_limbs` inverts `limbs`, weighs limb `i` by 2^(26 i), and refuses a limb at or
//! above 2^26, or a top limb at or above 2^24, that no u128 has.

use orbinum_primitives::value::{from_limbs, limbs, LIMB_BITS, TOP_LIMB_BITS};
use orbinum_primitives::F;
use p3_field::PrimeCharacteristicRing;

use crate::support::Rng;

#[test]
fn limbs_round_trip() {
    let mut rng = Rng(2);
    for v in [0, 1, (1 << 26) - 1, 1 << 26, u128::MAX, rng.u128()] {
        assert_eq!(from_limbs(&limbs(v)), Some(v));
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
    assert_eq!(from_limbs(&l), Some(expected));
}

#[test]
fn limbs_out_of_range_are_refused() {
    let top = F::from_u32((1 << TOP_LIMB_BITS) - 1);
    let max = F::from_u32((1 << LIMB_BITS) - 1);
    assert_eq!(from_limbs(&[max, max, max, max, top]), Some(u128::MAX));
    let wide = F::from_u32(1 << LIMB_BITS);
    for i in 0..4 {
        let mut l = [F::ZERO; 5];
        l[i] = wide;
        assert_eq!(from_limbs(&l), None, "limb {i}");
    }
    assert_eq!(
        from_limbs(&[
            F::ZERO,
            F::ZERO,
            F::ZERO,
            F::ZERO,
            F::from_u32(1 << TOP_LIMB_BITS)
        ]),
        None
    );
    assert_eq!(from_limbs(&[F::NEG_ONE; 5]), None);
}
