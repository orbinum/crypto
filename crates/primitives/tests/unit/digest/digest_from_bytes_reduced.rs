//! `digest_from_bytes_reduced` agrees with `digest_from_bytes` on canonical bytes and
//! reduces a word at or above p mod p, so two encodings meet in one digest.

use orbinum_primitives::{
    digest_from_bytes, digest_from_bytes_reduced, digest_to_bytes, DIGEST_BYTES, F,
};
use p3_field::{PrimeCharacteristicRing, PrimeField32};

use crate::support::Rng;

#[test]
fn canonical_bytes_decode_as_the_strict_decoder() {
    let mut rng = Rng(200);
    for _ in 0..4 {
        let bytes = digest_to_bytes(&rng.digest());
        assert_eq!(
            Ok(digest_from_bytes_reduced(&bytes)),
            digest_from_bytes(&bytes)
        );
    }
}

#[test]
fn non_canonical_words_are_reduced_mod_p() {
    let mut bytes = [0u8; DIGEST_BYTES];
    bytes[0..4].copy_from_slice(&F::ORDER_U32.to_le_bytes());
    bytes[4..8].copy_from_slice(&(F::ORDER_U32 + 5).to_le_bytes());
    bytes[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
    let d = digest_from_bytes_reduced(&bytes);
    assert_eq!(d[0], F::ZERO);
    assert_eq!(d[1], F::from_u32(5));
    assert_eq!(d[2].as_canonical_u32(), u32::MAX % F::ORDER_U32);
}

#[test]
fn two_encodings_meet_in_one_digest() {
    let mut canonical = [0u8; DIGEST_BYTES];
    canonical[0..4].copy_from_slice(&3u32.to_le_bytes());
    let mut other = canonical;
    other[0..4].copy_from_slice(&(F::ORDER_U32 + 3).to_le_bytes());
    assert_ne!(canonical, other);
    assert_eq!(
        digest_from_bytes_reduced(&canonical),
        digest_from_bytes_reduced(&other)
    );
}
