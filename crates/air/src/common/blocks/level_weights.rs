//! `level_weights`: where the position's weights sit for a leaf whose permutation is
//! `leaf`: on the output row of permutation `leaf + l`, whose next row holds level `l`'s
//! bit, the weight `2^l`, for every level of the tree.

use orbinum_primitives::merkle::TREE_DEPTH;
use orbinum_primitives::F;
use p3_field::PrimeCharacteristicRing;

pub fn level_weights(leaf: usize) -> impl Iterator<Item = (usize, F)> {
    (0..TREE_DEPTH).map(move |l| (2 * (leaf + l) + 1, F::from_u32(1 << l)))
}
