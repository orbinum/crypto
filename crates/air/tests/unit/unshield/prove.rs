//! `prove`: a witness it cannot prove is refused as `ProveError::Witness` before any
//! STARK work: value not conserved, a non-canonical asset, tree or call index, a short
//! path.

use orbinum_air::unshield::{prove, ProveError, WitnessError};
use orbinum_primitives::F;
use p3_field::PrimeField32;

use crate::support::unshield::witness;
use crate::support::CHAIN;

#[test]
fn it_refuses_what_it_cannot_prove() {
    let mut unbalanced = witness(100, 50, 1);
    unbalanced.change_value += 1;
    let mut asset = witness(100, 50, 1);
    asset.asset = F::ORDER_U32;
    let mut index = witness(100, 50, 1);
    index.call_index = Some(F::ORDER_U32);
    let mut tree = witness(100, 50, 1);
    tree.tree = F::ORDER_U32;
    let mut short = witness(100, 50, 1);
    short.path.pop();
    for (w, e) in [
        (unbalanced, WitnessError::ValueNotConserved),
        (asset, WitnessError::AssetOutOfRange),
        (index, WitnessError::CallIndexOutOfRange),
        (tree, WitnessError::TreeOutOfRange),
        (short, WitnessError::WrongPathLength),
    ] {
        assert_eq!(
            prove(&w, &CHAIN, &[0; 64]).err(),
            Some(ProveError::Witness(e))
        );
    }
}
