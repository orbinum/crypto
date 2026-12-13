//! `bound_output` returns `{ blinding, hidden }`: the wallet root's bound blinding of
//! the index, and the hidden owner of the account's owner under it, the same as
//! `hidden_owner` gives.

use orbinum_keys::derive::WalletRoot;
use orbinum_primitives::{digest_to_bytes, note, Hasher};
use orbinum_wasm::api;
use serde_json::json;

use crate::support::{parse, ALICE};

#[test]
fn it_is_the_roots_bound_blinding_and_its_hidden_owner() {
    let r = WalletRoot::from_bytes(ALICE);
    let h = Hasher::new();
    let blinding = r.bound_blinding(1, 9);
    let hidden = note::hidden_owner(&h, &note::owner(&h, &r.spending_key(1)), &blinding);
    assert_eq!(
        parse(&api::bound_output(&ALICE, 1, 9).unwrap()),
        json!({
            "blinding": hex::encode(digest_to_bytes(&blinding)),
            "hidden": hex::encode(digest_to_bytes(&hidden)),
        })
    );
}

#[test]
fn its_hidden_owner_is_hidden_owners() {
    let out = parse(&api::bound_output(&ALICE, 0, 3).unwrap());
    let owner = api::owner(&api::spending_key(&ALICE, 0).unwrap()).unwrap();
    assert_eq!(
        out["hidden"],
        json!(api::hidden_owner(&owner, out["blinding"].as_str().unwrap()).unwrap())
    );
    assert_ne!(out, parse(&api::bound_output(&ALICE, 0, 4).unwrap()));
}
