//! A call spend through the JSON surface.
//!
//! `call_spend_round_trip`: a spend into call account 3 of the root's account 0:
//! its statement names the call AIR and carries the call digest the view key
//! derives; without that digest, or under another one, the proof is refused.

use orbinum_wasm::api::{self, UnshieldStatementJson};
use serde_json::json;

use crate::support::unshield_witness;
use crate::support::CHAIN;

#[test]
fn call_spend_round_trip() {
    let mut w = unshield_witness();
    w["callIndex"] = json!(3);
    let (statement, proof) = api::prove_unshield(&w.to_string(), CHAIN, &[2u8; 64]).unwrap();
    api::verify_unshield(&statement, CHAIN, &proof).unwrap();
    let s: UnshieldStatementJson = serde_json::from_str(&statement).unwrap();
    let ids: serde_json::Value = serde_json::from_str(&api::air_ids()).unwrap();
    assert_eq!(s.air, ids["unshieldCall"]);
    let view = api::view_key(&[7u8; 32], 0).unwrap();
    let call = api::call_digest(&view, 3).unwrap();
    assert_eq!(s.call.as_deref(), Some(call.as_str()));
    assert_eq!(api::call_account(&call).unwrap().len(), 40);
    assert_ne!(api::call_digest(&view, 4).unwrap(), call);

    let mut other = serde_json::from_str::<UnshieldStatementJson>(&statement).unwrap();
    other.call = Some(api::call_digest(&view, 4).unwrap());
    assert!(api::verify_unshield(&serde_json::to_string(&other).unwrap(), CHAIN, &proof).is_err());
    let mut plain = serde_json::from_str::<UnshieldStatementJson>(&statement).unwrap();
    plain.call = None;
    assert!(api::verify_unshield(&serde_json::to_string(&plain).unwrap(), CHAIN, &proof).is_err());
    plain.air = ids["unshield"].as_str().unwrap().into();
    assert!(api::verify_unshield(&serde_json::to_string(&plain).unwrap(), CHAIN, &proof).is_err());
}
