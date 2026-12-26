//! `row_output`: permutation `p`'s output, the digest's lanes, in a trace of `width`
//! columns: the last full round's post-state, in odd row `2p + 1`. `P2Cols` reads
//! the pair's two halves, joined and padded with the lanes no trace holds, as the
//! `Poseidon1Cols` layout.

use alloc::vec::Vec;
use core::borrow::Borrow;

use orbinum_primitives::{DIGEST_ELEMS as DIGEST, F, HALF_FULL_ROUNDS, PARTIAL_ROUNDS};
use p3_field::PrimeCharacteristicRing;
use p3_matrix::dense::RowMajorMatrix;
use p3_poseidon1_air::Poseidon1Cols;

use super::layout::{P2, P2_FULL, SBOX_DEGREE, SBOX_REGISTERS, WIDTH};

type P2Cols<T> =
    Poseidon1Cols<T, WIDTH, SBOX_DEGREE, SBOX_REGISTERS, HALF_FULL_ROUNDS, PARTIAL_ROUNDS>;

pub fn row_output(trace: &RowMajorMatrix<F>, width: usize, p: usize) -> [F; DIGEST] {
    let mut full = Vec::with_capacity(P2_FULL);
    full.extend_from_slice(&trace.values[2 * p * width..2 * p * width + P2]);
    full.extend_from_slice(&trace.values[(2 * p + 1) * width..(2 * p + 1) * width + P2]);
    full.resize(P2_FULL, F::ZERO);
    let cols: &P2Cols<F> = full[..].borrow();
    core::array::from_fn(|k| cols.ending_full_rounds[HALF_FULL_ROUNDS - 1].post[k])
}
