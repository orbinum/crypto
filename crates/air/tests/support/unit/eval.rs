//! `Eval`: one gadget call over a builder and its `Window`, what a `Toy` runs.

use orbinum_air::common::Window;
use orbinum_primitives::F;
use p3_air::AirBuilder;

pub trait Eval: Sync {
    fn eval<AB: AirBuilder<F = F>>(&self, b: &mut AB, w: &Window<AB::Expr>);
}
