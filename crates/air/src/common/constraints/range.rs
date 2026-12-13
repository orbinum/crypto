//! `range`: the 26 bits at `rb` are boolean and rebuild `target`; under `top`,
//! bits 24 and 25 are clear (a top limb holds 24 bits).

use orbinum_primitives::value::{LIMB_BITS, TOP_LIMB_BITS};
use orbinum_primitives::F;
use p3_air::AirBuilder;
use p3_field::PrimeCharacteristicRing;

use crate::common::window::Window;

pub fn range<AB: AirBuilder<F = F>>(
    b: &mut AB,
    w: &Window<AB::Expr>,
    rb: usize,
    target: AB::Expr,
    top: usize,
) {
    let mut recomposed = AB::Expr::ZERO;
    for j in 0..LIMB_BITS {
        b.assert_bool(w.local[rb + j].clone());
        recomposed += w.local[rb + j].clone() * AB::Expr::from_u32(1 << j);
    }
    b.assert_eq(recomposed, target);
    for j in TOP_LIMB_BITS..LIMB_BITS {
        b.when(w.per[top].clone())
            .assert_zero(w.local[rb + j].clone());
    }
}
