//! `Verifier`: built by `new` or `default`, it keeps the three AIRs and refuses
//! what `verify` refuses for every shape.

use orbinum_air::transfer::{Shape, StatementError, Verifier, VerifyError, MAX_PROOF_BYTES};
use orbinum_primitives::F;
use p3_field::PrimeField32;

use crate::support::transfer::full;
use crate::support::CHAIN;

#[test]
fn it_refuses_before_the_stark_check() {
    for verifier in [Verifier::new(), Verifier::default()] {
        for shape in Shape::ALL {
            let s = full(shape).statement().unwrap();
            let mut asset = s.clone();
            asset.asset = F::ORDER_U32;
            assert_eq!(
                verifier.verify(&asset, &CHAIN, &[]),
                Err(VerifyError::Statement(StatementError::AssetOutOfRange))
            );
            assert_eq!(
                verifier.verify(&s, &CHAIN, &vec![0; MAX_PROOF_BYTES + 1]),
                Err(VerifyError::TooLarge)
            );
            assert_eq!(
                verifier.verify(&s, &CHAIN, &[0; 8]),
                Err(VerifyError::Malformed)
            );
        }
    }
}
