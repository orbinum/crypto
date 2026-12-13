//! `right_half_is`: the row's right half is the 12 registers at `reg`.

use orbinum_primitives::{DIGEST_ELEMS as DIGEST, F};
use p3_air::AirBuilder;

use crate::common::window::Window;

pub fn right_half_is<AB: AirBuilder<F = F>>(
    b: &mut AB,
    w: &Window<AB::Expr>,
    sel: usize,
    reg: usize,
) {
    for k in 0..DIGEST {
        b.when(w.per[sel].clone()).assert_eq(
            Window::input(&w.local, DIGEST + k),
            w.local[reg + k].clone(),
        );
    }
}
