//! `TransferStatementJson` is the AIR's `TransferPublic` with its shape's AIR id (none
//! for a statement of no shape), digests in hex and the fee in decimal, as camelCase
//! JSON; `parse` (crate-private, seen through `verify_transfer`) refuses a statement
//! labelled for another shape's AIR and names every field it refuses.

use orbinum_air::transfer::{Shape, TransferPublic};
use orbinum_primitives::{digest_from_bytes, Digest};
use orbinum_wasm::api::{self, Error, TransferStatementJson};

use crate::support::hex48;
use crate::support::CHAIN;

type Change = fn(&mut TransferStatementJson);

fn d(seed: u8) -> Digest {
    digest_from_bytes(&hex::decode(hex48(seed)).unwrap().try_into().unwrap()).unwrap()
}

fn public(notes: usize) -> TransferPublic {
    TransferPublic {
        roots: vec![d(1); notes],
        trees: vec![0; notes],
        nullifiers: (0..notes).map(|i| d(10 + i as u8)).collect(),
        commitments: (0..notes).map(|i| d(20 + i as u8)).collect(),
        asset: 3,
        fee: u128::MAX,
        memo_hash: [6u8; 32],
    }
}

#[test]
fn it_is_the_airs_statement() {
    let s = TransferStatementJson::from(&public(4));
    assert_eq!(
        s,
        TransferStatementJson {
            air: Shape::N4.air_id().into(),
            roots: vec![hex48(1); 4],
            trees: vec![0; 4],
            nullifiers: (10..14).map(hex48).collect(),
            commitments: (20..24).map(hex48).collect(),
            asset: 3,
            fee: u128::MAX.to_string(),
            memo_hash: "06".repeat(32),
        }
    );
    assert_eq!(TransferStatementJson::from(&public(3)).air, "");
}

#[test]
fn its_json_is_camel_case_and_strict() {
    let text = serde_json::to_string(&TransferStatementJson::from(&public(2))).unwrap();
    assert!(text.starts_with("{\"air\":\"orbinum/transfer/v2-n2\",\"roots\":["));
    assert!(text.contains("\"memoHash\":\""));
    let back: TransferStatementJson = serde_json::from_str(&text).unwrap();
    assert_eq!(back, TransferStatementJson::from(&public(2)));
    let mut v: serde_json::Value = serde_json::from_str(&text).unwrap();
    v["extra"] = serde_json::json!(1);
    assert!(serde_json::from_value::<TransferStatementJson>(v).is_err());
}

#[test]
fn a_statement_for_another_air_is_refused() {
    let mut s = TransferStatementJson::from(&public(2));
    s.air = Shape::N4.air_id().into();
    assert_eq!(
        api::verify_transfer(&serde_json::to_string(&s).unwrap(), CHAIN, &[]),
        Err(Error(format!(
            "statement is for {}, not {}",
            Shape::N4.air_id(),
            Shape::N2.air_id()
        )))
    );
}

#[test]
fn each_field_is_refused_by_name() {
    let cases: [(Change, &str); 4] = [
        (
            |s| s.nullifiers[1] = "00".into(),
            "nullifier: expected 48 bytes, got 1",
        ),
        (
            |s| s.commitments[0] = "ff".repeat(48),
            "commitment: NonCanonicalElement",
        ),
        (
            |s| s.fee = "-5".into(),
            "fee: ParseIntError { kind: InvalidDigit }",
        ),
        (
            |s| s.memo_hash = "0x06".into(),
            "memoHash: expected 32 bytes, got 1",
        ),
    ];
    for (change, message) in cases {
        let mut s = TransferStatementJson::from(&public(2));
        change(&mut s);
        assert_eq!(
            api::verify_transfer(&serde_json::to_string(&s).unwrap(), CHAIN, &[]),
            Err(Error(message.into()))
        );
    }
}
