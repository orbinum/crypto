//! `call_account` is the primitives' 20-byte account of the call digest, in hex, and
//! refuses a call that is not a digest.

use orbinum_primitives::{call, digest_from_bytes};
use orbinum_wasm::api::{self, Error};

use crate::support::ALICE;

#[test]
fn it_is_the_primitives_call_account() {
    let digest = api::call_digest(&api::view_key(&ALICE, 0).unwrap(), 1).unwrap();
    let d = digest_from_bytes(&hex::decode(&digest).unwrap().try_into().unwrap()).unwrap();
    let account = api::call_account(&digest).unwrap();
    assert_eq!(account, hex::encode(call::call_account(&d)));
    assert_eq!(account.len(), 40);
}

#[test]
fn a_call_that_is_not_a_digest_is_refused() {
    assert_eq!(
        api::call_account("00"),
        Err(Error("call: expected 48 bytes, got 1".into()))
    );
}
