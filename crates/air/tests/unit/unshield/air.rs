//! `UnshieldAir`.
//!
//! `padded_traces_keep_the_schedule_once`: taller traces only add padding rows: an
//! honest witness still satisfies the AIR at 64, 128 and 256 rows.
//!
//! `production_parameters_reach_132_proven_bits` and
//! `call_parameters_reach_132_proven_bits`: both kinds at `TRACE_ROWS`, which is the
//! ZK budget of `PARAMS`.
//!
//! `the_declared_degree_is_the_walked_degree`: each kind's declared degree (4) is the
//! one the symbolic walk computes, `Walked` being the AIR with its declared degree
//! hidden.
//!
//! `each_kind_has_its_shape`: width, public values and selectors per kind, every
//! selector spanning the height but the even one (period 2); `Default` is the plain
//! AIR.

use orbinum_air::common::even_column;
use orbinum_air::config::{rows_for_zk, security, MIN_PROVEN_BITS, PARAMS};
use orbinum_air::unshield::*;
use orbinum_primitives::F;
use p3_air::{check_all_constraints, Air, AirBuilder, AirLayout, BaseAir};

use crate::support::unshield::{raw, witness};

struct Walked<'a>(&'a UnshieldAir);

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
fn padded_traces_keep_the_schedule_once() {
    for rows in [64, 128, 256] {
        let raw = raw(&witness(100, 50, 1));
        let report = check_all_constraints(
            &UnshieldAir::with_rows(rows),
            &raw.trace(rows),
            &raw.public_values(),
            None,
        );
        assert!(
            report.is_ok(),
            "{rows} rows: {:?}",
            &report.failures[..report.failures.len().min(5)]
        );
    }
}

#[test]
fn production_parameters_reach_132_proven_bits() {
    assert_eq!(TRACE_ROWS, 128);
    assert_eq!(rows_for_zk(PARAMS.num_queries), TRACE_ROWS);
    let bits = security(
        &UnshieldAir::new(),
        &PARAMS,
        TRACE_ROWS.trailing_zeros() as usize,
    );
    assert!(bits.proven >= MIN_PROVEN_BITS, "{bits:?}");
}

#[test]
fn call_parameters_reach_132_proven_bits() {
    let bits = security(
        &UnshieldAir::call(),
        &PARAMS,
        TRACE_ROWS.trailing_zeros() as usize,
    );
    assert!(bits.proven >= MIN_PROVEN_BITS, "{bits:?}");
}

#[test]
fn the_declared_degree_is_the_walked_degree() {
    for air in [UnshieldAir::new(), UnshieldAir::call()] {
        let walked = Walked(&air);
        let degree = p3_air::get_max_constraint_degree::<F, _>(
            &walked,
            AirLayout::from_air(&walked),
            TRACE_ROWS,
        );
        assert_eq!(Some(degree), air.max_constraint_degree());
    }
}

#[test]
fn each_kind_has_its_shape() {
    for (air, kind) in [
        (UnshieldAir::new(), Kind::Plain),
        (UnshieldAir::call(), Kind::Call),
        (UnshieldAir::default(), Kind::Plain),
        (UnshieldAir::of(Kind::Call, 256), Kind::Call),
    ] {
        assert_eq!(air.width(), NUM_COLS);
        assert_eq!(air.num_public_values(), kind.num_pv());
        assert_eq!(air.num_periodic_columns(), kind.num_periodic());
        let periodic = air.periodic_columns();
        let rows = periodic[0].len();
        assert!(periodic
            .iter()
            .all(|c| c.len() == rows || *c == even_column()));
    }
    assert_eq!(UnshieldAir::with_rows(256).periodic_columns()[0].len(), 256);
}
