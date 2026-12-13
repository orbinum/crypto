//! `output_is`: the row's output equals 12 consecutive registers or public
//! values, as `Source` says.

use orbinum_primitives::{DIGEST_ELEMS as DIGEST, F};
use p3_air::AirBuilder;

use super::source::Source;
use crate::common::window::Window;

pub fn output_is<AB: AirBuilder<F = F>>(
    b: &mut AB,
    w: &Window<AB::Expr>,
    sel: usize,
    target: Source,
) {
    for k in 0..DIGEST {
        let t = match target {
            Source::Register(reg) => w.local[reg + k].clone(),
            Source::Public(pv) => w.pv[pv + k].clone(),
        };
        b.when(w.per[sel].clone()).assert_eq(w.output(k), t);
    }
}
