//! `Window`: what one evaluation reads, as expressions: the current row, the next
//! row, the public values and the periodic selectors.
//!
//! `of`: the window of a builder's current row. `input(row, k)`: element `k` of a
//! row's permutation input. `output(k)`: element `k` of the current row's
//! permutation output.

use alloc::vec::Vec;

use orbinum_primitives::F;
use p3_air::{AirBuilder, WindowAccess};

use super::permutation::OUT;

pub struct Window<E> {
    pub local: Vec<E>,
    pub next: Vec<E>,
    pub pv: Vec<E>,
    pub per: Vec<E>,
}

impl<E: Clone> Window<E> {
    pub fn of<AB: AirBuilder<F = F, Expr = E>>(builder: &AB) -> Self {
        let main = builder.main();
        Self {
            local: main.current_slice().iter().map(|&v| v.into()).collect(),
            next: main.next_slice().iter().map(|&v| v.into()).collect(),
            pv: builder.public_values().iter().map(|&v| v.into()).collect(),
            per: builder
                .periodic_values()
                .iter()
                .map(|&v| v.into())
                .collect(),
        }
    }

    pub fn input(row: &[E], k: usize) -> E {
        row[k].clone()
    }

    pub fn output(&self, k: usize) -> E {
        self.local[OUT + k].clone()
    }
}
