//! `RawUnshield::trace`.
//!
//! `air_permutation_matches_native_poseidon2`: the trace's owner, commitment, root
//! and nullifier rows output what the native hash computes (equivalence with
//! `circuits/test/unshield.test.ts`).
//!
//! `the_trace_is_as_tall_and_wide_as_asked`: `rows` × `NUM_COLS`, with the
//! registers SK, CM, NOTE, CHANGE and CARRY the same on every row.
//!
//! `a_call_witness_hashes_its_view_and_call_rows`: `R_VIEW` outputs the view key and
//! `R_CALL` the call digest; a plain witness leaves both rows zero-input padding.

use orbinum_air::unshield::*;
use orbinum_primitives::{call, note, Digest, Hasher, DIGEST_ELEMS as DIGEST, F};
use p3_field::PrimeCharacteristicRing;
use p3_matrix::Matrix;

use crate::support::unshield::{raw, witness};

#[test]
fn air_permutation_matches_native_poseidon2() {
    let w = witness(100, 50, 1);
    let trace = raw(&w).trace(MIN_ROWS);
    let out = |row| -> Digest { row_output(&trace, row)[..DIGEST].try_into().unwrap() };
    let h = Hasher::new();
    let s = w.statement().unwrap();
    let cm = note::commitment(
        &h,
        w.note_value,
        w.asset,
        &note::owner(&h, &w.sk),
        &w.blinding,
    )
    .unwrap();
    assert_eq!(out(R_OWNER), note::owner(&h, &w.sk));
    assert_eq!(out(R_CM), cm);
    assert_eq!(out(R_ROOT), s.root);
    assert_eq!(out(R_NF_OUT), s.nullifier);
}

#[test]
fn the_trace_is_as_tall_and_wide_as_asked() {
    for rows in [MIN_ROWS, TRACE_ROWS] {
        let t = raw(&witness(1000, 400, 3)).trace(rows);
        assert_eq!((t.height(), t.width()), (rows, NUM_COLS));
        let first = t.values[SK..BIT].to_vec();
        for row in 1..rows {
            assert_eq!(
                t.values[row * NUM_COLS + SK..row * NUM_COLS + BIT],
                first[..]
            );
        }
    }
}

#[test]
fn a_call_witness_hashes_its_view_and_call_rows() {
    let h = Hasher::new();
    let mut w = witness(1000, 400, 3);
    let plain = raw(&w).trace(MIN_ROWS);
    w.call_index = Some(2);
    let called = raw(&w).trace(MIN_ROWS);
    let view = call::view_key(&h, &w.sk);
    assert_eq!(row_output(&called, R_VIEW)[..DIGEST], view);
    assert_eq!(
        row_output(&called, R_CALL)[..DIGEST],
        call::call_digest(&h, &view, 2).unwrap()
    );
    let zero = h.permute([F::ZERO; orbinum_air::common::WIDTH]);
    assert_eq!(row_output(&plain, R_VIEW), zero[..DIGEST]);
    assert_eq!(row_output(&plain, R_CALL), zero[..DIGEST]);
}
