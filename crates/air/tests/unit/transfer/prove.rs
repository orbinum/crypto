//! `prove`: a witness it cannot prove is refused as `ProveError::Witness` before any
//! STARK work: no shape, value not conserved, no real input, the same note twice, a
//! non-canonical asset.

use orbinum_air::transfer::{prove, ProveError, Shape, WitnessError};
use orbinum_primitives::F;
use p3_field::PrimeField32;

use crate::support::transfer::witness;
use crate::support::CHAIN;

#[test]
fn it_refuses_what_it_cannot_prove() {
    let mut shapeless = witness(Shape::N2, &[60, 40], &[100], 0);
    shapeless.outputs.pop();
    let unbalanced = witness(Shape::N2, &[60, 40], &[101], 0);
    let empty = witness(Shape::N2, &[], &[], 0);
    let mut twice = witness(Shape::N2, &[50, 50], &[100], 0);
    twice.inputs[1] = twice.inputs[0].clone();
    let mut asset = witness(Shape::N2, &[60, 40], &[100], 0);
    asset.asset = F::ORDER_U32;
    for (w, e) in [
        (shapeless, WitnessError::WrongShape),
        (unbalanced, WitnessError::ValueNotConserved),
        (empty, WitnessError::NoRealInput),
        (twice, WitnessError::SameNoteTwice),
        (asset, WitnessError::AssetOutOfRange),
    ] {
        assert_eq!(
            prove(&w, &CHAIN, &[0; 64]).err(),
            Some(ProveError::Witness(e))
        );
    }
}
