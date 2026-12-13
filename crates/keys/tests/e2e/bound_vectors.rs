//! `vectors/bound.json`: the view key of known roots' accounts, and the blinding,
//! hidden owner, commitment, call digest and call account of their first bound
//! outputs, so a wallet in any language recognises the notes the chain mints for its
//! actions, and the call accounts its private calls ran from, after a restore
//! (`UPDATE_VECTORS=1` regenerates it). Then what must hold: indexes and accounts
//! never share a blinding, and call accounts are distinct per index and account.

use orbinum_keys::derive::WalletRoot;
use orbinum_primitives::{call, digest_to_bytes, note, Hasher};
use serde_json::{json, Value};

const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../vectors/bound.json");
const VALUE: u128 = 1_000_000_000_000_000_000;

#[test]
fn vectors() {
    let h = Hasher::new();
    let cases: Vec<Value> = [(1u8, 0u32), (2, 0), (2, 1)]
        .iter()
        .map(|&(seed, account)| {
            let root = WalletRoot::from_bytes([seed; 32]);
            let owner = note::owner(&h, &root.spending_key(account));
            let view = root.view_key(account);
            let outputs: Vec<Value> = (0u64..3)
                .map(|index| {
                    let blinding = root.bound_blinding(account, index);
                    let hidden = note::hidden_owner(&h, &owner, &blinding);
                    let cm = note::commitment_from_hidden(&h, VALUE, 0, &hidden).unwrap();
                    let call = call::call_digest(&h, &view, index as u32).unwrap();
                    json!({
                        "index": index,
                        "blinding": hex::encode(digest_to_bytes(&blinding)),
                        "hidden": hex::encode(digest_to_bytes(&hidden)),
                        "commitment": hex::encode(digest_to_bytes(&cm)),
                        "call": hex::encode(digest_to_bytes(&call)),
                        "call_account": hex::encode(call::call_account(&call)),
                    })
                })
                .collect();
            json!({
                "root": hex::encode([seed; 32]),
                "account": account,
                "owner": hex::encode(digest_to_bytes(&owner)),
                "view": hex::encode(digest_to_bytes(&view)),
                "outputs": outputs,
            })
        })
        .collect();
    let built = json!({ "label": "orbinum/v1/bound-output", "value": VALUE.to_string(), "asset": 0, "cases": cases });
    if std::env::var("UPDATE_VECTORS").is_ok() {
        std::fs::write(FILE, serde_json::to_string_pretty(&built).unwrap() + "\n").unwrap();
        return;
    }
    let pinned: Value =
        serde_json::from_str(&std::fs::read_to_string(FILE).expect("run with UPDATE_VECTORS=1"))
            .unwrap();
    assert_eq!(
        built, pinned,
        "bound outputs changed: restored wallets lose their minted notes"
    );
}

#[test]
fn blindings_are_distinct_per_index_and_account() {
    let root = WalletRoot::from_bytes([7; 32]);
    let mut seen = std::collections::HashSet::new();
    for account in 0..3 {
        for index in 0..64 {
            assert!(seen.insert(digest_to_bytes(&root.bound_blinding(account, index))));
        }
        assert!(seen.insert(digest_to_bytes(&root.spending_key(account))));
    }
}

#[test]
fn call_accounts_are_distinct_per_index_and_account() {
    let h = Hasher::new();
    let root = WalletRoot::from_bytes([7; 32]);
    let mut seen = std::collections::HashSet::new();
    for account in 0..3 {
        let view = root.view_key(account);
        assert_ne!(view, note::owner(&h, &root.spending_key(account)));
        for index in 0..64 {
            let call = call::call_digest(&h, &view, index).unwrap();
            assert!(seen.insert(call::call_account(&call)));
        }
    }
}
