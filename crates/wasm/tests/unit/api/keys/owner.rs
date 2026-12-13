//! `owner` is the primitives' owner of the spending key, and refuses a key that is not
//! a digest under `sk`.

use orbinum_primitives::{digest_from_bytes, digest_to_bytes, note, Hasher};
use orbinum_wasm::api::{self, Error};

use crate::support::hex48;

#[test]
fn it_is_the_owner_of_the_key() {
    let sk = hex48(3);
    let d = digest_from_bytes(&hex::decode(&sk).unwrap().try_into().unwrap()).unwrap();
    assert_eq!(
        api::owner(&sk).unwrap(),
        hex::encode(digest_to_bytes(&note::owner(&Hasher::new(), &d)))
    );
}

#[test]
fn a_key_that_is_not_a_digest_is_refused() {
    assert_eq!(
        api::owner(&"ff".repeat(48)),
        Err(Error("sk: NonCanonicalElement".into()))
    );
}
