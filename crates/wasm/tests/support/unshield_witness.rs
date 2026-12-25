//! `unshield_witness`: an unshield of 400 ORB with a fee of 1000 base units from a note
//! of 1000 ORB of root `[7; 32]`'s account 0, its change back to the same owner.

use orbinum_wasm::api;
use serde_json::json;

use super::hex48::hex48;
use super::path::path;

pub fn unshield_witness() -> serde_json::Value {
    let sk = api::spending_key(&[7u8; 32], 0).unwrap();
    json!({
        "sk": sk,
        "noteValue": "1000000000000000000000",
        "asset": 0,
        "blinding": hex48(9),
        "path": path(),
        "tree": 4,
        "amount": "400000000000000000000",
        "fee": "1000",
        "changeValue": "599999999999999999000",
        "changeOwner": api::owner(&sk).unwrap(),
        "changeBlinding": hex48(11),
        "recipient": hex::encode([0xabu8; 32]),
        "memoHash": hex::encode([0xcdu8; 32]),
    })
}
