//! `constant`: the registers in `cols` hold one value on every row.

use core::ops::Range;

use orbinum_primitives::F;
use p3_air::AirBuilder;

use crate::common::window::Window;

pub fn constant<AB: AirBuilder<F = F>>(b: &mut AB, w: &Window<AB::Expr>, cols: Range<usize>) {
    for col in cols {
        b.when_transition()
            .assert_eq(w.next[col].clone(), w.local[col].clone());
    }
}
