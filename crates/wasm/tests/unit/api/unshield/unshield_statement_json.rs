//! `UnshieldStatementJson` is the AIR's `UnshieldPublic` with its kind's AIR id,
//! digests in hex and amounts in decimal, as camelCase JSON, `call` optional on the way
//! in; `parse` (crate-private, seen through `verify_unshield`) refuses a statement
//! whose `air` is not the one its `call` implies, and names every field it refuses.

use orbinum_air::unshield::{self, UnshieldPublic};
use orbinum_primitives::{digest_from_bytes, Digest};
use orbinum_wasm::api::{self, Error, UnshieldStatementJson};

use crate::support::hex48;
use crate::support::CHAIN;

type Change = fn(&mut UnshieldStatementJson, &str);

fn d(seed: u8) -> Digest {
    digest_from_bytes(&hex::decode(hex48(seed)).unwrap().try_into().unwrap()).unwrap()
}

fn public(call: Option<Digest>) -> UnshieldPublic {
    UnshieldPublic {
        root: d(1),
        tree: 0,
        nullifier: d(2),
        amount: 400,
        fee: u128::MAX,
        asset: 5,
        change_commitment: Some(d(3)),
        recipient: [0xab; 32],
        memo_hash: [0xcd; 32],
        call,
    }
}

#[test]
fn it_is_the_airs_statement() {
    assert_eq!(
        UnshieldStatementJson::from(&public(None)),
        UnshieldStatementJson {
            air: unshield::AIR_ID.into(),
            root: hex48(1),
            tree: 0,
            nullifier: hex48(2),
            amount: "400".into(),
            fee: u128::MAX.to_string(),
            asset: 5,
            change_commitment: Some(hex48(3)),
            recipient: "ab".repeat(32),
            memo_hash: "cd".repeat(32),
            call: None,
        }
    );
    let call = UnshieldStatementJson::from(&public(Some(d(4))));
    assert_eq!(call.air, unshield::CALL_AIR_ID);
    assert_eq!(call.call, Some(hex48(4)));
    let mut no_change = public(None);
    no_change.change_commitment = None;
    assert_eq!(
        UnshieldStatementJson::from(&no_change).change_commitment,
        None
    );
}

#[test]
fn its_json_is_camel_case_and_call_is_optional() {
    let text = serde_json::to_string(&UnshieldStatementJson::from(&public(None))).unwrap();
    assert!(text.contains("\"changeCommitment\":\""));
    assert!(text.contains("\"memoHash\":\""));
    assert!(text.ends_with("\"call\":null}"));
    let mut v: serde_json::Value = serde_json::from_str(&text).unwrap();
    v.as_object_mut().unwrap().remove("call");
    assert_eq!(
        serde_json::from_value::<UnshieldStatementJson>(v.clone()).unwrap(),
        UnshieldStatementJson::from(&public(None))
    );
    v["extra"] = serde_json::json!(1);
    assert!(serde_json::from_value::<UnshieldStatementJson>(v).is_err());
}

#[test]
fn a_statement_for_another_air_is_refused() {
    let mut plain = UnshieldStatementJson::from(&public(None));
    plain.air = unshield::CALL_AIR_ID.into();
    assert_eq!(
        api::verify_unshield(&serde_json::to_string(&plain).unwrap(), CHAIN, &[]),
        Err(Error(format!(
            "statement is for {}, not {}",
            unshield::CALL_AIR_ID,
            unshield::AIR_ID
        )))
    );
    let mut call = UnshieldStatementJson::from(&public(Some(d(4))));
    call.air = unshield::AIR_ID.into();
    assert_eq!(
        api::verify_unshield(&serde_json::to_string(&call).unwrap(), CHAIN, &[]),
        Err(Error(format!(
            "statement is for {}, not {}",
            unshield::AIR_ID,
            unshield::CALL_AIR_ID
        )))
    );
}

#[test]
fn each_field_is_refused_by_name() {
    let bad = "ff".repeat(48);
    let cases: [(Change, &str); 8] = [
        (|s, b| s.call = Some(b.into()), "call: NonCanonicalElement"),
        (|s, b| s.root = b.into(), "root: NonCanonicalElement"),
        (
            |s, b| s.nullifier = b.into(),
            "nullifier: NonCanonicalElement",
        ),
        (
            |s, _| s.amount = "x".into(),
            "amount: ParseIntError { kind: InvalidDigit }",
        ),
        (
            |s, _| s.fee = "".into(),
            "fee: ParseIntError { kind: Empty }",
        ),
        (
            |s, b| s.change_commitment = Some(b.into()),
            "changeCommitment: NonCanonicalElement",
        ),
        (
            |s, _| s.recipient = "00".into(),
            "recipient: expected 32 bytes, got 1",
        ),
        (
            |s, _| s.memo_hash = "zz".into(),
            "memoHash: InvalidHexCharacter { c: 'z', index: 0 }",
        ),
    ];
    for (change, message) in cases {
        let mut s = UnshieldStatementJson::from(&public(None));
        change(&mut s, &bad);
        assert_eq!(
            api::verify_unshield(&serde_json::to_string(&s).unwrap(), CHAIN, &[]),
            Err(Error(message.into()))
        );
    }
}
