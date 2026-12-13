//! `nullifier` is the primitives' nullifier of the commitment under the key, and names
//! the digest it refuses.

use orbinum_primitives::{digest_from_bytes, digest_to_bytes, note, Digest, Hasher};
use orbinum_wasm::api::{self, Error};

use crate::support::hex48;

fn d(hex: &str) -> Digest {
    digest_from_bytes(&hex::decode(hex).unwrap().try_into().unwrap()).unwrap()
}

#[test]
fn it_is_the_primitives_nullifier() {
    let (cm, sk) = (hex48(4), hex48(5));
    assert_eq!(
        api::nullifier(&cm, &sk).unwrap(),
        hex::encode(digest_to_bytes(&note::nullifier(
            &Hasher::new(),
            &d(&cm),
            &d(&sk)
        )))
    );
}

#[test]
fn each_digest_is_refused_by_name() {
    let bad = "ff".repeat(48);
    assert_eq!(
        api::nullifier(&bad, &hex48(5)),
        Err(Error("commitment: NonCanonicalElement".into()))
    );
    assert_eq!(
        api::nullifier(&hex48(4), &bad),
        Err(Error("sk: NonCanonicalElement".into()))
    );
}
