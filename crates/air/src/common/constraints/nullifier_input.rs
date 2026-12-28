//! `nullifier_input`: the row's input is `[NF, POS, TREE, 0…] ‖ CM`, the nullifier's
//! first row: the tag, the leaf's position from the column `pos`, the tree that holds it
//! (`tree`, an expression over the public values), then the 12 registers at `cm`.

use orbinum_primitives::{tags, DIGEST_ELEMS as DIGEST, F};
use p3_air::AirBuilder;
use p3_field::PrimeCharacteristicRing;

use crate::common::window::Window;

pub fn nullifier_input<AB: AirBuilder<F = F>>(
    b: &mut AB,
    w: &Window<AB::Expr>,
    sel: usize,
    pos: usize,
    tree: AB::Expr,
    cm: usize,
) {
    let mut b = b.when(w.per[sel].clone());
    b.assert_eq(
        Window::input(&w.local, 0),
        AB::Expr::from_u32(tags::NULLIFIER),
    );
    b.assert_eq(Window::input(&w.local, 1), w.local[pos].clone());
    b.assert_eq(Window::input(&w.local, 2), tree);
    for k in 3..DIGEST {
        b.assert_zero(Window::input(&w.local, k));
    }
    for k in 0..DIGEST {
        b.assert_eq(Window::input(&w.local, DIGEST + k), w.local[cm + k].clone());
    }
}
