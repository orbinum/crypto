//! `config`: one entropy makes one proof, byte for byte; another entropy another
//! proof of the same statement (the zero-knowledge masking); and the verifier's
//! configuration, built from zeros, accepts both. A proof verifies only under the
//! AIR name and the chain it was made for: the transcript starts from both. Shown on
//! the toy steady AIR under `TEST_FRI`.

use orbinum_air::common::proof::wire::to_bytes;

use crate::support::CHAIN;
use crate::unit_support::{toy_proof, toy_verifies};

const AIR: &str = "orbinum/test/steady";

#[test]
fn one_entropy_makes_one_proof() {
    let a = to_bytes(&toy_proof(AIR, &CHAIN, &[1; 64])).unwrap();
    let b = to_bytes(&toy_proof(AIR, &CHAIN, &[1; 64])).unwrap();
    assert_eq!(a, b);
}

#[test]
fn another_entropy_masks_another_proof_and_both_verify() {
    let a = toy_proof(AIR, &CHAIN, &[1; 64]);
    let b = toy_proof(AIR, &CHAIN, &[2; 64]);
    assert_ne!(to_bytes(&a).unwrap(), to_bytes(&b).unwrap());
    assert!(toy_verifies(AIR, &CHAIN, &a));
    assert!(toy_verifies(AIR, &CHAIN, &b));
}

#[test]
fn a_proof_verifies_only_under_its_air_name_and_chain() {
    let proof = toy_proof(AIR, &CHAIN, &[1; 64]);
    assert!(toy_verifies(AIR, &CHAIN, &proof));
    assert!(
        !toy_verifies("orbinum/test/other", &CHAIN, &proof),
        "AIR name"
    );
    for byte in [0, 31] {
        let mut other = CHAIN;
        other[byte] ^= 1;
        assert!(!toy_verifies(AIR, &other, &proof), "chain byte {byte}");
    }
}
