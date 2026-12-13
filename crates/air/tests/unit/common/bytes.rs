//! `bytes_to_limbs16`: limb i is bytes 2i and 2i + 1, little-endian, so every limb
//! is below 2^16 and two inputs that differ in any byte differ in a limb.

use orbinum_air::common::bytes_to_limbs16;
use orbinum_primitives::F;
use p3_field::{PrimeCharacteristicRing, PrimeField32};

#[test]
fn limb_i_is_bytes_2i_and_2i_plus_1_little_endian() {
    let bytes: [u8; 32] = core::array::from_fn(|i| (i * 37 + 11) as u8);
    let limbs = bytes_to_limbs16(&bytes);
    for i in 0..16 {
        assert_eq!(
            limbs[i],
            F::from_u32(bytes[2 * i] as u32 + 256 * bytes[2 * i + 1] as u32)
        );
    }
    assert!(bytes_to_limbs16(&[0xff; 32])
        .iter()
        .all(|l| l.as_canonical_u32() == 0xffff));
}

#[test]
fn every_byte_changes_a_limb() {
    let base = bytes_to_limbs16(&[0x5a; 32]);
    for i in 0..32 {
        let mut bytes = [0x5a; 32];
        bytes[i] ^= 1;
        assert_ne!(bytes_to_limbs16(&bytes), base, "byte {i}");
    }
}
