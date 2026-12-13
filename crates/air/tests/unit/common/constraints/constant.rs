//! `constant`: registers that hold one value on every row pass, with a column outside
//! the range free to change; a register that changes on any transition fails.

use orbinum_air::common::constraints::constant;
use orbinum_air::common::Window;
use orbinum_primitives::F;
use p3_air::AirBuilder;
use p3_field::PrimeCharacteristicRing;

use crate::unit_support::{holds, matrix, Eval};

struct Steady;

impl Eval for Steady {
    fn eval<AB: AirBuilder<F = F>>(&self, b: &mut AB, w: &Window<AB::Expr>) {
        constant(b, w, 0..2);
    }
}

fn trace(change: Option<(usize, usize)>) -> p3_matrix::dense::RowMajorMatrix<F> {
    matrix(8, 3, |row, col| {
        let base = F::from_u32(10 + col as u32);
        let free = F::from_u32(row as u32);
        match (col, change) {
            (2, _) => free,
            (c, Some((r, cc))) if c == cc && row >= r => base + F::ONE,
            _ => base,
        }
    })
}

#[test]
fn registers_that_hold_pass() {
    assert!(holds(Steady, &trace(None), &[], vec![]));
}

#[test]
fn a_register_that_changes_fails() {
    for (row, col) in [(1, 0), (4, 1), (7, 0)] {
        assert!(
            !holds(Steady, &trace(Some((row, col))), &[], vec![]),
            "{row} {col}"
        );
    }
}
