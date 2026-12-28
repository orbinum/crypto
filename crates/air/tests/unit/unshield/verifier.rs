//! `Verifier`: a kept verifier, built by `new` or `default`, refuses what `verify`
//! refuses, in the same order: the statement first, then the size, then the
//! encoding.

use orbinum_air::unshield::{StatementError, Verifier, VerifyError, MAX_PROOF_BYTES};
use orbinum_primitives::F;
use p3_field::PrimeField32;

use crate::support::digest;
use crate::support::unshield::witness;
use crate::support::CHAIN;

#[test]
fn it_refuses_before_the_stark_check() {
    let s = witness(100, 50, 1).statement().unwrap();
    let mut call = s.clone();
    call.call = Some(digest(3));
    for verifier in [Verifier::new(), Verifier::default()] {
        let mut asset = s.clone();
        asset.asset = F::ORDER_U32;
        assert_eq!(
            verifier.verify(&asset, &CHAIN, &vec![0; MAX_PROOF_BYTES + 1]),
            Err(VerifyError::Statement(StatementError::AssetOutOfRange))
        );
        for statement in [&s, &call] {
            assert_eq!(
                verifier.verify(statement, &CHAIN, &vec![0; MAX_PROOF_BYTES + 1]),
                Err(VerifyError::TooLarge)
            );
            assert_eq!(
                verifier.verify(statement, &CHAIN, &[1, 2, 3]),
                Err(VerifyError::Malformed)
            );
        }
    }
}
