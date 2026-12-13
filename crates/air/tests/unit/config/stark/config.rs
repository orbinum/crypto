//! `config`: one entropy makes one proof, byte for byte; another entropy another
//! proof of the same statement (the zero-knowledge masking); and the verifier's
//! configuration, built from zeros, accepts both. Shown on the toy steady AIR under
//! `TEST_FRI`.

use crate::unit_support::{toy_proof, toy_verifies};

#[test]
fn one_entropy_makes_one_proof() {
    let a = postcard::to_allocvec(&toy_proof(&[1; 64])).unwrap();
    let b = postcard::to_allocvec(&toy_proof(&[1; 64])).unwrap();
    assert_eq!(a, b);
}

#[test]
fn another_entropy_masks_another_proof_and_both_verify() {
    let a = toy_proof(&[1; 64]);
    let b = toy_proof(&[2; 64]);
    assert_ne!(
        postcard::to_allocvec(&a).unwrap(),
        postcard::to_allocvec(&b).unwrap()
    );
    assert!(toy_verifies(&a));
    assert!(toy_verifies(&b));
}
