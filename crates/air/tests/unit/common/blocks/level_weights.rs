//! `level_weights`: one weight per tree level, `2^l` on the output row of the leaf's
//! permutation plus `l`.

use orbinum_air::common::level_weights;
use orbinum_primitives::merkle::TREE_DEPTH;
use orbinum_primitives::F;
use p3_field::PrimeCharacteristicRing;

#[test]
fn two_to_the_level_on_each_levels_output_row() {
    let weights: Vec<(usize, F)> = level_weights(3).collect();
    assert_eq!(weights.len(), TREE_DEPTH);
    for (l, (row, w)) in weights.into_iter().enumerate() {
        assert_eq!(row, 2 * (3 + l) + 1);
        assert_eq!(w, F::from_u32(1 << l));
    }
}
