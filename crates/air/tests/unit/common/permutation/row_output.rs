//! `row_output`: permutation `p`'s output, the digest's lanes of the native
//! permutation, is read the same from a trace wider than the permutation's columns,
//! at that trace's width.

use orbinum_air::common::{p2_trace, row_output, P2, WIDTH};
use orbinum_primitives::{Hasher, DIGEST_ELEMS as DIGEST, F};
use p3_field::PrimeCharacteristicRing;
use p3_matrix::dense::RowMajorMatrix;

#[test]
fn it_reads_the_output_at_any_width() {
    let inputs: Vec<[F; WIDTH]> = (0..2u32)
        .map(|p| core::array::from_fn(|i| F::from_u32(p + 11 * i as u32)))
        .collect();
    let narrow = p2_trace(inputs.clone());
    let width = P2 + 5;
    let mut values = vec![F::from_u32(9); 4 * width];
    for row in 0..4 {
        values[row * width..row * width + P2]
            .copy_from_slice(&narrow.values[row * P2..(row + 1) * P2]);
    }
    let wide = RowMajorMatrix::new(values, width);
    let h = Hasher::new();
    for (p, input) in inputs.into_iter().enumerate() {
        assert_eq!(row_output(&wide, width, p), row_output(&narrow, P2, p));
        assert_eq!(row_output(&wide, width, p), h.permute(input)[..DIGEST]);
    }
}
