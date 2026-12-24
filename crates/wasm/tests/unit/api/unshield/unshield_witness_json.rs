//! `UnshieldWitnessJson` reads the wallet's camelCase JSON, `callIndex` optional;
//! `parse` (crate-private, seen through `prove_unshield`) names every field it refuses.
//! A field refused reports before the entropy is read, so these tests make no proof.

use orbinum_wasm::api::{self, Error, UnshieldWitnessJson};
use serde_json::json;

use crate::support::unshield_witness;
use crate::support::CHAIN;

#[test]
fn it_reads_the_wallets_json() {
    let w: UnshieldWitnessJson = serde_json::from_value(unshield_witness()).unwrap();
    assert_eq!(w.note_value, "1000000000000000000000");
    assert_eq!(w.change_value, "599999999999999999000");
    assert_eq!(w.path.len(), 20);
    assert_eq!(w.call_index, None);
    let mut call = unshield_witness();
    call["callIndex"] = json!(3);
    let w: UnshieldWitnessJson = serde_json::from_value(call).unwrap();
    assert_eq!(w.call_index, Some(3));
}

#[test]
fn each_field_is_refused_by_name() {
    let bad = json!("ff".repeat(48));
    let cases = [
        ("sk", bad.clone(), "sk: NonCanonicalElement"),
        (
            "noteValue",
            json!("x"),
            "noteValue: ParseIntError { kind: InvalidDigit }",
        ),
        ("blinding", bad.clone(), "blinding: NonCanonicalElement"),
        ("amount", json!(""), "amount: ParseIntError { kind: Empty }"),
        (
            "fee",
            json!("-1"),
            "fee: ParseIntError { kind: InvalidDigit }",
        ),
        (
            "changeValue",
            json!("1.5"),
            "changeValue: ParseIntError { kind: InvalidDigit }",
        ),
        (
            "changeOwner",
            bad.clone(),
            "changeOwner: NonCanonicalElement",
        ),
        (
            "changeBlinding",
            json!("00"),
            "changeBlinding: expected 48 bytes, got 1",
        ),
        (
            "recipient",
            json!("ab"),
            "recipient: expected 32 bytes, got 1",
        ),
        (
            "memoHash",
            json!("zz"),
            "memoHash: InvalidHexCharacter { c: 'z', index: 0 }",
        ),
    ];
    for (field, value, message) in cases {
        let mut w = unshield_witness();
        w[field] = value;
        assert_eq!(
            api::prove_unshield(&w.to_string(), CHAIN, &[]),
            Err(Error(message.into())),
            "{field}"
        );
    }
    let mut w = unshield_witness();
    w["path"][7]["sibling"] = bad;
    assert_eq!(
        api::prove_unshield(&w.to_string(), CHAIN, &[]),
        Err(Error("path sibling: NonCanonicalElement".into()))
    );
}
