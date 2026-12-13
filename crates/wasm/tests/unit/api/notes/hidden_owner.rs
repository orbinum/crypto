//! `hidden_owner` is the primitives' hidden owner, and names the digest it refuses.

use orbinum_primitives::{digest_from_bytes, digest_to_bytes, note, Digest, Hasher};
use orbinum_wasm::api::{self, Error};

use crate::support::hex48;

fn d(hex: &str) -> Digest {
    digest_from_bytes(&hex::decode(hex).unwrap().try_into().unwrap()).unwrap()
}

#[test]
fn it_is_the_primitives_hidden_owner() {
    let (owner, blinding) = (hex48(1), hex48(2));
    assert_eq!(
        api::hidden_owner(&owner, &blinding).unwrap(),
        hex::encode(digest_to_bytes(&note::hidden_owner(
            &Hasher::new(),
            &d(&owner),
            &d(&blinding)
        )))
    );
}

#[test]
fn each_digest_is_refused_by_name() {
    let bad = "ff".repeat(48);
    assert_eq!(
        api::hidden_owner(&bad, &hex48(2)),
        Err(Error("owner: NonCanonicalElement".into()))
    );
    assert_eq!(
        api::hidden_owner(&hex48(1), &bad),
        Err(Error("blinding: NonCanonicalElement".into()))
    );
}
