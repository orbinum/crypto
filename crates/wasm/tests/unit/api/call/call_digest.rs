//! `call_digest` is the primitives' digest of the view key and the index, one per
//! index, and refuses a view that is not a digest and an index at or above p.

use orbinum_primitives::{call, digest_from_bytes, digest_to_bytes, Hasher};
use orbinum_wasm::api::{self, Error};

use crate::support::ALICE;

#[test]
fn it_is_the_primitives_call_digest() {
    let view = api::view_key(&ALICE, 0).unwrap();
    let v = digest_from_bytes(&hex::decode(&view).unwrap().try_into().unwrap()).unwrap();
    let d = call::call_digest(&Hasher::new(), &v, 3).unwrap();
    assert_eq!(
        api::call_digest(&view, 3).unwrap(),
        hex::encode(digest_to_bytes(&d))
    );
    assert_ne!(
        api::call_digest(&view, 3).unwrap(),
        api::call_digest(&view, 4).unwrap()
    );
}

#[test]
fn a_bad_view_or_index_is_refused() {
    assert_eq!(
        api::call_digest(&"ff".repeat(48), 0),
        Err(Error("view: NonCanonicalElement".into()))
    );
    let view = api::view_key(&ALICE, 0).unwrap();
    assert_eq!(
        api::call_digest(&view, u32::MAX),
        Err(Error("call index: CallIndexOutOfRange".into()))
    );
}
