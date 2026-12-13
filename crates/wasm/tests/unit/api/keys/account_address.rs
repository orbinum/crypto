//! `account_address` returns `{ owner, address, bundle }`: the owner of the account's
//! spending key, the `orbpq1` address of its bundle, and the bundle's 1265 bytes.

use orbinum_keys::address::Bundle;
use orbinum_keys::derive::WalletRoot;
use orbinum_primitives::{digest_to_bytes, note, Hasher};
use orbinum_wasm::api;
use serde_json::json;

#[test]
fn account_address_is_an_orbpq_address() {
    let a: serde_json::Value =
        serde_json::from_str(&api::account_address(&[5u8; 32], 0).unwrap()).unwrap();
    assert!(a["address"].as_str().unwrap().starts_with("orbpq1"));
    assert_eq!(a["bundle"].as_str().unwrap().len(), 2 * 1265);
    let sk = api::spending_key(&[5u8; 32], 0).unwrap();
    assert_eq!(a["owner"], json!(api::owner(&sk).unwrap()));
}

#[test]
fn it_is_the_bundle_of_the_accounts_owner_and_kem_key() {
    let r = WalletRoot::from_bytes([5u8; 32]);
    let owner = note::owner(&Hasher::new(), &r.spending_key(2));
    let bundle = Bundle {
        owner,
        kem: r.kem_key(2).public_key(),
    };
    let a: serde_json::Value =
        serde_json::from_str(&api::account_address(&[5u8; 32], 2).unwrap()).unwrap();
    assert_eq!(
        a,
        json!({
            "owner": hex::encode(digest_to_bytes(&owner)),
            "address": bundle.address().encode(),
            "bundle": hex::encode(bundle.to_bytes()),
        })
    );
}
