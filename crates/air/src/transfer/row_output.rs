//! `row_output`: permutation `p`'s output in a transfer trace of `shape`, for tests.

use orbinum_primitives::F;
use p3_matrix::dense::RowMajorMatrix;

use super::shape::Shape;
use crate::common::WIDTH;

pub fn row_output(trace: &RowMajorMatrix<F>, shape: Shape, p: usize) -> [F; WIDTH] {
    crate::common::row_output(trace, shape.num_cols(), p)
}
