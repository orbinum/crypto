//! `TransferPublic`.
//!
//! `statement_errors`: lists of different lengths, a non-canonical asset, no real
//! input, and a dummy whose root is not the first real input's.
//!
//! `the_shape_is_three_lists_of_one_shape`: N roots, nullifiers and commitments
//! for N ∈ {2, 4, 8}, and nothing else.
//!
//! `public_values_follow_the_layout`: the roots, the nullifiers, the commitments,
//! the asset, the fee's limbs and the memo hash's 16-bit limbs, in that order.

use orbinum_air::common::bytes_to_limbs16;
use orbinum_air::transfer::*;
use orbinum_primitives::value::{limbs, LIMBS};
use orbinum_primitives::{DIGEST_ELEMS as DIGEST, F};
use p3_field::{PrimeCharacteristicRing, PrimeField32};

use crate::support::digest;
use crate::support::transfer::{full, witness};

#[test]
fn statement_errors() {
    for shape in Shape::ALL {
        let s = full(shape).statement().unwrap();
        let mut bad = s.clone();
        bad.commitments.pop();
        assert_eq!(bad.public_values().err(), Some(StatementError::WrongShape));
        let mut bad = s.clone();
        bad.asset = F::ORDER_U32;
        assert_eq!(
            bad.public_values().err(),
            Some(StatementError::AssetOutOfRange)
        );
        let mut bad = s.clone();
        bad.nullifiers
            .iter_mut()
            .for_each(|x| *x = [F::ZERO; DIGEST]);
        assert_eq!(bad.public_values().err(), Some(StatementError::NoRealInput));
        let mut bad = witness(shape, &[100], &[100], 0).statement().unwrap();
        bad.roots[1] = digest(77);
        assert_eq!(bad.public_values().err(), Some(StatementError::DummyRoot));
    }
}

#[test]
fn the_shape_is_three_lists_of_one_shape() {
    for shape in Shape::ALL {
        let s = full(shape).statement().unwrap();
        assert_eq!(s.shape(), Ok(shape));
        let mut bad = s.clone();
        bad.roots.push(digest(1));
        assert_eq!(bad.shape(), Err(StatementError::WrongShape));
        let mut bad = s.clone();
        bad.nullifiers.pop();
        assert_eq!(bad.shape(), Err(StatementError::WrongShape));
    }
    let mut three = full(Shape::N4).statement().unwrap();
    three.roots.pop();
    three.nullifiers.pop();
    three.commitments.pop();
    assert_eq!(three.shape(), Err(StatementError::WrongShape));
}

#[test]
fn public_values_follow_the_layout() {
    let shape = Shape::N2;
    let s = full(shape).statement().unwrap();
    let pv = s.public_values().unwrap();
    assert_eq!(pv.len(), shape.num_pv());
    for i in 0..shape.notes() {
        assert_eq!(pv[shape.pv_root(i)..shape.pv_root(i) + DIGEST], s.roots[i]);
        assert_eq!(pv[shape.pv_nf(i)..shape.pv_nf(i) + DIGEST], s.nullifiers[i]);
        assert_eq!(
            pv[shape.pv_cm(i)..shape.pv_cm(i) + DIGEST],
            s.commitments[i]
        );
    }
    assert_eq!(pv[shape.pv_asset()], F::from_u32(s.asset));
    assert_eq!(pv[shape.pv_fee()..shape.pv_fee() + LIMBS], limbs(s.fee));
    assert_eq!(pv[shape.pv_memo()..], bytes_to_limbs16(&s.memo_hash));
}
