//! `TransferWitness`.
//!
//! `witness_errors`: no real input, sums that differ or overflow, a non-canonical
//! asset, inputs and outputs of different counts, and 3 → 3, which is no shape.
//!
//! `the_shape_is_the_number_of_notes`: N inputs and N outputs for N ∈ {2, 4, 8}.
//!
//! `the_signed_carries_make_each_limb_balance`: for realistic and limb-filling
//! values, the carries `raw` computes make `OUT + FEE + c_in = IN + c_out·2^26` hold
//! over the integers, limb by limb, each carry in [−(N + 1), N + 1].
//!
//! `a_short_path_is_refused`: every input's path must have the tree's depth.

use orbinum_air::transfer::*;
use orbinum_primitives::value::{LIMBS, LIMB_BITS};
use orbinum_primitives::F;
use p3_field::PrimeField32;

use crate::support::transfer::{full, witness};
use crate::support::ORB;

#[test]
fn witness_errors() {
    for shape in Shape::ALL {
        assert_eq!(
            witness(shape, &[], &[], 0).statement().err(),
            Some(WitnessError::NoRealInput)
        );
        assert_eq!(
            witness(shape, &[60, 40], &[70, 31], 0).raw().err(),
            Some(WitnessError::ValueNotConserved)
        );
        assert_eq!(
            witness(shape, &[u128::MAX, 1], &[], 0).raw().err(),
            Some(WitnessError::ValueNotConserved)
        );
        let mut w = witness(shape, &[60, 40], &[70, 30], 0);
        w.asset = F::ORDER_U32;
        assert_eq!(w.raw().err(), Some(WitnessError::AssetOutOfRange));
        let mut w = witness(shape, &[60, 40], &[70, 30], 0);
        w.outputs.pop();
        assert_eq!(w.raw().err(), Some(WitnessError::WrongShape));
    }
    let mut w = witness(Shape::N4, &[60, 40], &[70, 30], 0);
    w.inputs.pop();
    w.outputs.pop();
    assert_eq!(
        w.raw().err(),
        Some(WitnessError::WrongShape),
        "3 → 3 is no shape"
    );
}

#[test]
fn the_shape_is_the_number_of_notes() {
    for shape in Shape::ALL {
        assert_eq!(full(shape).shape(), Ok(shape));
    }
}

#[test]
fn the_signed_carries_make_each_limb_balance() {
    let ones: u128 = (0..4)
        .map(|k| ((1u128 << LIMB_BITS) - 1) << (LIMB_BITS * k))
        .sum();
    for (shape, ins, outs, fee) in [
        (
            Shape::N2,
            vec![1000 * ORB, 1000 * ORB],
            vec![1500 * ORB, 499 * ORB],
            ORB,
        ),
        (Shape::N8, vec![ones; 8], vec![8 * ones], 0),
        (Shape::N8, vec![8 * ones], vec![ones; 8], 0),
    ] {
        let raw = witness(shape, &ins, &outs, fee).raw().unwrap();
        let signed = |x: F| {
            let v = x.as_canonical_u32() as i64;
            if v > (F::ORDER_U32 / 2) as i64 {
                v - F::ORDER_U32 as i64
            } else {
                v
            }
        };
        let bound = shape.notes() as i64 + 1;
        let mut carry_in = 0;
        for k in 0..LIMBS {
            let carry = if k < LIMBS - 1 {
                signed(raw.carries[k])
            } else {
                0
            };
            assert!((-bound..=bound).contains(&carry), "{carry}");
            let o: i64 = raw.output.iter().map(|o| signed(o[k])).sum();
            let i: i64 = raw.input.iter().map(|x| signed(x[k])).sum();
            assert_eq!(
                o + signed(raw.fee[k]) + carry_in,
                i + (carry << LIMB_BITS),
                "limb {k}"
            );
            carry_in = carry;
        }
    }
}

#[test]
fn a_short_path_is_refused() {
    let mut w = full(Shape::N2);
    w.inputs[1].path.pop();
    assert_eq!(w.raw().err(), Some(WitnessError::WrongPathLength));
}
