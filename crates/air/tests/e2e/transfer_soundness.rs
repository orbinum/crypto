//! The transfer AIR against whole witnesses, every shape (2, 4, 8): honest cases,
//! soundness attacks and the checks the statement keeps. Malicious witnesses are
//! built consistently through `RawTransfer`, so the failure comes from the guard
//! under test.
//!
//! `honest_cases`, per case: fee 0; fee > 0; all to fee; a large transfer; the
//! largest u128 fee, with dummies; u128::MAX split; a negative carry; full limbs
//! merged and split.
//!
//! `rejects_unbalanced_transfers`: a fee from nowhere, a bigger output, and the
//! last output changed alone.
//!
//! `a_dummy_proves_no_membership`: any root for the dummy, and a corrupted dummy
//! path, still verify: the pallet requires every root to be known.
//!
//! `real_notes_and_dummies_in_any_slot`: a dummy publishes its own nullifier,
//! nonzero and not the real input's. `rejects_a_dummy_with_another_nullifier`: a
//! dummy publishing zero, or the real input's nullifier, instead of its own.
//!
//! Conservation covers every limb boundary carrying in both directions, the
//! pre-gasless balance (outputs equal inputs with a fee on top) and theft (the
//! public commitment of a bigger output, a negative limb, a value of 2^128 or
//! more, a non-canonical limb split, a dummy that adds value). `honest_cases`
//! ends with every input full of carries, into one output: the widest carries.
//!
//! `rejects_conservation_modulo_p`: field-valued carries make `out = in + p`
//! balance modulo p. A signed carry has only `[−offset, offset)` as encodings, so
//! the first carry (−31) has none and conservation objects.
//!
//! `rejects_limbs_out_of_range`: theft through limbs that balance in the field,
//! each caught by a range check: +100 to output 0 and −100 (wrapping) to the last
//! output; the same in limb 1; values of 2^128 or more (a 25-bit top limb on an
//! input and an output); one value split non-canonically (limb 0 of 27 bits,
//! limb 1 minus one).
//!
//! `rejects_a_dummy_that_adds_value`: a dummy that adds value under the real
//! input's root: NZ = 1 is forced by its limbs, and then its path must reach that
//! root.
//!
//! `rejects_tampered_public_values`: every root, nullifier, commitment, the asset
//! and the fee; the memo hash is bound by Fiat–Shamir (`production_prove_and_verify`
//! in `transfer`).
//!
//! The same note twice (`the_same_note_twice_is_refused_by_the_statement`): every
//! hash is consistent and the circuit alone accepts it, both nullifiers being
//! right; the statement, which the verifier reads first, refuses equal
//! nullifiers.

use orbinum_air::transfer::*;
use orbinum_primitives::value::{limbs, LIMBS, LIMB_BITS};
use orbinum_primitives::{DIGEST_ELEMS as DIGEST, F};
use p3_field::{Field, PrimeCharacteristicRing, PrimeField32};

use crate::e2e_support::transfer::{assert_ok, assert_rejected, check, R};
use crate::support::transfer::{full, honest, witness};
use crate::support::{digest, ORB};

#[test]
fn honest_cases() {
    let ones: u128 = (0..4).map(|k| (R - 1) << (LIMB_BITS * k)).sum();
    for shape in Shape::ALL {
        for (ins, outs, fee) in [
            (vec![60, 40], vec![70, 30], 0),
            (vec![60, 40], vec![70, 25], 5),
            (vec![60, 40], vec![], 100),
            (
                vec![1000 * ORB, 1000 * ORB],
                vec![1500 * ORB, 499 * ORB],
                ORB,
            ),
            (vec![u128::MAX], vec![], u128::MAX),
            (vec![u128::MAX], vec![u128::MAX - 1, 1], 0),
            (vec![R - 1, R - 1], vec![2 * R - 2], 0),
            (vec![ones, ones], vec![2 * ones], 0),
            (vec![2 * ones, 1], vec![ones, ones], 1),
        ] {
            assert_ok(&witness(shape, &ins, &outs, fee));
        }
        assert_ok(&full(shape));
    }
    let n = Shape::N8.notes();
    let ins = vec![ones; n];
    assert_ok(&witness(Shape::N8, &ins, &[ones * n as u128], 0));
    assert_ok(&witness(Shape::N8, &[ones * n as u128], &ins, 0));
}

#[test]
fn rejects_unbalanced_transfers() {
    for shape in Shape::ALL {
        let (raw, mut pv) = honest(&witness(shape, &[60, 40], &[70, 30], 0));
        pv[shape.pv_fee()] = F::ONE;
        assert_rejected(&raw, &pv);
        let mut bigger = raw.clone();
        bigger.output[0] = limbs(71);
        assert_rejected(&bigger, &bigger.public_values());
        let mut extra = raw.clone();
        extra.output[shape.notes() - 1] = limbs(1);
        assert_rejected(&extra, &extra.public_values());
    }
}

#[test]
fn rejects_conservation_modulo_p() {
    for shape in Shape::ALL {
        let (mut raw, _) = honest(&witness(shape, &[1000], &[1000], 0));
        raw.output[0] = limbs(1000 + F::ORDER_U32 as u128);
        let r = F::from_u32(1 << LIMB_BITS);
        let mut carry = F::ZERO;
        for k in 0..LIMBS - 1 {
            let outs: F = raw.output.iter().map(|o| o[k]).sum();
            let ins: F = raw.input.iter().map(|x| x[k]).sum();
            carry = (outs + raw.fee[k] + carry - ins) * r.inverse();
            raw.carries[k] = carry;
        }
        assert_eq!(raw.carries[0], -F::from_u32(31));
        assert_rejected(&raw, &raw.public_values());
    }
}

#[test]
fn rejects_a_negative_input_limb() {
    for shape in Shape::ALL {
        let (mut raw, _) = honest(&witness(shape, &[100], &[100], 0));
        raw.input[0][0] = F::from_u32(101);
        raw.input[1][0] = F::NEG_ONE;
        let report = assert_rejected(&raw, &raw.public_values());
        let range_row = row_in(shape.perm_in(1)) + RANGE_OFFSET_IN;
        assert!(
            report.failures.iter().any(|f| f.row == range_row),
            "{:?}",
            report.failures
        );
    }
}

#[test]
fn rejects_limbs_out_of_range() {
    let big = |x: u32| F::from_u32(x);
    for shape in Shape::ALL {
        let n = shape.notes();
        let (base, _) = honest(&full(shape));
        let mut a = base.clone();
        a.output[0][0] += big(100);
        a.output[n - 1][0] -= big(100);
        assert_rejected(&a, &a.public_values());
        let mut e = base.clone();
        e.output[0][1] += big(1000);
        e.output[n - 1][1] -= big(1000);
        assert_rejected(&e, &e.public_values());
        let mut b = base.clone();
        b.input[0][LIMBS - 1] += big(1 << 24);
        b.output[n - 1][LIMBS - 1] += big(1 << 24);
        assert_rejected(&b, &b.public_values());
        let mut d = base.clone();
        d.output[n - 1][0] += big(1 << 26);
        d.output[n - 1][1] -= F::ONE;
        assert_rejected(&d, &d.public_values());
    }
}

#[test]
fn rejects_a_dummy_that_adds_value() {
    for shape in Shape::ALL {
        let n = shape.notes();
        let w = witness(shape, &[100], &[100], 0);
        let (mut raw, pv) = honest(&w);
        raw.input[n - 1] = limbs(7);
        raw.output[0] = limbs(107);
        let mut bad = raw.public_values();
        let root = shape.pv_root(n - 1);
        bad[root..root + DIGEST].copy_from_slice(&pv[root..root + DIGEST]);
        assert_rejected(&raw, &bad);
    }
}

#[test]
fn rejects_wrong_spending_key_on_any_input() {
    for shape in Shape::ALL {
        let (honest_raw, pv) = honest(&full(shape));
        for i in 0..shape.notes() {
            let mut forged = honest_raw.clone();
            forged.sk[i] = digest(999);
            let mut bad = forged.public_values();
            let roots = shape.pv_root(0)..shape.pv_root(shape.notes());
            bad[roots.clone()].copy_from_slice(&pv[roots]);
            assert_rejected(&forged, &bad);
        }
    }
}

#[test]
fn rejects_tampered_public_values() {
    for shape in Shape::ALL {
        let (raw, pv) = honest(&full(shape));
        for index in 0..shape.pv_memo() {
            let mut bad = pv.clone();
            bad[index] += F::ONE;
            assert!(
                !check(&raw, &bad).is_ok(),
                "{shape:?}: public value {index} accepted"
            );
        }
    }
}

#[test]
fn rejects_swapped_roots_and_tampered_siblings() {
    for shape in Shape::ALL {
        let (raw, pv) = honest(&full(shape));
        let (r0, r1) = (shape.pv_root(0), shape.pv_root(1));
        let mut swapped = pv.clone();
        swapped[r0..r0 + DIGEST].copy_from_slice(&pv[r1..r1 + DIGEST]);
        swapped[r1..r1 + DIGEST].copy_from_slice(&pv[r0..r0 + DIGEST]);
        assert_rejected(&raw, &swapped);
        let mut tampered = raw.clone();
        tampered.path[shape.notes() - 1][7].sibling[0] += F::ONE;
        assert_rejected(&tampered, &pv);
    }
}

#[test]
fn notes_from_different_trees_each_against_its_own_root() {
    for shape in Shape::ALL {
        let w = full(shape);
        let s = w.statement().unwrap();
        assert_ne!(s.roots[0], s.roots[1]);
        assert_ok(&w);
    }
}

#[test]
fn the_same_note_twice_is_refused_by_the_statement() {
    for shape in Shape::ALL {
        let mut w = witness(shape, &[50, 50], &[100], 0);
        w.inputs[1] = w.inputs[0].clone();
        assert_eq!(w.statement().err(), Some(WitnessError::SameNoteTwice));
        let raw = w.raw().unwrap();
        assert!(check(&raw, &raw.public_values()).is_ok());
        let mut s = full(shape).statement().unwrap();
        s.nullifiers[1] = s.nullifiers[0];
        assert_eq!(s.public_values().err(), Some(StatementError::SameNoteTwice));
    }
}

#[test]
fn real_notes_and_dummies_in_any_slot() {
    for shape in Shape::ALL {
        let n = shape.notes();
        for slot in 0..n {
            let mut ins = vec![0u128; n];
            ins[slot] = 100;
            let w = witness(shape, &ins, &[60, 35], 5);
            assert_ok(&w);
            let s = w.statement().unwrap();
            for i in (0..n).filter(|&i| i != slot) {
                assert_ne!(s.nullifiers[i], [F::ZERO; DIGEST]);
                assert_ne!(s.nullifiers[i], s.nullifiers[slot]);
                assert_eq!(s.roots[i], s.roots[slot], "a dummy repeats the real root");
            }
        }
    }
}

#[test]
fn a_dummy_proves_no_membership() {
    for shape in Shape::ALL {
        let (raw, mut pv) = honest(&witness(shape, &[100], &[100], 0));
        pv[shape.pv_root(1)] += F::ONE;
        let mut corrupted = raw.clone();
        corrupted.path[1][3].sibling[2] += F::ONE;
        assert!(check(&corrupted, &pv).is_ok());
    }
}

#[test]
fn rejects_a_dummy_with_another_nullifier() {
    for shape in Shape::ALL {
        let (raw, pv) = honest(&witness(shape, &[100], &[100], 0));
        let at = shape.pv_nf(1);
        let mut zero = pv.clone();
        zero[at..at + DIGEST].copy_from_slice(&[F::ZERO; DIGEST]);
        assert_rejected(&raw, &zero);
        let mut real = pv.clone();
        real.copy_within(shape.pv_nf(0)..shape.pv_nf(0) + DIGEST, at);
        assert_rejected(&raw, &real);
    }
}

#[test]
fn non_native_asset() {
    for shape in Shape::ALL {
        let mut w = full(shape);
        w.asset = 1;
        assert_ok(&w);
        let (raw, mut pv) = honest(&w);
        pv[shape.pv_asset()] = F::ZERO;
        assert_rejected(&raw, &pv);
    }
}
