//! The call spend's proofs, end to end.
//!
//! `kinds_do_not_mix`: a plain proof does not verify as a call statement, nor a
//! call proof as a plain one, nor a call proof under another call digest (cheap
//! parameters, plumbing). Both kinds share one transcript here, so the AIRs alone
//! tell them apart; in production each kind's name also seeds its own.
//!
//! `production_call_prove_and_verify`: the production configuration, with every
//! public value bound: another chain or call digest is `Invalid`, and neither kind's proof
//! verifies as the other's statement.

use orbinum_air::config::{self, rows_for_zk};
use orbinum_air::unshield::*;
use orbinum_primitives::{DIGEST_ELEMS as DIGEST, F};
use p3_field::PrimeCharacteristicRing;

use crate::e2e_support::call::{called, plain};
use crate::support::CHAIN;
use crate::support::{digest, TEST_FRI};

#[test]
fn kinds_do_not_mix() {
    let rows = rows_for_zk(TEST_FRI.num_queries).max(MIN_ROWS);
    let prover = |pv: &[F], trace: &p3_matrix::dense::RowMajorMatrix<F>| {
        let seeds = config::prover_seeds(AIR_ID, &CHAIN, pv, trace, &[1; 64]).unwrap();
        config::prover_config(&TEST_FRI, AIR_ID, &CHAIN, &seeds)
    };
    let verifier = config::verifier_config(&TEST_FRI, AIR_ID, &CHAIN);
    let plain_w = plain(600, 1);
    let called_w = called(600, 1, 3);
    let plain_pv = plain_w.statement().unwrap().public_values().unwrap();
    let call_pv = called_w.statement().unwrap().public_values().unwrap();
    let plain_air = UnshieldAir::of(Kind::Plain, rows);
    let call_air = UnshieldAir::of(Kind::Call, rows);

    let plain_trace = plain_w.raw().unwrap().trace(rows);
    let call_trace = called_w.raw().unwrap().trace(rows);
    let a = p3_uni_stark::prove(
        &prover(&plain_pv, &plain_trace),
        &plain_air,
        plain_trace,
        &plain_pv,
    )
    .unwrap();
    let b = p3_uni_stark::prove(
        &prover(&call_pv, &call_trace),
        &call_air,
        call_trace,
        &call_pv,
    )
    .unwrap();
    p3_uni_stark::verify(&verifier, &plain_air, &a, &plain_pv).expect("plain");
    p3_uni_stark::verify(&verifier, &call_air, &b, &call_pv).expect("call");
    assert!(p3_uni_stark::verify(&verifier, &call_air, &a, &call_pv).is_err());
    assert!(p3_uni_stark::verify(&verifier, &plain_air, &b, &plain_pv).is_err());
    for k in [0, 5, DIGEST - 1] {
        let mut bad = call_pv.clone();
        bad[PV_CALL + k] += F::ONE;
        assert!(
            p3_uni_stark::verify(&verifier, &call_air, &b, &bad).is_err(),
            "call {k}"
        );
    }
}

#[test]
fn production_call_prove_and_verify() {
    let w = called(600, 1, 3);
    let (statement, proof) = prove(&w, &CHAIN, &[5; 64]).expect("prove");
    assert_eq!(statement.kind(), Kind::Call);
    assert!(proof.len() < MAX_PROOF_BYTES, "{} bytes", proof.len());
    let verifier = Verifier::new();
    verifier.verify(&statement, &CHAIN, &proof).expect("verify");
    let mut other_chain = CHAIN;
    other_chain[31] ^= 1;
    assert_eq!(
        verifier.verify(&statement, &other_chain, &proof),
        Err(VerifyError::Invalid)
    );

    let mut other = statement.clone();
    other.call = Some(digest(5));
    assert_eq!(
        verifier.verify(&other, &CHAIN, &proof),
        Err(VerifyError::Invalid)
    );
    let mut as_plain = statement.clone();
    as_plain.call = None;
    assert!(verifier.verify(&as_plain, &CHAIN, &proof).is_err());

    let plain_w = plain(600, 1);
    let (plain_statement, plain_proof) = prove(&plain_w, &CHAIN, &[6; 64]).expect("prove plain");
    let mut as_call = plain_statement.clone();
    as_call.call = statement.call;
    assert!(verifier.verify(&as_call, &CHAIN, &plain_proof).is_err());
}
