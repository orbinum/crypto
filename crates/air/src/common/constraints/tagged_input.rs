//! `tagged_input`: the row's input is `tag(t) ‖ R`, `R` the 12 registers at `reg`:
//! the owner row (`tag(OWNER) ‖ SK`), the nullifier key's (`tag(NK) ‖ SK`) and the view
//! key's (`tag(VIEW) ‖ SK`).

use orbinum_primitives::{DIGEST_ELEMS as DIGEST, F};
use p3_air::AirBuilder;
use p3_field::PrimeCharacteristicRing;

use crate::common::window::Window;

pub fn tagged_input<AB: AirBuilder<F = F>>(
    b: &mut AB,
    w: &Window<AB::Expr>,
    sel: usize,
    tag: u32,
    reg: usize,
) {
    let mut b = b.when(w.per[sel].clone());
    b.assert_eq(Window::input(&w.local, 0), AB::Expr::from_u32(tag));
    for k in 1..DIGEST {
        b.assert_zero(Window::input(&w.local, k));
    }
    for k in 0..DIGEST {
        b.assert_eq(
            Window::input(&w.local, DIGEST + k),
            w.local[reg + k].clone(),
        );
    }
}
