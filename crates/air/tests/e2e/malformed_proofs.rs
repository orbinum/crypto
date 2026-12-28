//! Proofs a prover reshaped are refused with an error, never a panic (W2). Each keeps
//! its size and height, so only Plonky3's own shape checks stand between it and the
//! constraint evaluation, which indexes the opened rows without bounds checks; these
//! tests pin that it keeps checking.
//!
//! `every_shape_change_is_refused`: each change of `shape_changes`, on an unshield and
//! on the transfer's smallest shape, through `verify` and a kept `Verifier`.
//!
//! `a_flipped_or_cut_proof_is_refused`: a byte flipped at a hundred places spread over
//! the proof, and the proof cut at as many lengths.

use orbinum_air::{transfer, unshield};

use crate::e2e_support::proof::{reshaped, shape_changes};
use crate::support::transfer::witness as transfer_witness;
use crate::support::unshield::witness as unshield_witness;
use crate::support::CHAIN;
use crate::support::ORB;

#[test]
fn every_shape_change_is_refused() {
    let w = unshield_witness(10 * ORB, 5 * ORB, ORB / 1000);
    let (statement, proof) = unshield::prove(&w, &CHAIN, &[7; 64]).expect("prove");
    let verifier = unshield::Verifier::new();
    for (name, change) in shape_changes() {
        let bad = reshaped(&proof, change);
        assert!(
            unshield::verify(&statement, &CHAIN, &bad).is_err(),
            "unshield: {name}"
        );
        assert!(
            verifier.verify(&statement, &CHAIN, &bad).is_err(),
            "unshield, kept: {name}"
        );
    }

    let shape = transfer::Shape::ALL[0];
    let w = transfer_witness(shape, &[1000 * ORB], &[400 * ORB, 599 * ORB], ORB);
    let (statement, proof) = transfer::prove(&w, &CHAIN, &[9; 64]).expect("prove");
    let verifier = transfer::Verifier::new();
    for (name, change) in shape_changes() {
        let bad = reshaped(&proof, change);
        assert!(
            transfer::verify(&statement, &CHAIN, &bad).is_err(),
            "transfer: {name}"
        );
        assert!(
            verifier.verify(&statement, &CHAIN, &bad).is_err(),
            "transfer, kept: {name}"
        );
    }
}

#[test]
fn a_flipped_or_cut_proof_is_refused() {
    let w = unshield_witness(10 * ORB, 5 * ORB, ORB / 1000);
    let (statement, proof) = unshield::prove(&w, &CHAIN, &[5; 64]).expect("prove");
    let verifier = unshield::Verifier::new();
    let step = proof.len() / 100;
    for at in (0..proof.len()).step_by(step) {
        let mut flipped = proof.clone();
        flipped[at] ^= 0x5a;
        assert!(
            verifier.verify(&statement, &CHAIN, &flipped).is_err(),
            "flipped at {at}"
        );
        assert!(
            verifier.verify(&statement, &CHAIN, &proof[..at]).is_err(),
            "cut at {at}"
        );
    }
}
