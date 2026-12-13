//! `SecretKey`: `sign` with zero randomness is FIPS 204's deterministic `ML-DSA.Sign`,
//! as the crate itself builds it, so the context prefix is `0 ‖ len ‖ ctx`; fresh
//! randomness gives another signature that verifies too; a seed is its key; a context
//! over 255 bytes is refused.

use ml_dsa::{ExpandedSigningKey, MlDsa44, Seed};
use orbinum_keys::signing::{SecretKey, EXTRINSIC_CONTEXT};

const MSG: &[u8] = b"orbinum";

#[test]
fn zero_randomness_is_the_deterministic_variant() {
    let sig = SecretKey::from_seed([9; 32])
        .sign(EXTRINSIC_CONTEXT, MSG, &[0; 32])
        .unwrap();
    let reference = ExpandedSigningKey::<MlDsa44>::from_seed(&Seed::from([9; 32]))
        .sign_deterministic(MSG, EXTRINSIC_CONTEXT)
        .unwrap();
    assert_eq!(sig[..], reference.encode()[..]);
}

#[test]
fn hedged_signatures_differ_and_verify() {
    let sk = SecretKey::from_seed([9; 32]);
    let a = sk.sign(EXTRINSIC_CONTEXT, MSG, &[1; 32]).unwrap();
    let b = sk.sign(EXTRINSIC_CONTEXT, MSG, &[2; 32]).unwrap();
    assert_ne!(a, b);
    assert!(sk.public_key().verify(EXTRINSIC_CONTEXT, MSG, &a));
    assert!(sk.public_key().verify(EXTRINSIC_CONTEXT, MSG, &b));
}

#[test]
fn a_seed_is_its_key() {
    let a = SecretKey::from_seed([4; 32]).public_key();
    assert!(a == SecretKey::from_seed([4; 32]).public_key());
    assert!(a != SecretKey::from_seed([5; 32]).public_key());
}

#[test]
fn a_context_over_255_bytes_is_refused() {
    assert!(SecretKey::from_seed([4; 32])
        .sign(&[0; 256], MSG, &[0; 32])
        .is_none());
}
