//! `nonzero_flag`: on every row `NZ = 1` with `INV` the inverse of the limbs' sum
//! when they are not all zero, and `NZ = 0` when they are; any other flag fails.

use orbinum_air::common::constraints::nonzero_flag;
use orbinum_air::common::Window;
use orbinum_primitives::value::{limbs, LIMBS};
use orbinum_primitives::F;
use p3_air::AirBuilder;
use p3_field::{Field, PrimeCharacteristicRing};
use p3_matrix::dense::RowMajorMatrix;

use crate::unit_support::{holds, matrix, Eval};

const INV: usize = LIMBS;
const NZ: usize = INV + 1;

struct Flag;

impl Eval for Flag {
    fn eval<AB: AirBuilder<F = F>>(&self, b: &mut AB, w: &Window<AB::Expr>) {
        nonzero_flag(b, w, 0, INV, NZ);
    }
}

fn trace(value: u128, inv: F, nz: F) -> RowMajorMatrix<F> {
    let l = limbs(value);
    matrix(2, NZ + 1, |_, col| match col {
        INV => inv,
        NZ => nz,
        c => l[c],
    })
}

#[test]
fn zero_limbs_take_a_zero_flag() {
    assert!(holds(Flag, &trace(0, F::ZERO, F::ZERO), &[], vec![]));
    assert!(holds(Flag, &trace(0, F::from_u32(5), F::ZERO), &[], vec![]));
    assert!(!holds(Flag, &trace(0, F::from_u32(5), F::ONE), &[], vec![]));
}

#[test]
fn nonzero_limbs_take_the_flag_and_the_inverse() {
    for value in [1u128, 1 << 30, u128::MAX] {
        let z: F = limbs(value).iter().copied().sum();
        assert!(holds(Flag, &trace(value, z.inverse(), F::ONE), &[], vec![]));
        assert!(!holds(Flag, &trace(value, F::ZERO, F::ZERO), &[], vec![]));
        assert!(!holds(
            Flag,
            &trace(value, z.inverse() + F::ONE, F::ONE),
            &[],
            vec![]
        ));
    }
}
