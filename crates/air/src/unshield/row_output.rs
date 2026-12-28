//! `row_output`: permutation `p`'s input and output, for tests: its output in an
//! unshield trace (`NUM_COLS` wide).

use orbinum_primitives::{DIGEST_ELEMS as DIGEST, F};
use p3_matrix::dense::RowMajorMatrix;

use super::layout::NUM_COLS;

pub fn row_output(trace: &RowMajorMatrix<F>, p: usize) -> [F; DIGEST] {
    crate::common::row_output(trace, NUM_COLS, p)
}
