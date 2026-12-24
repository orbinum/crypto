//! `TransferWitnessJson` reads `{ inputs, outputs, asset, fee, memoHash }`; `parse`
//! (crate-private, seen through `prove_transfer`) checks the shape before any note and
//! names every field it refuses. Unknown fields are refused, in a note too.

use orbinum_wasm::api::{self, Error, TransferWitnessJson};
use serde_json::json;

use crate::support::transfer_witness;
use crate::support::CHAIN;

fn refusal(w: serde_json::Value) -> Error {
    api::prove_transfer(&w.to_string(), CHAIN, &[0u8; 64]).unwrap_err()
}

#[test]
fn it_reads_the_wallets_json() {
    let w: TransferWitnessJson = serde_json::from_value(transfer_witness(4)).unwrap();
    assert_eq!((w.inputs.len(), w.outputs.len()), (4, 4));
    assert_eq!((w.asset, w.fee.as_str()), (0, "1"));
    assert_eq!(w.memo_hash, "05".repeat(32));
    assert_eq!(w.inputs[0].value, "100");
    assert_eq!(w.inputs[0].path.len(), 20);
    assert_eq!(w.outputs[0].value, "99");
}

#[test]
fn each_field_is_refused_by_name() {
    let cases = [
        (
            "/inputs/0/value",
            json!("-1"),
            "input value: ParseIntError { kind: InvalidDigit }",
        ),
        (
            "/inputs/0/sk",
            json!("ff".repeat(48)),
            "input sk: NonCanonicalElement",
        ),
        (
            "/inputs/0/blinding",
            json!("00"),
            "input blinding: expected 48 bytes, got 1",
        ),
        (
            "/inputs/0/path/3/sibling",
            json!("ff".repeat(48)),
            "path sibling: NonCanonicalElement",
        ),
        (
            "/outputs/1/value",
            json!(""),
            "output value: ParseIntError { kind: Empty }",
        ),
        (
            "/outputs/1/owner",
            json!("ff".repeat(48)),
            "output owner: NonCanonicalElement",
        ),
        (
            "/outputs/1/blinding",
            json!("zz"),
            "output blinding: InvalidHexCharacter { c: 'z', index: 0 }",
        ),
        (
            "/fee",
            json!("1e3"),
            "fee: ParseIntError { kind: InvalidDigit }",
        ),
        (
            "/memoHash",
            json!("05"),
            "memoHash: expected 32 bytes, got 1",
        ),
    ];
    for (pointer, value, message) in cases {
        let mut w = transfer_witness(2);
        *w.pointer_mut(pointer).unwrap() = value;
        assert_eq!(refusal(w), Error(message.into()), "{pointer}");
    }
}

#[test]
fn the_shape_is_checked_before_any_note() {
    let mut w = transfer_witness(2);
    w["inputs"][0]["sk"] = json!("00");
    w["outputs"].as_array_mut().unwrap().pop();
    assert_eq!(
        refusal(w),
        Error("a transfer is 2 → 2, 4 → 4 or 8 → 8, not 2 → 1".into())
    );
}

#[test]
fn unknown_fields_are_refused() {
    let mut w = transfer_witness(2);
    w["extra"] = json!(1);
    assert!(refusal(w)
        .0
        .starts_with("witness: Error(\"unknown field `extra`"));
    let mut w = transfer_witness(2);
    w["inputs"][0]["owner"] = json!("00");
    assert!(refusal(w)
        .0
        .starts_with("witness: Error(\"unknown field `owner`"));
}
