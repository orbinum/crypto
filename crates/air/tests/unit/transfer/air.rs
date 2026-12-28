//! `TransferAir`.
//!
//! `Walked`: the AIR with its declared degree hidden, so the symbolic walk computes
//! it. `the_declared_degree_is_the_walked_degree`: for every shape.
//!
//! `production_parameters_reach_132_proven_bits`: every shape at its height.
//!
//! `every_cell_is_bound_or_unread`: changing any single cell of an honest 2 → 2
//! trace (with a dummy) breaks a constraint, unless no constraint reads that cell
//! on that row: the Merkle bit and sibling off the tree's input rows, the carries
//! off the final row, and the segment registers off every segment.
//!
//! `the_air_is_the_shape_it_was_built_for`: its shape, its height, its width and its
//! public values.

use orbinum_air::config::{security, MIN_PROVEN_BITS, PARAMS};
use orbinum_air::transfer::*;
use orbinum_primitives::merkle::TREE_DEPTH;
use orbinum_primitives::F;
use p3_air::{check_all_constraints, Air, AirBuilder, AirLayout, BaseAir};
use p3_field::PrimeCharacteristicRing;

use crate::support::transfer::{honest, witness};

struct Walked<'a>(&'a TransferAir);

impl BaseAir<F> for Walked<'_> {
    fn width(&self) -> usize {
        self.0.width()
    }
    fn num_public_values(&self) -> usize {
        self.0.num_public_values()
    }
    fn num_periodic_columns(&self) -> usize {
        self.0.num_periodic_columns()
    }
    fn periodic_columns(&self) -> std::borrow::Cow<'_, [Vec<F>]> {
        self.0.periodic_columns()
    }
    fn main_next_row_columns(&self) -> Vec<usize> {
        self.0.main_next_row_columns()
    }
}

impl<AB: AirBuilder<F = F>> Air<AB> for Walked<'_> {
    fn eval(&self, builder: &mut AB) {
        self.0.eval(builder)
    }
}

#[test]
fn the_declared_degree_is_the_walked_degree() {
    for shape in Shape::ALL {
        let air = TransferAir::new(shape);
        let walked = Walked(&air);
        let degree = p3_air::get_max_constraint_degree::<F, _>(
            &walked,
            AirLayout::from_air(&walked),
            shape.rows(),
        );
        assert_eq!(Some(degree), air.max_constraint_degree(), "{shape:?}");
    }
}

#[test]
fn production_parameters_reach_132_proven_bits() {
    for shape in Shape::ALL {
        let bits = security(
            &TransferAir::new(shape),
            &PARAMS,
            shape.rows().trailing_zeros() as usize,
        );
        assert!(bits.proven >= MIN_PROVEN_BITS, "{shape:?}: {bits:?}");
    }
}

#[test]
fn every_cell_is_bound_or_unread() {
    let shape = Shape::N2;
    let rows = shape.rows();
    let width = shape.num_cols();
    let air = TransferAir::with_rows(shape, rows);
    let (raw, pv) = honest(&witness(shape, &[100], &[60, 40], 0));
    let base = raw.trace(rows);
    let merkle_rows: Vec<usize> = (0..shape.notes())
        .flat_map(|i| (0..TREE_DEPTH).map(move |l| row_in(shape.perm_in(i) + R_MERKLE0 + l)))
        .collect();
    let in_segment = |row: usize| shape.segments().any(|s| s.contains(&row));
    let unread = |row: usize, col: usize| -> bool {
        if col == shape.bit() || (shape.sib()..shape.rb()).contains(&col) {
            return !merkle_rows.contains(&row);
        }
        if (CB..shape.bit()).contains(&col) {
            return row != shape.final_row();
        }
        if (SK..LIMB).contains(&col) || col == INV {
            return !in_segment(row);
        }
        false
    };
    let mut bound = 0;
    for row in 0..rows {
        for col in 0..width {
            let mut t = base.clone();
            t.values[row * width + col] += F::ONE;
            if check_all_constraints(&air, &t, &pv, None).is_ok() {
                assert!(
                    unread(row, col),
                    "cell row {row}, column {col} is free and read"
                );
            } else {
                bound += 1;
            }
        }
    }
    assert!(bound > rows * width / 2);
}

#[test]
fn the_air_is_the_shape_it_was_built_for() {
    for shape in Shape::ALL {
        let air = TransferAir::new(shape);
        assert_eq!(air.shape(), shape);
        assert_eq!(air.rows(), shape.rows());
        assert_eq!(air.width(), shape.num_cols());
        assert_eq!(air.num_public_values(), shape.num_pv());
        assert_eq!(
            TransferAir::with_rows(shape, 2 * shape.rows()).rows(),
            2 * shape.rows()
        );
    }
}
