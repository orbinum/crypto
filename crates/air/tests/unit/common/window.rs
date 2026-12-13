//! `Window`: `of` gives an evaluation the current row (`local`), the next one
//! (`next`), the public values (`pv`) and the periodic selectors (`per`); `input`
//! reads a row's permutation input and `output` the current row's output, at `OUT`.

use orbinum_air::common::{Window, OUT};
use orbinum_primitives::F;
use p3_air::AirBuilder;
use p3_field::PrimeCharacteristicRing;
use p3_matrix::dense::RowMajorMatrix;

use crate::unit_support::{holds, matrix, selector, Eval};

struct Reads;

impl Eval for Reads {
    fn eval<AB: AirBuilder<F = F>>(&self, b: &mut AB, w: &Window<AB::Expr>) {
        b.when_transition()
            .assert_eq(w.next[0].clone(), w.local[0].clone() + AB::Expr::ONE);
        b.assert_eq(w.local[1].clone(), w.pv[0].clone());
        b.assert_eq(Window::input(&w.local, 2), w.per[0].clone());
        b.assert_eq(w.output(0), Window::input(&w.next, 3));
    }
}

fn trace(rows: usize) -> RowMajorMatrix<F> {
    matrix(rows, OUT + 1, |row, col| match col {
        0 => F::from_u32(row as u32),
        1 => F::from_u32(42),
        2 => F::from_bool(row == 1),
        3 => F::from_u32(100 + ((row + rows - 1) % rows) as u32),
        c if c == OUT => F::from_u32(100 + row as u32),
        _ => F::ZERO,
    })
}

#[test]
fn it_reads_the_rows_the_values_and_the_selectors() {
    assert!(holds(
        Reads,
        &trace(4),
        &[F::from_u32(42)],
        vec![selector(4, &[1])]
    ));
}

#[test]
fn each_read_is_the_one_named() {
    assert!(!holds(
        Reads,
        &trace(4),
        &[F::from_u32(41)],
        vec![selector(4, &[1])]
    ));
    assert!(!holds(
        Reads,
        &trace(4),
        &[F::from_u32(42)],
        vec![selector(4, &[2])]
    ));
    let mut t = trace(4);
    t.values[2 * (OUT + 1) + OUT] += F::ONE;
    assert!(!holds(
        Reads,
        &t,
        &[F::from_u32(42)],
        vec![selector(4, &[1])]
    ));
}
