//! `vectors/subaddress.json`: the owner, bundle and `orbpq1` address of an account's
//! addresses 0 to 2 from known roots (`WalletRoot::spending_key_at`, `kem_key_at`), so
//! every implementation derives them alike once wallets use more than the main one
//! (`UPDATE_VECTORS=1` regenerates it). Address 0 is the account's main address, the
//! one `vectors/address.json` pins.

use orbinum_keys::address::Bundle;
use orbinum_keys::derive::WalletRoot;
use orbinum_primitives::{digest_to_bytes, note, Hasher};
use serde_json::{json, Value};

const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../vectors/subaddress.json");

fn built() -> Value {
    let cases: Vec<Value> = [(1u8, 0u32), (2, 1)]
        .iter()
        .flat_map(|&(seed, account)| {
            (0u32..3).map(move |address| {
                let root = WalletRoot::from_bytes([seed; 32]);
                let owner = note::owner(&Hasher::new(), &root.spending_key_at(account, address));
                let bundle = Bundle {
                    owner,
                    kem: root.kem_key_at(account, address).public_key(),
                };
                json!({
                    "root": hex::encode([seed; 32]),
                    "account": account,
                    "address_index": address,
                    "owner": hex::encode(digest_to_bytes(&owner)),
                    "bundle": hex::encode(bundle.to_bytes()),
                    "address": bundle.address().encode(),
                })
            })
        })
        .collect();
    json!({ "cases": cases })
}

#[test]
fn vectors() {
    let built = built();
    if std::env::var("UPDATE_VECTORS").is_ok() {
        std::fs::write(FILE, serde_json::to_string_pretty(&built).unwrap() + "\n").unwrap();
        return;
    }
    let pinned: Value =
        serde_json::from_str(&std::fs::read_to_string(FILE).expect("run with UPDATE_VECTORS=1"))
            .unwrap();
    assert_eq!(
        built, pinned,
        "subaddresses changed: shared addresses break"
    );
}

#[test]
fn address_zero_is_the_main_address_of_vectors_address_json() {
    let main: Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../vectors/address.json"
        ))
        .unwrap(),
    )
    .unwrap();
    for case in built()["cases"].as_array().unwrap() {
        if case["address_index"] != 0 {
            continue;
        }
        let pinned = main["cases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["root"] == case["root"] && c["account"] == case["account"])
            .expect("the main address of this root and account is pinned");
        assert_eq!(pinned["address"], case["address"]);
        assert_eq!(pinned["bundle"], case["bundle"]);
    }
}
