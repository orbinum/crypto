//! The flows refuse what the protocol refuses: a commitment to an asset id that is
//! not a canonical field element, and a root from a path shorter than the tree.

use orbinum_primitives::merkle::{self, PathStep, TREE_DEPTH};
use orbinum_primitives::{note, Error, Hasher, DIGEST_ELEMS, F};
use p3_field::{PrimeCharacteristicRing, PrimeField32};

#[test]
fn rejects_non_canonical_assets_and_short_paths() {
    let h = Hasher::new();
    let d = [F::ZERO; DIGEST_ELEMS];
    assert_eq!(
        note::commitment(&h, 1, F::ORDER_U32, &d, &d),
        Err(Error::AssetOutOfRange)
    );
    let path = vec![
        PathStep {
            sibling: d,
            right: false
        };
        TREE_DEPTH - 1
    ];
    assert_eq!(merkle::root(&h, &d, &path), Err(Error::WrongPathLength));
}
