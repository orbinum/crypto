//! `matrix`: a trace of `rows` × `width` whose cell is `cell(row, column)`.

use orbinum_primitives::F;
use p3_matrix::dense::RowMajorMatrix;

pub fn matrix(rows: usize, width: usize, cell: impl Fn(usize, usize) -> F) -> RowMajorMatrix<F> {
    let values = (0..rows)
        .flat_map(|row| (0..width).map(move |col| (row, col)))
        .map(|(row, col)| cell(row, col))
        .collect();
    RowMajorMatrix::new(values, width)
}
