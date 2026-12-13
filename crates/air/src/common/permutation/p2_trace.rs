//! `p2_trace`: the permutation columns of every row, one input per row pair:
//! `inputs.len()` permutations, two rows each, `P2` wide.

use alloc::vec::Vec;

use orbinum_primitives::{F, HALF_FULL_ROUNDS, PARTIAL_ROUNDS};
use p3_matrix::dense::RowMajorMatrix;
use p3_poseidon1_air::generate_trace_rows;

use super::layout::{P2, SBOX_DEGREE, SBOX_REGISTERS, WIDTH};
use super::round_constants::round_constants;

pub fn p2_trace(inputs: Vec<[F; WIDTH]>) -> RowMajorMatrix<F> {
    let (full, partial) = round_constants();
    let t = generate_trace_rows::<
        F,
        WIDTH,
        SBOX_DEGREE,
        SBOX_REGISTERS,
        HALF_FULL_ROUNDS,
        PARTIAL_ROUNDS,
    >(inputs, &full, &partial, 0);
    RowMajorMatrix::new(t.values, P2)
}
