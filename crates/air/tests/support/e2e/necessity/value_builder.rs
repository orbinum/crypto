//! `ValueBuilder`: an `AirBuilder` over concrete values. Evaluating an AIR with it
//! on rows `local` and `next` keeps the value of every `assert_zero`, in the order
//! the AIR emits them, so a constraint's index is its position in `values`.

use orbinum_primitives::F;
use p3_air::{AirBuilder, RowWindow};

pub struct ValueBuilder<'a> {
    pub local: &'a [F],
    pub next: &'a [F],
    pub pre: RowWindow<'a, F>,
    pub pv: &'a [F],
    pub first: F,
    pub last: F,
    pub transition: F,
    pub periodic: &'a [F],
    pub values: Vec<F>,
}

impl<'a> AirBuilder for ValueBuilder<'a> {
    type F = F;
    type Expr = F;
    type Var = F;
    type PreprocessedWindow = RowWindow<'a, F>;
    type MainWindow = RowWindow<'a, F>;
    type PublicVar = F;
    type PeriodicVar = F;

    fn main(&self) -> Self::MainWindow {
        RowWindow::from_two_rows(self.local, self.next)
    }
    fn preprocessed(&self) -> &Self::PreprocessedWindow {
        &self.pre
    }
    fn is_first_row(&self) -> F {
        self.first
    }
    fn is_last_row(&self) -> F {
        self.last
    }
    fn is_transition(&self) -> F {
        self.transition
    }
    fn assert_zero<I: Into<F>>(&mut self, x: I) {
        self.values.push(x.into());
    }
    fn public_values(&self) -> &[F] {
        self.pv
    }
    fn periodic_values(&self) -> &[F] {
        self.periodic
    }
}
