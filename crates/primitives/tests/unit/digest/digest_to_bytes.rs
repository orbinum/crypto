//! `digest_to_bytes` writes element `i` as the little-endian `u32` word at bytes
//! `4i..4i + 4`, canonical (p − 1 is `p − 1`, not its Montgomery form), 48 bytes.

use orbinum_primitives::{digest_to_bytes, DIGEST_BYTES, DIGEST_ELEMS, F};
use p3_field::{PrimeCharacteristicRing, PrimeField32};

use crate::support::Rng;

#[test]
fn the_zero_digest_is_all_zero_bytes() {
    assert_eq!(
        digest_to_bytes(&[F::ZERO; DIGEST_ELEMS]),
        [0u8; DIGEST_BYTES]
    );
}

#[test]
fn each_element_is_its_canonical_little_endian_word() {
    let d: [F; DIGEST_ELEMS] = core::array::from_fn(|i| F::from_u32(0x0102_0304 + i as u32));
    let bytes = digest_to_bytes(&d);
    for (i, x) in d.iter().enumerate() {
        assert_eq!(bytes[4 * i..4 * i + 4], x.as_canonical_u32().to_le_bytes());
    }
    assert_eq!(bytes[..4], [0x04, 0x03, 0x02, 0x01]);
}

#[test]
fn the_largest_element_is_p_minus_one() {
    let mut d = [F::ZERO; DIGEST_ELEMS];
    d[DIGEST_ELEMS - 1] = F::NEG_ONE;
    let bytes = digest_to_bytes(&d);
    assert_eq!(bytes[DIGEST_BYTES - 4..], (F::ORDER_U32 - 1).to_le_bytes());
}

#[test]
fn distinct_digests_have_distinct_bytes() {
    let mut rng = Rng(100);
    let (a, b) = (rng.digest(), rng.digest());
    assert_ne!(digest_to_bytes(&a), digest_to_bytes(&b));
    assert_eq!(digest_to_bytes(&a), digest_to_bytes(&a));
}
