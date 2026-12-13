//! `Toy`: an AIR of `width` columns, `num_pv` public values and the `periodic`
//! selector columns, whose only constraints are its gadget's (`Eval`).

use std::borrow::Cow;

use orbinum_air::common::Window;
use orbinum_primitives::F;
use p3_air::{Air, AirBuilder, BaseAir};

use super::eval::Eval;

pub struct Toy<G> {
    pub gadget: G,
    pub width: usize,
    pub num_pv: usize,
    pub periodic: Vec<Vec<F>>,
}

impl<G: Sync> BaseAir<F> for Toy<G> {
    fn width(&self) -> usize {
        self.width
    }

    fn num_public_values(&self) -> usize {
        self.num_pv
    }

    fn num_periodic_columns(&self) -> usize {
        self.periodic.len()
    }

    fn periodic_columns(&self) -> Cow<'_, [Vec<F>]> {
        Cow::Borrowed(&self.periodic)
    }
}

impl<G: Eval, AB: AirBuilder<F = F>> Air<AB> for Toy<G> {
    fn eval(&self, builder: &mut AB) {
        let w = Window::of(builder);
        self.gadget.eval(builder, &w);
    }
}
