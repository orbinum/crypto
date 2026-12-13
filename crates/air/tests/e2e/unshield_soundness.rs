//! The unshield AIR against whole witnesses: honest cases and soundness attacks.
//! Soundness tests build *consistent* malicious traces through `RawUnshield`: every
//! hash and chaining constraint holds, so the failure comes from the guard under
//! test.
//!
//! `honest_cases`, per case: a total unshield with fee 0 and with a fee; the fee
//! taking the whole note; a partial one (100 = 50 + 1 + 49); an amount of 1; a
//! realistic one; u128 max; and a carry at every limb boundary.
//!
//! `rejects_negative_change_limb_wrap`: the change limb is −1 so that
//! 101 + 0 + (−1) = 100 holds in the field. Every hash is consistent with that
//! limb; only the range check stops it.
//!
//! `rejects_conservation_modulo_p`: without the carry bound, limb-wise
//! conservation only holds modulo p: an amount of `note + p` solves every limb
//! equation with field-valued carries. `c(c−1)(c−2) = 0` is the only constraint
//! that fails.
//!
//! `accepts_index_0_and_5_and_last`: leaves at both ends of the tree and between.
//!
//! `rejects_tampered_public_values`, `rejects_wrong_spending_key`,
//! `rejects_overspend`, `rejects_amount_equal_to_note_when_fee_positive`: the root,
//! nullifier, asset and change commitment are bound, the key must be the note's,
//! and no amount exceeds what the note holds.
//!
//! `rejects_change_commitment_when_there_is_no_change` and
//! `rejects_missing_change_commitment`: NZ ties the public change commitment to
//! whether there is change.

use std::collections::BTreeSet;

use orbinum_air::unshield::*;
use orbinum_primitives::merkle::TREE_DEPTH;
use orbinum_primitives::value::{limbs, LIMBS, LIMB_BITS};
use orbinum_primitives::{DIGEST_ELEMS as DIGEST, F};
use p3_field::{Field, PrimeCharacteristicRing, PrimeField32};

use crate::e2e_support::unshield::{assert_ok, assert_rejected, check};
use crate::support::unshield::{path_for, raw, witness};
use crate::support::{digest, ORB};

#[test]
fn honest_cases() {
    let ones: u128 = (0..4)
        .map(|k| ((1u128 << LIMB_BITS) - 1) << (LIMB_BITS * k))
        .sum();
    for (note, amount, fee) in [
        (100, 100, 0),
        (100, 99, 1),
        (100, 0, 100),
        (100, 50, 1),
        (1_000_000, 1, 0),
        (10 * ORB, 5 * ORB, ORB / 1000),
        (u128::MAX, u128::MAX - 7, 7),
        (u128::MAX, 1, 1),
        (2 * ones + 3, ones, ones),
    ] {
        assert_ok(&witness(note, amount, fee));
    }
}

#[test]
fn rejects_overspend() {
    let raw = raw(&witness(100, 50, 1));
    let mut pv = raw.public_values();
    pv[PV_AMOUNT] += F::ONE;
    assert_rejected(&raw, &pv);
}

#[test]
fn rejects_amount_equal_to_note_when_fee_positive() {
    let raw = raw(&witness(100, 99, 1));
    let mut pv = raw.public_values();
    pv[PV_AMOUNT] = F::from_u32(100);
    assert_rejected(&raw, &pv);
}

#[test]
fn rejects_negative_change_limb_wrap() {
    let mut raw = raw(&witness(100, 100, 0));
    raw.amount[0] = F::from_u32(101);
    raw.change[0] = F::NEG_ONE;
    let report = assert_rejected(&raw, &raw.public_values());
    let bad_rows: BTreeSet<usize> = report.failures.iter().map(|f| f.row).collect();
    assert_eq!(
        bad_rows,
        BTreeSet::from([R_RANGE_CHANGE0]),
        "{:?}",
        report.failures
    );
}

#[test]
fn rejects_conservation_modulo_p() {
    let note_value: u128 = 1000;
    let mut raw = raw(&witness(note_value, note_value, 0));
    raw.amount = limbs(note_value + F::ORDER_U32 as u128);
    let r = F::from_u32(1 << LIMB_BITS);
    let mut carry = F::ZERO;
    for k in 0..LIMBS - 1 {
        carry = (raw.amount[k] + raw.fee[k] + raw.change[k] + carry - raw.note[k]) * r.inverse();
        raw.carries[k] = carry;
    }
    assert_eq!(
        raw.amount[4] + raw.fee[4] + raw.change[4] + carry,
        raw.note[4]
    );
    let report = assert_rejected(&raw, &raw.public_values());
    let bad: BTreeSet<usize> = report.failures.iter().map(|f| f.constraint).collect();
    assert!(
        bad.len() < LIMBS,
        "more than the carry constraints failed: {bad:?}"
    );
}

#[test]
fn accepts_index_0_and_5_and_last() {
    for index in [0, 5, (1 << TREE_DEPTH) - 1] {
        let mut w = witness(100, 50, 1);
        w.path = path_for(index);
        assert_ok(&w);
    }
}

#[test]
fn rejects_tampered_public_values() {
    let raw = raw(&witness(100, 50, 1));
    let pv = raw.public_values();
    for (name, index, value) in [
        ("root", PV_ROOT + 3, None),
        ("nullifier", PV_NF, None),
        ("asset", PV_ASSET, Some(F::from_u32(2))),
        ("change commitment", PV_CHANGE_CM + 7, None),
    ] {
        let mut bad = pv.clone();
        bad[index] = value.unwrap_or(bad[index] + F::ONE);
        assert!(!check(&raw, &bad).is_ok(), "{name} accepted");
    }
}

#[test]
fn rejects_wrong_spending_key() {
    let honest = raw(&witness(100, 50, 1));
    let mut forged = honest.clone();
    forged.sk = digest(999);
    let mut pv = forged.public_values();
    pv[PV_ROOT..PV_ROOT + DIGEST]
        .copy_from_slice(&honest.public_values()[PV_ROOT..PV_ROOT + DIGEST]);
    assert_rejected(&forged, &pv);
}

#[test]
fn rejects_change_commitment_when_there_is_no_change() {
    let raw = raw(&witness(100, 99, 1));
    let mut pv = raw.public_values();
    pv[PV_CHANGE_CM] = F::ONE;
    assert_rejected(&raw, &pv);
}

#[test]
fn rejects_missing_change_commitment() {
    let raw = raw(&witness(100, 50, 1));
    let mut pv = raw.public_values();
    pv[PV_CHANGE_CM..PV_CHANGE_CM + DIGEST].fill(F::ZERO);
    assert_rejected(&raw, &pv);
}
