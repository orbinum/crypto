//! `output_of`: the digest `input` compresses to, read from its own two-row trace.

use orbinum_air::common::{p2_trace, P2};
use orbinum_primitives::{Digest, DIGEST_ELEMS as DIGEST, F};
use p3_field::PrimeCharacteristicRing;
use p3_matrix::dense::RowMajorMatrix;

pub fn output_of(input: [F; orbinum_air::common::WIDTH]) -> Digest {
    let rows = p2_trace(vec![input]);
    let mut t = RowMajorMatrix::new(vec![F::ZERO; 2 * P2], P2);
    t.values.copy_from_slice(&rows.values);
    orbinum_air::common::row_output(&t, P2, 0)[..DIGEST]
        .try_into()
        .unwrap()
}
