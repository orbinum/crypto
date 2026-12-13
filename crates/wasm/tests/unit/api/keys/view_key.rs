//! `view_key` is the wallet root's, which is the primitives' view key of the account's
//! spending key.

use orbinum_keys::derive::WalletRoot;
use orbinum_primitives::{call, digest_to_bytes, Hasher};
use orbinum_wasm::api;

use crate::support::ALICE;

#[test]
fn it_is_the_view_key_of_the_spending_key() {
    let r = WalletRoot::from_bytes(ALICE);
    let view = api::view_key(&ALICE, 2).unwrap();
    assert_eq!(view, hex::encode(digest_to_bytes(&r.view_key(2))));
    assert_eq!(
        view,
        hex::encode(digest_to_bytes(&call::view_key(
            &Hasher::new(),
            &r.spending_key(2)
        )))
    );
}
