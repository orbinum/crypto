//! `vectors/address.json`: the `orbpq1` address, bundle and owner of known roots, and
//! the inputs a TypeScript verifier must refuse, so every implementation decodes and
//! checks addresses alike (`UPDATE_VECTORS=1` regenerates it).

use orbinum_keys::address::Bundle;
use orbinum_keys::derive::WalletRoot;
use orbinum_primitives::{digest_to_bytes, note, Hasher};
use serde_json::{json, Value};

const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../vectors/address.json");

#[test]
fn vectors() {
    let cases: Vec<Value> = [(1u8, 0u32), (2, 0), (2, 1)]
        .iter()
        .map(|&(seed, account)| {
            let root = WalletRoot::from_bytes([seed; 32]);
            let owner = note::owner(&Hasher::new(), &root.spending_key(account));
            let bundle = Bundle {
                owner,
                kem: root.kem_key(account).public_key(),
            };
            json!({
                "root": hex::encode([seed; 32]),
                "account": account,
                "owner": hex::encode(digest_to_bytes(&owner)),
                "bundle": hex::encode(bundle.to_bytes()),
                "address": bundle.address().encode(),
                "address_hash": hex::encode(bundle.address().0),
            })
        })
        .collect();
    let built = json!({
        "label": "orbinum/v1/address",
        "hrp": "orbpq",
        "version": 1,
        "cases": cases,
    });
    if std::env::var("UPDATE_VECTORS").is_ok() {
        std::fs::write(FILE, serde_json::to_string_pretty(&built).unwrap() + "\n").unwrap();
        return;
    }
    let pinned: Value =
        serde_json::from_str(&std::fs::read_to_string(FILE).expect("run with UPDATE_VECTORS=1"))
            .unwrap();
    assert_eq!(
        built, pinned,
        "addresses changed: every payment request and contact breaks"
    );
}
