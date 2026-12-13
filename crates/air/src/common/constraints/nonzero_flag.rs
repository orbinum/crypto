//! `nonzero_flag`: `NZ = 1` iff the limbs at `reg` are not all zero, through
//! `NZ = z·INV` and `z·(1 − NZ) = 0` with `z` their sum. Limbs are range-checked,
//! so the sum (< 2^29) is zero only when every limb is.

use orbinum_primitives::value::LIMBS;
use orbinum_primitives::F;
use p3_air::AirBuilder;
use p3_field::PrimeCharacteristicRing;

use crate::common::window::Window;

pub fn nonzero_flag<AB: AirBuilder<F = F>>(
    b: &mut AB,
    w: &Window<AB::Expr>,
    reg: usize,
    inv: usize,
    nz: usize,
) {
    let z = (0..LIMBS).fold(AB::Expr::ZERO, |acc, k| acc + w.local[reg + k].clone());
    b.assert_eq(w.local[nz].clone(), z.clone() * w.local[inv].clone());
    b.assert_zero(z * (AB::Expr::ONE - w.local[nz].clone()));
}
