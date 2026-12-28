//! `verify`: before any STARK work it refuses a statement with no public values
//! (`Statement`), more than `MAX_PROOF_BYTES` (`TooLarge`) and bytes that are no
//! proof (`Malformed`).

use orbinum_air::unshield::{verify, StatementError, VerifyError, MAX_PROOF_BYTES};
use orbinum_primitives::{DIGEST_ELEMS as DIGEST, F};
use p3_field::{PrimeCharacteristicRing, PrimeField32};

use crate::support::unshield::witness;
use crate::support::CHAIN;

#[test]
fn it_refuses_before_the_stark_check() {
    let s = witness(100, 50, 1).statement().unwrap();
    let mut zero = s.clone();
    zero.change_commitment = Some([F::ZERO; DIGEST]);
    assert_eq!(
        verify(&zero, &CHAIN, &[]),
        Err(VerifyError::Statement(StatementError::ZeroChangeCommitment))
    );
    let mut asset = s.clone();
    asset.asset = F::ORDER_U32;
    assert_eq!(
        verify(&asset, &CHAIN, &[]),
        Err(VerifyError::Statement(StatementError::AssetOutOfRange))
    );
    assert_eq!(
        verify(&s, &CHAIN, &vec![0; MAX_PROOF_BYTES + 1]),
        Err(VerifyError::TooLarge)
    );
    assert_eq!(verify(&s, &CHAIN, &[]), Err(VerifyError::Malformed));
    assert_eq!(verify(&s, &CHAIN, &[7; 100]), Err(VerifyError::Malformed));
}
