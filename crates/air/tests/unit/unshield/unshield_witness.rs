//! `UnshieldWitness`.
//!
//! `witness_errors`: value not conserved, a non-canonical asset and a short path are
//! refused by `raw`.
//!
//! `a_call_index_must_be_canonical`: `raw` and `statement` refuse an index of p or
//! more.
//!
//! `the_carries_make_each_limb_balance`: for realistic amounts the carries `raw`
//! computes make `AMOUNT + FEE + CHANGE + carry_in = NOTE + carry·2^26` hold over the
//! integers, limb by limb, with every carry at most 2.
//!
//! `the_statement_has_change_only_with_change`: no change commitment when the whole
//! note leaves, and the change note's commitment otherwise.

use orbinum_air::unshield::*;
use orbinum_primitives::value::{LIMBS, LIMB_BITS};
use orbinum_primitives::{note, Hasher, F};
use p3_field::PrimeField32;

use crate::support::unshield::witness;
use crate::support::ORB;

#[test]
fn witness_errors() {
    let mut w = witness(100, 50, 1);
    w.change_value += 1;
    assert_eq!(w.raw().err(), Some(WitnessError::ValueNotConserved));
    let mut w = witness(100, 50, 1);
    w.asset = F::ORDER_U32;
    assert_eq!(w.raw().err(), Some(WitnessError::AssetOutOfRange));
    let mut w = witness(100, 50, 1);
    w.path.pop();
    assert_eq!(w.raw().err(), Some(WitnessError::WrongPathLength));
}

#[test]
fn a_call_index_must_be_canonical() {
    let mut w = witness(100, 50, 1);
    w.call_index = Some(F::ORDER_U32);
    assert_eq!(w.raw().err(), Some(WitnessError::CallIndexOutOfRange));
    assert_eq!(w.statement().err(), Some(WitnessError::CallIndexOutOfRange));
    w.call_index = Some(F::ORDER_U32 - 1);
    assert!(w.raw().is_ok() && w.statement().is_ok());
}

#[test]
fn the_carries_make_each_limb_balance() {
    let ones: u128 = (0..4)
        .map(|k| ((1u128 << LIMB_BITS) - 1) << (LIMB_BITS * k))
        .sum();
    for (n, a, f) in [(10 * ORB, 5 * ORB, ORB / 1000), (2 * ones + 3, ones, ones)] {
        let raw = witness(n, a, f).raw().unwrap();
        let v = |x: F| x.as_canonical_u32() as u64;
        let mut carry_in = 0;
        for k in 0..LIMBS {
            let carry = if k < LIMBS - 1 { v(raw.carries[k]) } else { 0 };
            assert!(carry <= 2);
            assert_eq!(
                v(raw.amount[k]) + v(raw.fee[k]) + v(raw.change[k]) + carry_in,
                v(raw.note[k]) + (carry << LIMB_BITS),
                "limb {k}"
            );
            carry_in = carry;
        }
    }
}

#[test]
fn the_statement_has_change_only_with_change() {
    let h = Hasher::new();
    assert_eq!(
        witness(100, 99, 1).statement().unwrap().change_commitment,
        None
    );
    let w = witness(100, 50, 1);
    assert_eq!(
        w.statement().unwrap().change_commitment,
        Some(note::commitment(&h, 49, w.asset, &w.change_owner, &w.change_blinding).unwrap())
    );
}
