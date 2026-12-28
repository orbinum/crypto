//! `Probe`: a trace and its public values under an AIR, changed cell by cell.
//!
//! A `Cell` is a trace cell (its index in the row-major values) or a public value;
//! a `Fail` is a (row, constraint) pair whose value is not zero. A trace cell is
//! read on its own row and, as `next`, on the row before; a public value on every
//! row (`rows_of`). `run_of`: the cells of a column around one cell that hold the
//! same value, so a constant register moves as a whole. `refresh`: `fails` after
//! `cells` changed, re-evaluating only the rows that read them.
//!
//! `Probed`: the AIRs a probe evaluates.

use std::collections::BTreeSet;

use orbinum_primitives::F;
use p3_air::{Air, BaseAir, RowWindow};
use p3_field::PrimeCharacteristicRing;
use p3_matrix::dense::RowMajorMatrix;

use super::value_builder::ValueBuilder;

pub trait Probed: for<'b> Air<ValueBuilder<'b>> + BaseAir<F> {}

impl<A: for<'b> Air<ValueBuilder<'b>> + BaseAir<F>> Probed for A {}

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum Cell {
    Main(usize),
    Pv(usize),
}

pub type Fail = (usize, usize);

pub struct Probe<'a, A> {
    air: &'a A,
    pub t: RowMajorMatrix<F>,
    pub pv: Vec<F>,
    periodic: Vec<Vec<F>>,
    pub height: usize,
    pub width: usize,
}

impl<'a, A: Probed> Probe<'a, A> {
    pub fn new(air: &'a A, t: RowMajorMatrix<F>, pv: Vec<F>) -> Self {
        let height = t.values.len() / t.width;
        let width = t.width;
        let periodic = (0..height).map(|r| air.periodic_values(r)).collect();
        Self {
            air,
            t,
            pv,
            periodic,
            height,
            width,
        }
    }

    pub fn values(&self, r: usize) -> Vec<F> {
        let w = self.width;
        let n = (r + 1) % self.height;
        let mut b = ValueBuilder {
            local: &self.t.values[r * w..(r + 1) * w],
            next: &self.t.values[n * w..(n + 1) * w],
            pre: RowWindow::from_two_rows(&[], &[]),
            pv: &self.pv,
            first: F::from_bool(r == 0),
            last: F::from_bool(r == self.height - 1),
            transition: F::from_bool(r != self.height - 1),
            periodic: &self.periodic[r],
            values: Vec::new(),
        };
        self.air.eval(&mut b);
        b.values
    }

    pub fn failing(&self, rows: &[usize]) -> Vec<Fail> {
        rows.iter()
            .flat_map(|&r| {
                self.values(r)
                    .into_iter()
                    .enumerate()
                    .filter(|(_, v)| *v != F::ZERO)
                    .map(move |(j, _)| (r, j))
            })
            .collect()
    }

    pub fn get(&self, c: Cell) -> F {
        match c {
            Cell::Main(i) => self.t.values[i],
            Cell::Pv(i) => self.pv[i],
        }
    }

    pub fn set(&mut self, c: Cell, v: F) {
        match c {
            Cell::Main(i) => self.t.values[i] = v,
            Cell::Pv(i) => self.pv[i] = v,
        }
    }

    pub fn set_all(&mut self, cells: &[Cell], v: F) {
        for &c in cells {
            self.set(c, v);
        }
    }

    pub fn row_of(&self, c: Cell) -> usize {
        match c {
            Cell::Main(i) => i / self.width,
            Cell::Pv(_) => 0,
        }
    }

    pub fn rows_of(&self, c: Cell) -> Vec<usize> {
        match c {
            Cell::Main(i) => {
                let r = i / self.width;
                vec![(r + self.height - 1) % self.height, r]
            }
            Cell::Pv(_) => (0..self.height).collect(),
        }
    }

    pub fn cells(&self) -> Vec<Cell> {
        (0..self.t.values.len())
            .map(Cell::Main)
            .chain((0..self.pv.len()).map(Cell::Pv))
            .collect()
    }

    pub fn run_of(&self, c: Cell) -> Vec<Cell> {
        let Cell::Main(i) = c else { return vec![c] };
        let (w, r0, col) = (self.width, i / self.width, i % self.width);
        let v = self.t.values[i];
        let mut lo = r0;
        while lo > 0 && self.t.values[(lo - 1) * w + col] == v {
            lo -= 1;
        }
        let mut hi = r0;
        while hi + 1 < self.height && self.t.values[(hi + 1) * w + col] == v {
            hi += 1;
        }
        (lo..=hi).map(|r| Cell::Main(r * w + col)).collect()
    }

    pub fn refresh(&self, fails: &mut BTreeSet<Fail>, cells: &[Cell]) {
        let rows: BTreeSet<usize> = cells.iter().flat_map(|&c| self.rows_of(c)).collect();
        let rows: Vec<usize> = rows.into_iter().collect();
        fails.retain(|(r, _)| !rows.contains(r));
        fails.extend(self.failing(&rows));
    }
}
