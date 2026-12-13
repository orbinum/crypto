//! `account_signer` returns `{ publicKey, address, accountId }`: the account's
//! ML-DSA-44 key from the root, its EVM address and its account.

use orbinum_keys::derive::WalletRoot;
use orbinum_wasm::api;
use serde_json::json;

#[test]
fn it_is_the_roots_signing_key_and_its_account() {
    let pk = WalletRoot::from_bytes([5u8; 32])
        .signing_key(1)
        .public_key();
    let a: serde_json::Value =
        serde_json::from_str(&api::account_signer(&[5u8; 32], 1).unwrap()).unwrap();
    assert_eq!(
        a,
        json!({
            "publicKey": hex::encode(pk.as_bytes()),
            "address": hex::encode(pk.address()),
            "accountId": hex::encode(pk.account_id()),
        })
    );
}
