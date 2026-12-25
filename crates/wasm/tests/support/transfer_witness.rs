//! `transfer_witness`: an `n` → `n` transfer of root `[3; 32]`'s account 1 to itself:
//! one real input of 100 and `n - 1` dummies, one output of 99 and `n - 1` of 0, a fee
//! of 1.

use orbinum_wasm::api;
use serde_json::json;

use super::hex48::hex48;
use super::path::path;

pub fn transfer_witness(n: u8) -> serde_json::Value {
    let sk = api::spending_key(&[3u8; 32], 1).unwrap();
    let owner = api::owner(&sk).unwrap();
    let inputs: Vec<_> = (0..n)
        .map(|i| json!({ "value": if i == 0 { "100" } else { "0" }, "sk": sk, "blinding": hex48(i + 1), "path": path(), "tree": 2 }))
        .collect();
    let outputs: Vec<_> = (0..n)
        .map(|j| json!({ "value": if j == 0 { "99" } else { "0" }, "owner": owner, "blinding": hex48(j + 20) }))
        .collect();
    json!({
        "inputs": inputs,
        "outputs": outputs,
        "asset": 0,
        "fee": "1",
        "memoHash": hex::encode([5u8; 32]),
    })
}
