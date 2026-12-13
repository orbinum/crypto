//! `limb_bits`: 26 bits that rebuild a limb below 2^26, and that cannot rebuild a
//! non-canonical one (a field element of 2^26 or more).

use orbinum_air::common::limb_bits;
use orbinum_primitives::value::LIMB_BITS;
use orbinum_primitives::F;
use p3_field::{PrimeCharacteristicRing, PrimeField32};

fn rebuilt(bits: &[F; LIMB_BITS]) -> u64 {
    bits.iter()
        .enumerate()
        .map(|(j, b)| (b.as_canonical_u32() as u64) << j)
        .sum()
}

#[test]
fn the_bits_rebuild_a_limb() {
    for v in [0u32, 1, 2, 12345, (1 << 24) - 1, (1 << LIMB_BITS) - 1] {
        let bits = limb_bits(F::from_u32(v));
        assert!(bits.iter().all(|b| *b == F::ZERO || *b == F::ONE));
        assert_eq!(rebuilt(&bits), v as u64, "{v}");
    }
}

#[test]
fn a_non_canonical_limb_is_not_rebuilt() {
    for limb in [F::from_u32(1 << LIMB_BITS), F::NEG_ONE] {
        assert_ne!(rebuilt(&limb_bits(limb)), limb.as_canonical_u32() as u64);
    }
}
