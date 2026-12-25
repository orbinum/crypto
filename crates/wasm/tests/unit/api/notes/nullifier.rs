//! `nullifier` is the primitives' nullifier of the commitment at its position under the
//! nullifier key, refuses a position outside the tree, and names the digest it refuses.

use orbinum_primitives::merkle::TREE_DEPTH;
use orbinum_primitives::{digest_from_bytes, digest_to_bytes, note, Digest, Hasher};
use orbinum_wasm::api::{self, Error};

use crate::support::hex48;

fn d(hex: &str) -> Digest {
    digest_from_bytes(&hex::decode(hex).unwrap().try_into().unwrap()).unwrap()
}

#[test]
fn it_is_the_primitives_nullifier() {
    let (cm, nk) = (hex48(4), hex48(5));
    for position in [0, 9, (1 << TREE_DEPTH) - 1] {
        assert_eq!(
            api::nullifier(&cm, position, &nk).unwrap(),
            hex::encode(digest_to_bytes(&note::nullifier(
                &Hasher::new(),
                &d(&cm),
                position,
                &d(&nk)
            )))
        );
    }
    assert_ne!(
        api::nullifier(&cm, 0, &nk).unwrap(),
        api::nullifier(&cm, 1, &nk).unwrap()
    );
}

#[test]
fn a_position_outside_the_tree_is_refused() {
    assert_eq!(
        api::nullifier(&hex48(4), 1 << TREE_DEPTH, &hex48(5)),
        Err(Error("position: \"OutsideTheTree\"".into()))
    );
}

#[test]
fn each_digest_is_refused_by_name() {
    let bad = "ff".repeat(48);
    assert_eq!(
        api::nullifier(&bad, 0, &hex48(5)),
        Err(Error("commitment: NonCanonicalElement".into()))
    );
    assert_eq!(
        api::nullifier(&hex48(4), 0, &bad),
        Err(Error("nk: NonCanonicalElement".into()))
    );
}
