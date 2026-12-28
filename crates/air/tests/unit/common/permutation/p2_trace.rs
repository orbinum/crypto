//! `p2_trace`: two rows of `P2` columns per input, and each pair's output is the
//! digest's lanes of the native permutation of its input (Plonky3 takes a power-of-two count of inputs).

use orbinum_air::common::{p2_trace, row_output, P2, WIDTH};
use orbinum_primitives::{Hasher, DIGEST_ELEMS as DIGEST, F};
use p3_field::PrimeCharacteristicRing;
use p3_matrix::Matrix;

fn inputs() -> Vec<[F; WIDTH]> {
    (0..4u32)
        .map(|p| core::array::from_fn(|i| F::from_u32(7 * p + 3 * i as u32)))
        .collect()
}

#[test]
fn two_rows_per_input() {
    let t = p2_trace(inputs());
    assert_eq!((t.height(), t.width()), (8, P2));
}

#[test]
fn each_pair_outputs_the_native_permutation() {
    let h = Hasher::new();
    let t = p2_trace(inputs());
    for (p, input) in inputs().into_iter().enumerate() {
        assert_eq!(row_output(&t, P2, p), h.permute(input)[..DIGEST], "{p}");
    }
}
