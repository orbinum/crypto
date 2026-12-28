//! `nullifier` is the primitives' nullifier of the commitment at its tree and position
//! under the nullifier key, refuses a position outside the tree and a tree index at or
//! above the field's order, and names the digest it refuses.

use orbinum_primitives::merkle::TREE_DEPTH;
use orbinum_primitives::{digest_from_bytes, digest_to_bytes, note, Digest, Hasher, F};
use orbinum_wasm::api::{self, Error};
use p3_field::PrimeField32;

use crate::support::hex48;

fn d(hex: &str) -> Digest {
    digest_from_bytes(&hex::decode(hex).unwrap().try_into().unwrap()).unwrap()
}

#[test]
fn it_is_the_primitives_nullifier() {
    let (cm, nk) = (hex48(4), hex48(5));
    for (tree, position) in [(0, 0), (3, 9), (4095, (1 << TREE_DEPTH) - 1)] {
        assert_eq!(
            api::nullifier(&cm, tree, position, &nk).unwrap(),
            hex::encode(digest_to_bytes(&note::nullifier(
                &Hasher::new(),
                &d(&cm),
                tree,
                position,
                &d(&nk)
            )))
        );
    }
    assert_ne!(
        api::nullifier(&cm, 0, 0, &nk).unwrap(),
        api::nullifier(&cm, 0, 1, &nk).unwrap()
    );
    assert_ne!(
        api::nullifier(&cm, 0, 1, &nk).unwrap(),
        api::nullifier(&cm, 1, 1, &nk).unwrap()
    );
}

#[test]
fn a_position_outside_the_tree_is_refused() {
    assert_eq!(
        api::nullifier(&hex48(4), 0, 1 << TREE_DEPTH, &hex48(5)),
        Err(Error("position: \"OutsideTheTree\"".into()))
    );
}

#[test]
fn a_tree_at_or_above_the_field_order_is_refused() {
    let p = F::ORDER_U32;
    assert!(api::nullifier(&hex48(4), p - 1, 0, &hex48(5)).is_ok());
    for tree in [p, p + 1, u32::MAX] {
        assert_eq!(
            api::nullifier(&hex48(4), tree, 0, &hex48(5)),
            Err(Error("tree: \"TreeOutOfRange\"".into()))
        );
    }
}

#[test]
fn each_digest_is_refused_by_name() {
    let bad = "ff".repeat(48);
    assert_eq!(
        api::nullifier(&bad, 0, 0, &hex48(5)),
        Err(Error("commitment: NonCanonicalElement".into()))
    );
    assert_eq!(
        api::nullifier(&hex48(4), 0, 0, &bad),
        Err(Error("nk: NonCanonicalElement".into()))
    );
}
