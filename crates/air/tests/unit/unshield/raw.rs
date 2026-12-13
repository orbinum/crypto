//! `RawUnshield`: its commitment is the note's, `change_is_zero` holds exactly
//! without change, `call_digest` is the call account's digest of the spending key
//! for a call witness and `None` otherwise, and `public_values` are the statement's
//! for an honest witness, with the call digest last.

use orbinum_air::unshield::NUM_PV;
use orbinum_primitives::{call, note, Hasher, DIGEST_ELEMS as DIGEST};

use crate::support::unshield::{raw, witness};

#[test]
fn the_commitment_is_the_notes() {
    let h = Hasher::new();
    let w = witness(100, 50, 1);
    let owner = note::owner(&h, &w.sk);
    assert_eq!(
        raw(&w).commitment(&h),
        note::commitment(&h, w.note_value, w.asset, &owner, &w.blinding).unwrap()
    );
}

#[test]
fn change_is_zero_without_change_only() {
    assert!(raw(&witness(100, 99, 1)).change_is_zero());
    assert!(!raw(&witness(100, 50, 1)).change_is_zero());
}

#[test]
fn the_call_digest_is_the_spending_keys() {
    let h = Hasher::new();
    let mut w = witness(100, 50, 1);
    assert_eq!(raw(&w).call_digest(&h), None);
    w.call_index = Some(9);
    let view = call::view_key(&h, &w.sk);
    assert_eq!(
        raw(&w).call_digest(&h),
        Some(call::call_digest(&h, &view, 9).unwrap())
    );
}

#[test]
fn honest_public_values_are_the_statements() {
    let mut w = witness(100, 50, 1);
    for call_index in [None, Some(4)] {
        w.call_index = call_index;
        let pv = raw(&w).public_values();
        assert_eq!(pv, w.statement().unwrap().public_values().unwrap());
        let len = if call_index.is_some() {
            NUM_PV + DIGEST
        } else {
            NUM_PV
        };
        assert_eq!(pv.len(), len);
    }
}
