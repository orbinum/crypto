//! `with_input`: permutation `p`'s two rows of an unshield trace recomputed from
//! `input`; every other column is left as it was.

use orbinum_air::common::{p2_trace, P2};
use orbinum_air::unshield::NUM_COLS;
use orbinum_primitives::F;
use p3_matrix::dense::RowMajorMatrix;

pub fn with_input(trace: &mut RowMajorMatrix<F>, p: usize, input: [F; orbinum_air::common::WIDTH]) {
    let rows = p2_trace(vec![input]);
    for half in 0..2 {
        let row = 2 * p + half;
        trace.values[row * NUM_COLS..row * NUM_COLS + P2]
            .copy_from_slice(&rows.values[half * P2..(half + 1) * P2]);
    }
}
