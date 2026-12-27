//! `merkle_root` is the primitives' root of the leaf through the path, and refuses a
//! path without 20 levels, a leaf that is not a digest, and a path that is not JSON.

use orbinum_primitives::merkle::{self, PathStep};
use orbinum_primitives::{digest_from_bytes, digest_to_bytes, Digest, Hasher};
use orbinum_wasm::api::{self, Error};

use crate::support::{hex48, path};

fn d(hex: &str) -> Digest {
    digest_from_bytes(&hex::decode(hex).unwrap().try_into().unwrap()).unwrap()
}

#[test]
fn it_is_the_primitives_root() {
    let steps: Vec<PathStep> = path()
        .as_array()
        .unwrap()
        .iter()
        .map(|s| PathStep {
            sibling: d(s["sibling"].as_str().unwrap()),
            right: s["right"].as_bool().unwrap(),
        })
        .collect();
    let root = merkle::root(&Hasher::new(), &d(&hex48(1)), &steps).unwrap();
    assert_eq!(
        api::merkle_root(&hex48(1), &path().to_string()).unwrap(),
        hex::encode(digest_to_bytes(&root))
    );
}

#[test]
fn a_short_path_a_bad_leaf_or_not_json_is_refused() {
    let mut short = path();
    short.as_array_mut().unwrap().pop();
    assert_eq!(
        api::merkle_root(&hex48(1), &short.to_string()),
        Err(Error("path: WrongPathLength".into()))
    );
    assert_eq!(
        api::merkle_root(&"ff".repeat(48), &path().to_string()),
        Err(Error("leaf: NonCanonicalElement".into()))
    );
    assert!(api::merkle_root(&hex48(1), "{}")
        .unwrap_err()
        .0
        .starts_with("path: malformed JSON ("));
}
