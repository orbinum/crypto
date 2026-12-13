//! `steady`: the toy AIR of the toy proofs: two columns that hold one value on every
//! row (`constant`). `TOY_ROWS`: its height, the smallest `TEST_FRI` leaves the ZK
//! masks room in.

use orbinum_air::common::constraints::constant;
use orbinum_air::common::Window;
use orbinum_primitives::F;
use p3_air::AirBuilder;

use super::eval::Eval;
use super::toy::Toy;

pub const TOY_ROWS: usize = 64;

pub struct Steady;

impl Eval for Steady {
    fn eval<AB: AirBuilder<F = F>>(&self, b: &mut AB, w: &Window<AB::Expr>) {
        constant(b, w, 0..2);
    }
}

pub fn steady() -> Toy<Steady> {
    Toy {
        gadget: Steady,
        width: 2,
        num_pv: 0,
        periodic: Vec::new(),
    }
}
