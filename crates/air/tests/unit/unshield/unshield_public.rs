//! `UnshieldPublic`.
//!
//! `statement_errors`: an all-zero change commitment and a non-canonical asset are
//! refused.
//!
//! `the_call_digest_picks_the_kind`: `kind` is `Call` exactly with a call digest.
//!
//! `public_values_follow_the_layout`: each field at its `PV_*` offset, the recipient
//! and memo hash as 16-bit limbs, a missing change commitment as zeros.

use orbinum_air::unshield::*;
use orbinum_primitives::value::{limbs, LIMBS};
use orbinum_primitives::{DIGEST_ELEMS as DIGEST, F};
use p3_field::{PrimeCharacteristicRing, PrimeField32};

use crate::support::digest;
use crate::support::unshield::witness;

#[test]
fn statement_errors() {
    let mut s = witness(100, 50, 1).statement().unwrap();
    s.change_commitment = Some([F::ZERO; DIGEST]);
    assert_eq!(
        s.public_values().err(),
        Some(StatementError::ZeroChangeCommitment)
    );
    s.change_commitment = None;
    s.asset = F::ORDER_U32;
    assert_eq!(
        s.public_values().err(),
        Some(StatementError::AssetOutOfRange)
    );
}

#[test]
fn the_call_digest_picks_the_kind() {
    let mut s = witness(100, 50, 1).statement().unwrap();
    assert_eq!(s.kind(), Kind::Plain);
    s.call = Some(digest(8));
    assert_eq!(s.kind(), Kind::Call);
    let pv = s.public_values().unwrap();
    assert_eq!(pv.len(), NUM_PV + DIGEST);
    assert_eq!(pv[PV_CALL..], digest(8));
}

#[test]
fn public_values_follow_the_layout() {
    let mut s = witness(100, 50, 1).statement().unwrap();
    let pv = s.public_values().unwrap();
    assert_eq!(pv.len(), NUM_PV);
    assert_eq!(pv[PV_ROOT..PV_ROOT + DIGEST], s.root);
    assert_eq!(pv[PV_NF..PV_NF + DIGEST], s.nullifier);
    assert_eq!(pv[PV_AMOUNT..PV_AMOUNT + LIMBS], limbs(50));
    assert_eq!(pv[PV_FEE..PV_FEE + LIMBS], limbs(1));
    assert_eq!(pv[PV_ASSET], F::from_u32(1));
    assert_eq!(
        pv[PV_CHANGE_CM..PV_CHANGE_CM + DIGEST],
        s.change_commitment.unwrap()
    );
    assert_eq!(pv[PV_RECIPIENT..PV_MEMO], bytes_to_limbs16(&[0xab; 32]));
    assert_eq!(pv[PV_MEMO..PV_TREE], bytes_to_limbs16(&[0xcd; 32]));
    assert_eq!(pv[PV_TREE], F::from_u32(s.tree));
    s.change_commitment = None;
    let pv = s.public_values().unwrap();
    assert_eq!(pv[PV_CHANGE_CM..PV_CHANGE_CM + DIGEST], [F::ZERO; DIGEST]);
}
