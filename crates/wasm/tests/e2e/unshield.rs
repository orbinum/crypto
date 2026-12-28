//! An unshield through the JSON surface. The pool's view of a shield gives the note's
//! commitment, and any change to a statement breaks its proof.
//!
//! `unshield_round_trip_and_statement_matches_primitives`: the statement's root, tree,
//! nullifier (at the witness's tree and the position the path spells) and commitment are the ones the note
//! functions compute from the witness;
//! the commitment from the hidden owner is the same; an amount changed, or another
//! chain, is refused.

use orbinum_wasm::api::{self, UnshieldStatementJson};

use crate::support::CHAIN;
use crate::support::{path, unshield_witness};

#[test]
fn unshield_round_trip_and_statement_matches_primitives() {
    let w = unshield_witness();
    let (statement, proof) = api::prove_unshield(&w.to_string(), CHAIN, &[1u8; 64]).unwrap();
    api::verify_unshield(&statement, CHAIN, &proof).unwrap();

    let s: UnshieldStatementJson = serde_json::from_str(&statement).unwrap();
    let sk = w["sk"].as_str().unwrap();
    let owner = api::owner(sk).unwrap();
    let cm = api::note_commitment(
        "1000000000000000000000",
        0,
        &owner,
        w["blinding"].as_str().unwrap(),
    )
    .unwrap();
    assert_eq!(s.root, api::merkle_root(&cm, &path().to_string()).unwrap());
    let nk = api::nullifier_key(sk).unwrap();
    let position = (0..20).filter(|l| l % 3 == 1).map(|l| 1u32 << l).sum();
    assert_eq!(s.tree, 4);
    assert_eq!(s.nullifier, api::nullifier(&cm, 4, position, &nk).unwrap());
    let hidden = api::hidden_owner(&owner, w["blinding"].as_str().unwrap()).unwrap();
    assert_eq!(
        api::commitment_from_hidden("1000000000000000000000", 0, &hidden).unwrap(),
        cm
    );

    let mut bad = s;
    bad.amount = "400000000000000000001".into();
    assert!(api::verify_unshield(&serde_json::to_string(&bad).unwrap(), CHAIN, &proof).is_err());
    let other = format!("0x{}", "c5".repeat(32));
    assert!(api::verify_unshield(&statement, &other, &proof).is_err());
}
