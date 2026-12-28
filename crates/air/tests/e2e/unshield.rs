//! The unshield's proofs, end to end.
//!
//! `every_public_value_is_bound_and_proofs_are_randomized`: with cheap parameters
//! (plumbing, not security), two entropies give two proofs that both verify, and
//! each field the pallet supplies, changed alone, breaks verification, including
//! recipient and memo hash, which the AIR never reads: the Fiat–Shamir transcript
//! absorbs every public value.
//!
//! `production_prove_and_verify`: under `PARAMS`, through `verify` and a kept
//! `Verifier`: another chain, another recipient or a missing change commitment is
//! `Invalid`; a chain id of zeros is `Chain`, to `prove` as to both checks; a
//! trailing byte or half a proof `Malformed`; an oversized one `TooLarge`; a
//! flipped byte refused.
//!
//! `rejects_a_proof_of_another_height`: an honest proof of the same statement
//! over another trace height is refused before the STARK check. Plonky3 alone
//! also rejects it (the periodic schedule no longer matches): the height check
//! is defense in depth with a clear error.

use orbinum_air::common::proof::wire::to_bytes;
use orbinum_air::config::{self, rows_for_zk, PARAMS};
use orbinum_air::unshield::*;
use orbinum_primitives::F;
use p3_field::PrimeCharacteristicRing;

use crate::support::unshield::{raw, witness};
use crate::support::CHAIN;
use crate::support::{ORB, TEST_FRI};

#[test]
fn every_public_value_is_bound_and_proofs_are_randomized() {
    let rows = rows_for_zk(TEST_FRI.num_queries).max(MIN_ROWS);
    let air = UnshieldAir::with_rows(rows);
    let w = witness(10 * ORB, 5 * ORB, ORB / 1000);
    let pv = w.statement().unwrap().public_values().unwrap();
    let trace = || raw(&w).trace(rows);
    let prover = |entropy: &[u8; 64]| {
        let seeds = config::prover_seeds(AIR_ID, &CHAIN, &pv, &trace(), entropy).unwrap();
        config::prover_config(&TEST_FRI, AIR_ID, &CHAIN, &seeds)
    };
    let a = p3_uni_stark::prove(&prover(&[1; 64]), &air, trace(), &pv).unwrap();
    let b = p3_uni_stark::prove(&prover(&[2; 64]), &air, trace(), &pv).unwrap();
    let verifier = config::verifier_config(&TEST_FRI, AIR_ID, &CHAIN);
    p3_uni_stark::verify(&verifier, &air, &a, &pv).expect("verify");
    p3_uni_stark::verify(&verifier, &air, &b, &pv).expect("verify");
    assert_ne!(to_bytes(&a).unwrap(), to_bytes(&b).unwrap());

    for (name, index) in [
        ("root", PV_ROOT),
        ("nullifier", PV_NF + 2),
        ("amount", PV_AMOUNT),
        ("fee", PV_FEE + 1),
        ("asset", PV_ASSET),
        ("change commitment", PV_CHANGE_CM + 4),
        ("recipient", PV_RECIPIENT + 9),
        ("memo hash", PV_MEMO + 15),
    ] {
        let mut bad = pv.clone();
        bad[index] += F::ONE;
        assert!(
            p3_uni_stark::verify(&verifier, &air, &a, &bad).is_err(),
            "{name} is not bound"
        );
    }
}

#[test]
fn production_prove_and_verify() {
    let w = witness(10 * ORB, 5 * ORB, ORB / 1000);
    let (statement, proof) = prove(&w, &CHAIN, &[7; 64]).expect("prove");
    assert_eq!(statement, w.statement().unwrap());
    assert!(proof.len() < MAX_PROOF_BYTES, "{} bytes", proof.len());
    verify(&statement, &CHAIN, &proof).expect("verify");
    let verifier = Verifier::new();
    verifier
        .verify(&statement, &CHAIN, &proof)
        .expect("Verifier");
    let mut other_chain = CHAIN;
    other_chain[0] ^= 1;
    assert_eq!(
        verify(&statement, &other_chain, &proof),
        Err(VerifyError::Invalid)
    );
    assert_eq!(
        verifier.verify(&statement, &other_chain, &proof),
        Err(VerifyError::Invalid)
    );
    assert_eq!(
        verify(&statement, &[0; 32], &proof),
        Err(VerifyError::Chain)
    );
    assert_eq!(
        verifier.verify(&statement, &[0; 32], &proof),
        Err(VerifyError::Chain)
    );
    assert_eq!(
        prove(&w, &[0; 32], &[7; 64]).map(|_| ()),
        Err(ProveError::Chain)
    );

    let mut other = statement.clone();
    other.recipient[0] ^= 1;
    assert_eq!(verify(&other, &CHAIN, &proof), Err(VerifyError::Invalid));
    assert_eq!(
        verifier.verify(&other, &CHAIN, &proof),
        Err(VerifyError::Invalid)
    );
    let mut other = statement.clone();
    other.change_commitment = None;
    assert_eq!(verify(&other, &CHAIN, &proof), Err(VerifyError::Invalid));

    let mut trailing = proof.clone();
    trailing.push(0);
    assert_eq!(
        verify(&statement, &CHAIN, &trailing),
        Err(VerifyError::Malformed)
    );
    assert_eq!(
        verify(&statement, &CHAIN, &proof[..proof.len() / 2]),
        Err(VerifyError::Malformed)
    );
    assert_eq!(
        verify(&statement, &CHAIN, &vec![0; MAX_PROOF_BYTES + 1]),
        Err(VerifyError::TooLarge)
    );
    let mut flipped = proof.clone();
    let mid = flipped.len() / 2;
    flipped[mid] ^= 1;
    assert!(verify(&statement, &CHAIN, &flipped).is_err());
}

#[test]
fn rejects_a_proof_of_another_height() {
    let w = witness(100, 50, 1);
    let statement = w.statement().unwrap();
    let pv = statement.public_values().unwrap();
    let rows = 2 * TRACE_ROWS;
    let trace = raw(&w).trace(rows);
    let seeds = config::prover_seeds(AIR_ID, &CHAIN, &pv, &trace, &[3; 64]).unwrap();
    let proof = p3_uni_stark::prove(
        &config::prover_config(&PARAMS, AIR_ID, &CHAIN, &seeds),
        &UnshieldAir::with_rows(rows),
        trace,
        &pv,
    )
    .expect("prove");
    let bytes = to_bytes(&proof).unwrap();
    assert_eq!(
        verify(&statement, &CHAIN, &bytes),
        Err(VerifyError::WrongHeight)
    );
    let alone = p3_uni_stark::verify(
        &config::verifier_config(&PARAMS, AIR_ID, &CHAIN),
        &UnshieldAir::new(),
        &proof,
        &pv,
    );
    assert!(alone.is_err());
}
