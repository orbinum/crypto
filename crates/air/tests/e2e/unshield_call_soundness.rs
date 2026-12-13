//! The call spend (`Kind::Call`) against whole witnesses: a bound spend into a
//! keyless call account. The proof derives `view = C(tag(VIEW), SK)` from the key
//! that spends the note and publishes `call = C(view, [CALL, index, 0…])`.
//!
//! `honest_call_spends`: the native `call_digest` of the spending key is what the
//! AIR computes, for indexes 0, 7 and the largest canonical one.
//!
//! `rejects_another_keys_call_digest`: a prover holding one key cannot publish
//! the call digest of another key's account, nor of a view key it was handed.
//!
//! `rejects_a_view_row_of_another_key`: only the view row hashes another key,
//! the owner and the nullifier rows stay honest, and the call row follows it
//! consistently: the constant SK register refuses it.
//!
//! `rejects_a_tampered_call_row`: a consistent trace whose call row hashes
//! another tag, or a nonzero tail, gives another digest, and the AIR refuses it
//! even when the public value is that digest.

use orbinum_air::common::{call_block, concat, tag_block};
use orbinum_air::unshield::*;
use orbinum_primitives::{call, tags, Hasher, DIGEST_ELEMS as DIGEST, F};
use p3_field::{PrimeCharacteristicRing, PrimeField32};

use crate::e2e_support::call::{call_check, called, output_of, with_call_input, with_input};
use crate::support::digest;

#[test]
fn honest_call_spends() {
    let h = Hasher::new();
    for index in [0, 7, F::ORDER_U32 - 1] {
        let w = called(600, 1, index);
        let statement = w.statement().unwrap();
        let raw = w.raw().unwrap();
        let pv = statement.public_values().unwrap();
        assert_eq!(statement.kind(), Kind::Call);
        assert_eq!(pv.len(), NUM_PV + DIGEST);
        assert_eq!(pv, raw.public_values());
        let view = call::view_key(&h, &w.sk);
        assert_eq!(
            statement.call,
            Some(call::call_digest(&h, &view, index).unwrap())
        );
        let trace = raw.trace(MIN_ROWS);
        assert_eq!(row_output(&trace, R_VIEW)[..DIGEST], view);
        assert!(call_check(&trace, &pv), "index {index}");
    }
    let w = called(600, 1, F::ORDER_U32);
    assert_eq!(w.statement(), Err(WitnessError::CallIndexOutOfRange));
    assert!(w.raw().is_err());
}

#[test]
fn rejects_another_keys_call_digest() {
    let h = Hasher::new();
    let w = called(600, 1, 3);
    let raw = w.raw().unwrap();
    let trace = raw.trace(MIN_ROWS);
    let victim = digest(99);
    for stolen in [
        call::call_digest(&h, &call::view_key(&h, &victim), 3).unwrap(),
        call::call_digest(&h, &call::view_key(&h, &victim), 0).unwrap(),
    ] {
        let mut pv = raw.public_values();
        pv[PV_CALL..].copy_from_slice(&stolen);
        assert!(!call_check(&trace, &pv));
    }

    let mut forged = raw.trace(MIN_ROWS);
    let victim_view = call::view_key(&h, &victim);
    let input = concat(&victim_view, &call_block(F::from_u32(3)));
    with_call_input(&mut forged, input);
    let mut pv = raw.public_values();
    pv[PV_CALL..].copy_from_slice(&output_of(input));
    assert!(!call_check(&forged, &pv), "a view key that is not SK's");
}

#[test]
fn rejects_a_view_row_of_another_key() {
    let h = Hasher::new();
    let w = called(600, 1, 3);
    let raw = w.raw().unwrap();
    let other = digest(99);
    let view = call::view_key(&h, &other);
    let mut trace = raw.trace(MIN_ROWS);
    with_input(&mut trace, R_VIEW, concat(&tag_block(tags::VIEW), &other));
    let input = concat(&view, &call_block(F::from_u32(3)));
    with_call_input(&mut trace, input);
    let mut pv = raw.public_values();
    pv[PV_CALL..].copy_from_slice(&output_of(input));
    assert!(!call_check(&trace, &pv));
}

#[test]
fn rejects_a_tampered_call_row() {
    let h = Hasher::new();
    let w = called(600, 1, 3);
    let raw = w.raw().unwrap();
    let view = call::view_key(&h, &w.sk);
    let mut other_tag = call_block(F::from_u32(3));
    other_tag[0] = F::from_u32(tags::NOTE);
    let mut tail = call_block(F::from_u32(3));
    tail[DIGEST - 1] = F::ONE;
    for (name, right) in [
        ("tag", other_tag),
        ("tail", tail),
        ("view tag", tag_block(tags::VIEW)),
    ] {
        let input = concat(&view, &right);
        let mut trace = raw.trace(MIN_ROWS);
        with_call_input(&mut trace, input);
        let mut pv = raw.public_values();
        pv[PV_CALL..].copy_from_slice(&output_of(input));
        assert!(!call_check(&trace, &pv), "{name}");
    }
}
