//! `self_channel` is the memo crate's own channel of the account, one per account.

use orbinum_keys::derive::WalletRoot;
use orbinum_memo::account;
use orbinum_wasm::api;

use crate::support::ALICE;

#[test]
fn it_is_the_accounts_own_channel() {
    let r = WalletRoot::from_bytes(ALICE);
    assert_eq!(
        api::self_channel(&ALICE, 1).unwrap(),
        hex::encode(account::self_channel(&r, 1).0)
    );
    assert_ne!(
        api::self_channel(&ALICE, 0).unwrap(),
        api::self_channel(&ALICE, 1).unwrap()
    );
}
