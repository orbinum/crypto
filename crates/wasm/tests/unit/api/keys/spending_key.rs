//! `spending_key` is the wallet root's, one per account.

use orbinum_keys::derive::WalletRoot;
use orbinum_primitives::digest_to_bytes;
use orbinum_wasm::api;

use crate::support::ALICE;

#[test]
fn it_is_the_wallet_roots() {
    let r = WalletRoot::from_bytes(ALICE);
    for account in [0, 1, 7] {
        assert_eq!(
            api::spending_key(&ALICE, account).unwrap(),
            hex::encode(digest_to_bytes(&r.spending_key(account)))
        );
    }
    assert_ne!(
        api::spending_key(&ALICE, 0).unwrap(),
        api::spending_key(&ALICE, 1).unwrap()
    );
}
