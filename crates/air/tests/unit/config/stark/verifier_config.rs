//! `verifier_config`: its masking is public. Anything it proves is the same proof for
//! everyone who runs it, so it verifies and never proves; a hedged prover's proof of the
//! same statement differs from it. Shown on the toy steady AIR under `TEST_FRI`.

use orbinum_air::common::proof::wire::to_bytes;
use orbinum_air::config::verifier_config;

use crate::support::{CHAIN, TEST_FRI};
use crate::unit_support::{toy_proof, toy_proof_with, toy_verifies};

const AIR: &str = "orbinum/test/steady";

#[test]
fn its_masking_is_the_same_for_everyone() {
    let a = to_bytes(&toy_proof_with(&verifier_config(&TEST_FRI, AIR, &CHAIN))).unwrap();
    let b = to_bytes(&toy_proof_with(&verifier_config(&TEST_FRI, AIR, &CHAIN))).unwrap();
    assert_eq!(a, b);
    assert_ne!(a, to_bytes(&toy_proof(AIR, &CHAIN, &[1; 64])).unwrap());
}

#[test]
fn it_verifies_a_hedged_proof() {
    assert!(toy_verifies(AIR, &CHAIN, &toy_proof(AIR, &CHAIN, &[3; 64])));
}
