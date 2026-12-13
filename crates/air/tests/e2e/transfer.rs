//! The transfer's production entry points, every shape: `prove` then `verify` and a
//! kept `Verifier`, under `PARAMS`.
//!
//! `production_prove_and_verify`: each proof verifies both ways and stays under
//! `MAX_PROOF_BYTES`; another memo hash or fee, a trailing byte or a flipped one is
//! refused.
//!
//! `a_proof_does_not_verify_as_another_shape`: the N4 statement with N2's values
//! in its first slots and dummies after.

use orbinum_air::transfer::*;
use orbinum_primitives::{DIGEST_ELEMS as DIGEST, F};
use p3_field::PrimeCharacteristicRing;

use crate::support::transfer::{full, witness};
use crate::support::ORB;

#[test]
fn production_prove_and_verify() {
    let verifier = Verifier::new();
    for shape in Shape::ALL {
        let w = witness(shape, &[1000 * ORB], &[400 * ORB, 599 * ORB], ORB);
        let (statement, proof) = prove(&w, &[9; 64]).expect("prove");
        assert!(
            proof.len() < MAX_PROOF_BYTES,
            "{shape:?}: {} bytes",
            proof.len()
        );
        verify(&statement, &proof).expect("verify");
        verifier.verify(&statement, &proof).expect("Verifier");
        let mut other = statement.clone();
        other.memo_hash[31] ^= 1;
        assert_eq!(
            verify(&other, &proof),
            Err(VerifyError::Invalid),
            "memo hash is bound"
        );
        let mut other = statement.clone();
        other.fee += 1;
        assert_eq!(verifier.verify(&other, &proof), Err(VerifyError::Invalid));
        let mut trailing = proof.clone();
        trailing.push(0);
        assert_eq!(verify(&statement, &trailing), Err(VerifyError::Malformed));
        let mut flipped = proof.clone();
        let mid = flipped.len() / 2;
        flipped[mid] ^= 1;
        assert!(verifier.verify(&statement, &flipped).is_err());
    }
}

#[test]
fn a_proof_does_not_verify_as_another_shape() {
    let (s2, p2) = prove(&full(Shape::N2), &[1; 64]).unwrap();
    let s4 = TransferPublic {
        roots: vec![s2.roots[0]; 4],
        nullifiers: [s2.nullifiers.clone(), vec![[F::ZERO; DIGEST]; 2]].concat(),
        commitments: [s2.commitments.clone(), s2.commitments.clone()].concat(),
        ..s2.clone()
    };
    assert!(verify(&s4, &p2).is_err());
    assert!(Verifier::new().verify(&s4, &p2).is_err());
}
