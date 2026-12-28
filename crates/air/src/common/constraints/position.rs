//! `position`: the column `pos` rebuilds the leaf's index from the Merkle bits: on
//! every transition `POS' = (1 − reset)·POS + weight·BIT'`, `reset` the leaf's output
//! row and `weight` `2^l` on the row before level `l`'s input (`level_weights`), zero
//! elsewhere. On the nullifier's first row POS is the sum of `2^l` over the levels
//! whose node is a right child: the index the path proves.

use orbinum_primitives::F;
use p3_air::AirBuilder;
use p3_field::PrimeCharacteristicRing;

use crate::common::window::Window;

pub fn position<AB: AirBuilder<F = F>>(
    b: &mut AB,
    w: &Window<AB::Expr>,
    reset: usize,
    weight: usize,
    bit: usize,
    pos: usize,
) {
    b.when_transition().assert_eq(
        w.next[pos].clone(),
        (AB::Expr::ONE - w.per[reset].clone()) * w.local[pos].clone()
            + w.per[weight].clone() * w.next[bit].clone(),
    );
}
