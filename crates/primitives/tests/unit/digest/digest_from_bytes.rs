//! `digest_from_bytes` inverts `digest_to_bytes` and refuses a word at or above p in
//! any position, so a digest has one encoding.

use orbinum_primitives::{
    digest_from_bytes, digest_to_bytes, Error, DIGEST_BYTES, DIGEST_ELEMS, F,
};
use p3_field::{PrimeCharacteristicRing, PrimeField32};

use crate::support::Rng;

#[test]
fn digest_bytes_round_trip_and_reject_non_canonical_words() {
    let mut rng = Rng(1);
    let d = rng.digest();
    assert_eq!(digest_from_bytes(&digest_to_bytes(&d)), Ok(d));
    let mut bytes = digest_to_bytes(&d);
    bytes[4..8].copy_from_slice(&F::ORDER_U32.to_le_bytes());
    assert_eq!(digest_from_bytes(&bytes), Err(Error::NonCanonicalElement));
}

#[test]
fn zero_bytes_are_the_zero_digest() {
    assert_eq!(
        digest_from_bytes(&[0u8; DIGEST_BYTES]),
        Ok([F::ZERO; DIGEST_ELEMS])
    );
}

#[test]
fn p_minus_one_is_accepted_in_every_position() {
    for i in 0..DIGEST_ELEMS {
        let mut bytes = [0u8; DIGEST_BYTES];
        bytes[4 * i..4 * i + 4].copy_from_slice(&(F::ORDER_U32 - 1).to_le_bytes());
        let d = digest_from_bytes(&bytes).unwrap();
        assert_eq!(d[i], F::NEG_ONE);
    }
}

#[test]
fn a_word_at_or_above_p_is_refused_in_every_position() {
    for word in [F::ORDER_U32, F::ORDER_U32 + 1, u32::MAX] {
        for i in 0..DIGEST_ELEMS {
            let mut bytes = [0u8; DIGEST_BYTES];
            bytes[4 * i..4 * i + 4].copy_from_slice(&word.to_le_bytes());
            assert_eq!(digest_from_bytes(&bytes), Err(Error::NonCanonicalElement));
        }
    }
}
