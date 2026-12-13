//! `note_header`: the row's left half is `[NOTE, limbs at reg, asset, 0…]`, every
//! element after the asset zero up to the digest's end: a header the circuit
//! leaves free in any position is one a prover can choose.

use orbinum_primitives::value::LIMBS;
use orbinum_primitives::{tags, DIGEST_ELEMS as DIGEST, F};
use p3_air::AirBuilder;
use p3_field::PrimeCharacteristicRing;

use crate::common::window::Window;

pub fn note_header<AB: AirBuilder<F = F>>(
    b: &mut AB,
    w: &Window<AB::Expr>,
    sel: usize,
    reg: usize,
    asset: usize,
) {
    let mut b = b.when(w.per[sel].clone());
    b.assert_eq(Window::input(&w.local, 0), AB::Expr::from_u32(tags::NOTE));
    for k in 0..LIMBS {
        b.assert_eq(Window::input(&w.local, 1 + k), w.local[reg + k].clone());
    }
    b.assert_eq(Window::input(&w.local, 1 + LIMBS), w.pv[asset].clone());
    for k in 2 + LIMBS..DIGEST {
        b.assert_zero(Window::input(&w.local, k));
    }
}
