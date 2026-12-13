//! `RawTransfer::trace`.
//!
//! `air_permutation_matches_native_poseidon`: every shape's full transfer: each
//! input's root and nullifier rows and each output's row output what the statement
//! holds.
//!
//! `the_trace_is_as_tall_and_wide_as_asked`: `rows` × `num_cols`.
//!
//! `the_accumulators_reach_the_sums_on_the_final_row`: ACC_IN and ACC_OUT hold, on
//! the final row, the limb-wise sums of the inputs and of the outputs.

use orbinum_air::transfer::*;
use orbinum_primitives::value::LIMBS;
use orbinum_primitives::{Digest, DIGEST_ELEMS as DIGEST, F};
use p3_matrix::Matrix;

use crate::support::transfer::full;

#[test]
fn air_permutation_matches_native_poseidon() {
    for shape in Shape::ALL {
        let w = full(shape);
        let raw = w.raw().unwrap();
        let s = w.statement().unwrap();
        let t = raw.trace(shape.rows());
        let out = |p| -> Digest { row_output(&t, shape, p)[..DIGEST].try_into().unwrap() };
        for i in 0..shape.notes() {
            assert_eq!(out(shape.perm_in(i) + R_ROOT), s.roots[i]);
            assert_eq!(out(shape.perm_in(i) + R_NF_OUT), s.nullifiers[i]);
            assert_eq!(out(shape.perm_out(i)), s.commitments[i]);
        }
    }
}

#[test]
fn the_trace_is_as_tall_and_wide_as_asked() {
    for shape in Shape::ALL {
        let raw = full(shape).raw().unwrap();
        for rows in [shape.rows(), 2 * shape.rows()] {
            let t = raw.trace(rows);
            assert_eq!((t.height(), t.width()), (rows, shape.num_cols()));
        }
    }
}

#[test]
fn the_accumulators_reach_the_sums_on_the_final_row() {
    for shape in Shape::ALL {
        let raw = full(shape).raw().unwrap();
        let width = shape.num_cols();
        let t = raw.trace(shape.rows());
        let row = &t.values[shape.final_row() * width..(shape.final_row() + 1) * width];
        for k in 0..LIMBS {
            let ins: F = raw.input.iter().map(|x| x[k]).sum();
            let outs: F = raw.output.iter().map(|o| o[k]).sum();
            assert_eq!(row[ACC_IN + k], ins);
            assert_eq!(row[ACC_OUT + k], outs);
        }
    }
}
