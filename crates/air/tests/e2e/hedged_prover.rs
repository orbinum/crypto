//! The provers' hedged masking (`prover_seeds`), both AIRs, under `PARAMS`.
//!
//! `entropy_of_zeros_is_refused`: `prove` returns `ProveError::Entropy` before any
//! proving.
//!
//! `a_retried_proof_repeats_itself`: one witness and one entropy make one proof, byte
//! for byte, so a wallet that retries sends nothing new. The sequential prover's, the
//! one the wallet ships: with `parallel`, Plonky3's threads draw the masking from its
//! shared generator in no fixed order, so this test is not built then.
//!
//! `one_entropy_masks_two_statements_apart`: the failure the hedge exists for. Two
//! spends that differ only in their memo hash, so their challenges differ, are proven
//! with the same entropy: their seeds differ, and both proofs verify. Without the
//! hedge both would be masked by the same salts and polynomials.

use orbinum_air::config::{prover_seeds, ProverSeeds};
use orbinum_air::transfer::{self, Shape};
use orbinum_air::unshield::{self, TRACE_ROWS};

use crate::support::transfer::witness as transfer_witness;
use crate::support::unshield::witness as unshield_witness;
use crate::support::CHAIN;
use crate::support::ORB;

fn unshield_seeds(w: &unshield::UnshieldWitness, entropy: &[u8; 64]) -> ProverSeeds {
    let s = w.statement().unwrap();
    let trace = w.raw().unwrap().trace(TRACE_ROWS);
    prover_seeds(
        s.kind().air_id(),
        &CHAIN,
        &s.public_values().unwrap(),
        &trace,
        entropy,
    )
    .unwrap()
}

fn transfer_seeds(w: &transfer::TransferWitness, entropy: &[u8; 64]) -> ProverSeeds {
    let s = w.statement().unwrap();
    let raw = w.raw().unwrap();
    let trace = raw.trace(raw.shape.rows());
    prover_seeds(
        raw.shape.air_id(),
        &CHAIN,
        &s.public_values().unwrap(),
        &trace,
        entropy,
    )
    .unwrap()
}

#[test]
fn entropy_of_zeros_is_refused() {
    let w = unshield_witness(10 * ORB, 5 * ORB, ORB / 1000);
    assert_eq!(
        unshield::prove(&w, &CHAIN, &[0; 64]).err(),
        Some(unshield::ProveError::Entropy)
    );
    let w = transfer_witness(Shape::N2, &[1000 * ORB], &[400 * ORB, 599 * ORB], ORB);
    assert_eq!(
        transfer::prove(&w, &CHAIN, &[0; 64]).err(),
        Some(transfer::ProveError::Entropy)
    );
}

#[cfg(not(feature = "parallel"))]
#[test]
fn a_retried_proof_repeats_itself() {
    let w = unshield_witness(10 * ORB, 5 * ORB, ORB / 1000);
    let (_, a) = unshield::prove(&w, &CHAIN, &[3; 64]).unwrap();
    let (_, b) = unshield::prove(&w, &CHAIN, &[3; 64]).unwrap();
    assert_eq!(a, b);
    let w = transfer_witness(Shape::N2, &[1000 * ORB], &[400 * ORB, 599 * ORB], ORB);
    let (_, a) = transfer::prove(&w, &CHAIN, &[3; 64]).unwrap();
    let (_, b) = transfer::prove(&w, &CHAIN, &[3; 64]).unwrap();
    assert_eq!(a, b);
}

#[test]
fn one_entropy_masks_two_statements_apart() {
    let entropy = [4; 64];

    let a = unshield_witness(10 * ORB, 5 * ORB, ORB / 1000);
    let mut b = a.clone();
    b.memo_hash[0] ^= 1;
    assert_ne!(unshield_seeds(&a, &entropy), unshield_seeds(&b, &entropy));
    for w in [&a, &b] {
        let (s, proof) = unshield::prove(w, &CHAIN, &entropy).unwrap();
        unshield::verify(&s, &CHAIN, &proof).expect("verify");
    }

    let a = transfer_witness(Shape::N2, &[1000 * ORB], &[400 * ORB, 599 * ORB], ORB);
    let mut b = a.clone();
    b.memo_hash[0] ^= 1;
    assert_ne!(transfer_seeds(&a, &entropy), transfer_seeds(&b, &entropy));
    for w in [&a, &b] {
        let (s, proof) = transfer::prove(w, &CHAIN, &entropy).unwrap();
        transfer::verify(&s, &CHAIN, &proof).expect("verify");
    }
}
