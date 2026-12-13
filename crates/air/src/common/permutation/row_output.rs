//! `row_output`: permutation `p`'s output, in a trace of `width` columns: the last
//! full round's post-state, in odd row `2p + 1`. `P2Cols` reads the pair's two
//! halves, joined, as the `Poseidon1Cols` layout.

use alloc::vec::Vec;
use core::borrow::Borrow;

use orbinum_primitives::{F, HALF_FULL_ROUNDS, PARTIAL_ROUNDS};
use p3_matrix::dense::RowMajorMatrix;
use p3_poseidon1_air::Poseidon1Cols;

use super::layout::{P2, P2_FULL, SBOX_DEGREE, SBOX_REGISTERS, WIDTH};

type P2Cols<T> =
    Poseidon1Cols<T, WIDTH, SBOX_DEGREE, SBOX_REGISTERS, HALF_FULL_ROUNDS, PARTIAL_ROUNDS>;

pub fn row_output(trace: &RowMajorMatrix<F>, width: usize, p: usize) -> [F; WIDTH] {
    let mut full = Vec::with_capacity(P2_FULL);
    full.extend_from_slice(&trace.values[2 * p * width..2 * p * width + P2]);
    full.extend_from_slice(&trace.values[(2 * p + 1) * width..(2 * p + 1) * width + P2]);
    let cols: &P2Cols<F> = full[..].borrow();
    cols.ending_full_rounds[HALF_FULL_ROUNDS - 1].post
}
