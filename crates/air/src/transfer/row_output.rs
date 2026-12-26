//! `row_output`: permutation `p`'s output in a transfer trace of `shape`, for tests.

use orbinum_primitives::{DIGEST_ELEMS as DIGEST, F};
use p3_matrix::dense::RowMajorMatrix;

use super::shape::Shape;

pub fn row_output(trace: &RowMajorMatrix<F>, shape: Shape, p: usize) -> [F; DIGEST] {
    crate::common::row_output(trace, shape.num_cols(), p)
}
